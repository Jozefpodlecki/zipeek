use serde_json::Value;
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::Path,
    process::id,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_SESSION_BYTES: u64 = 64 * 1024 * 1024;
static NEXT_LOG: AtomicU64 = AtomicU64::new(0);

pub struct DiagnosticsLog {
    file: File,
    written: u64,
}

impl DiagnosticsLog {
    pub fn open(directory: &Path) -> Result<Self, String> {
        fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_millis();
        let sequence = NEXT_LOG.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!("session-{timestamp}-{}-{sequence}.jsonl", id()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options.open(&path).map_err(|error| error.to_string())?;
        eprintln!("INFO DuckDB diagnostic log: {}", path.display());
        Ok(Self { file, written: 0 })
    }

    pub fn record(&mut self, event: &Value) -> Result<(), String> {
        let mut bytes = serde_json::to_vec(event).map_err(|error| error.to_string())?;
        bytes.push(b'\n');
        let size = bytes.len() as u64;
        if self.written.saturating_add(size) > MAX_SESSION_BYTES {
            return Err("DuckDB diagnostic log reached its 64 MiB session limit; restart to create another log".into());
        }
        self.written += size;
        self.file
            .write_all(&bytes)
            .and_then(|_| self.file.sync_data())
            .map_err(|error| format!("Write DuckDB diagnostic log: {error}"))
    }
}
