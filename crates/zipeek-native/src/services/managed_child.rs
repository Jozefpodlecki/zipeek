use process_wrap::std::{ChildWrapper, CommandWrap};
#[cfg(windows)]
use process_wrap::std::{CreationFlags, JobObject, KillOnDrop};
#[cfg(unix)]
use process_wrap::std::ProcessGroup;
#[cfg(target_os = "linux")]
use process_wrap::std::PropagateThreadDeath;
use std::{
    io::Result,
    process::{Command, ExitStatus},
};
#[cfg(any(target_os = "linux", not(any(unix, windows))))]
use std::io;
#[cfg(target_os = "linux")]
use std::{
    sync::mpsc::{self, Sender},
    thread,
};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
#[cfg(target_os = "linux")]
const SIGKILL: i32 = 9;

/// The registry owns the containment wrapper for the complete service lifetime.
/// Never unwrap the native child or duplicate the Windows job handle.
pub(super) struct ContainedChild {
    child: Box<dyn ChildWrapper>,
    // Keep the actual spawning thread alive until the registered child is dropped.
    // Tokio blocking workers may retire while their services are still running.
    #[cfg(target_os = "linux")]
    _lifetime: Sender<()>,
}

impl ContainedChild {
    pub(super) fn spawn(command: Command) -> Result<Self> {
        #[cfg(target_os = "linux")]
        {
            let (ready_tx, ready_rx) = mpsc::sync_channel(0);
            let (lifetime, lifetime_rx) = mpsc::channel::<()>();
            let _thread = thread::Builder::new()
                .name("zipeek-sidecar-lifetime".into())
                .spawn(move || {
                    let result = spawn_wrapped(command);
                    if result.is_ok() {
                        if let Err(error) = ready_tx.send(result) {
                            if let Ok(mut child) = error.0 {
                                let _ = child.start_kill();
                                let _ = child.try_wait();
                            }
                            return;
                        }
                        // Disconnection releases this thread. Linux then signals the child
                        // if it is still alive. No periodic polling or shared runtime needed.
                        let _ = lifetime_rx.recv();
                    } else {
                        let _ = ready_tx.send(result);
                    }
                })?;
            let child = ready_rx.recv().map_err(io::Error::other)??;
            Ok(Self {
                child,
                _lifetime: lifetime,
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            Ok(Self {
                child: spawn_wrapped(command)?,
            })
        }
    }

    pub(super) fn id(&self) -> u32 {
        self.child.id()
    }

    pub(super) fn try_wait(&mut self) -> Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    pub(super) fn start_kill(&mut self) -> Result<()> {
        // Unlike ChildWrapper::kill, this does not wait indefinitely. The registry
        // retains its existing bounded wait/reap policy.
        self.child.start_kill()
    }
}

fn spawn_wrapped(command: Command) -> Result<Box<dyn ChildWrapper>> {
    let mut command = CommandWrap::from(command);
    #[cfg(windows)]
    {
        command.wrap(CreationFlags(CREATE_NO_WINDOW));
        command.wrap(JobObject);
        command.wrap(KillOnDrop);
    }
    #[cfg(unix)]
    command.wrap(ProcessGroup::leader());
    #[cfg(target_os = "linux")]
    command.wrap(PropagateThreadDeath::new(SIGKILL)?);
    #[cfg(not(any(unix, windows)))]
    return Err(io::Error::new(io::ErrorKind::Unsupported, "Managed sidecar containment is unsupported on this platform"));
    #[cfg(any(unix, windows))]
    command.spawn()
}
