use std::{
    collections::VecDeque,
    io::{self, Read},
    process::{Command, Stdio},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

const LIMIT: usize = 16 * 1024;

#[derive(Default)]
struct CaptureState {
    bytes: VecDeque<u8>,
    finished: bool,
}

#[derive(Default)]
struct Capture {
    state: Mutex<CaptureState>,
    ready: Condvar,
}

#[derive(Clone, Default)]
pub(super) struct OutputTail(Arc<Capture>);

impl OutputTail {
    pub(super) fn attach(command: &mut Command) -> io::Result<Self> {
        let (mut reader, writer) = io::pipe()?;
        let stderr = writer.try_clone()?;
        let tail = Self::default();
        let capture = tail.clone();
        thread::Builder::new()
            .name("zipeek-sidecar-output".into())
            .spawn(move || {
                let mut buffer = [0; 4096];
                loop {
                    match reader.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(count) => capture.append(&buffer[..count]),
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
                if let Ok(mut state) = capture.0.state.lock() {
                    state.finished = true;
                    capture.0.ready.notify_all();
                }
            })?;
        command
            .stdout(Stdio::from(writer))
            .stderr(Stdio::from(stderr));
        Ok(tail)
    }

    fn append(&self, bytes: &[u8]) {
        if let Ok(mut state) = self.0.state.lock() {
            for &byte in bytes {
                if state.bytes.len() == LIMIT {
                    state.bytes.pop_front();
                }
                state.bytes.push_back(byte);
            }
        }
    }

    pub(super) fn describe_exit(&self, message: String) -> String {
        if let Ok(state) = self.0.state.lock() {
            drop(
                self.0
                    .ready
                    .wait_timeout_while(state, Duration::from_millis(100), |state| !state.finished),
            );
        }
        self.describe(message)
    }

    pub(super) fn describe(&self, message: String) -> String {
        let Ok(state) = self.0.state.lock() else {
            return message;
        };
        if state.bytes.is_empty() {
            return message;
        }
        let bytes: Vec<_> = state.bytes.iter().copied().collect();
        format!(
            "{message}\n\nRecent service output (up to 16 KiB):\n{}",
            String::from_utf8_lossy(&bytes)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{LIMIT, OutputTail};

    #[test]
    fn retains_only_latest_output() {
        let tail = OutputTail::default();
        tail.append(&vec![b'a'; LIMIT]);
        tail.append(b"last error");
        let state = tail.0.state.lock().unwrap();
        assert_eq!(state.bytes.len(), LIMIT);
        assert_eq!(
            state
                .bytes
                .iter()
                .rev()
                .take(10)
                .copied()
                .collect::<Vec<_>>()
                .as_slice(),
            b"rorre tsal"
        );
    }
}
