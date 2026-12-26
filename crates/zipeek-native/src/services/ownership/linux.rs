use std::ptr::null;
use std::{
    fs, io,
    net::IpAddr,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::fs::MetadataExt,
    },
    path::{Path, PathBuf},
};

use super::ProcessIdentityError;
use crate::services::registry::ServiceKey;
use zipeek_local_tls::service::ServiceIdentity;

pub struct RecoveredProcess {
    handle: OwnedFd,
    pid: u32,
    start_ticks: u64,
}

impl RecoveredProcess {
    pub fn open(pid: u32) -> io::Result<Self> {
        let pid = i32::try_from(pid).map_err(io::Error::other)?;
        let descriptor = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0u32) };
        if descriptor < 0 {
            return Err(io::Error::last_os_error());
        }
        let handle = unsafe { OwnedFd::from_raw_fd(descriptor as i32) };
        let pid = pid as u32;
        let start_ticks = start_ticks(&process_directory(pid))?;
        Ok(Self {
            handle,
            pid,
            start_ticks,
        })
    }

    pub fn id(&self) -> u32 {
        self.pid
    }

    pub fn verify(
        &mut self,
        kind: ServiceKey,
        expected: &Path,
    ) -> Result<(), ProcessIdentityError> {
        self.verify_identity(expected)?;
        let root = process_directory(self.pid);
        if !owns_listener(kind, &root)? {
            return Err(ProcessIdentityError::Mismatch("loopback listening socket"));
        }
        if self.has_exited()? || start_ticks(&root)? != self.start_ticks {
            return Err(ProcessIdentityError::Mismatch("process lifetime changed"));
        }
        Ok(())
    }

    pub fn verify_identity(&mut self, expected: &Path) -> Result<(), ProcessIdentityError> {
        if self.has_exited()? {
            return Err(ProcessIdentityError::Mismatch("process already exited"));
        }
        let root = process_directory(self.pid);
        if start_ticks(&root)? != self.start_ticks {
            return Err(ProcessIdentityError::Mismatch("process lifetime changed"));
        }
        verify_executable(&root, expected)
    }

    pub fn has_exited(&mut self) -> io::Result<bool> {
        let mut descriptor = libc::pollfd {
            fd: self.handle.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let result = unsafe { libc::poll(&mut descriptor, 1, 0) };
        if result < 0 {
            return Err(io::Error::last_os_error());
        }
        if descriptor.revents & (libc::POLLERR | libc::POLLNVAL) != 0 {
            return Err(io::Error::other("Invalid acquired process handle"));
        }
        Ok(descriptor.revents & (libc::POLLIN | libc::POLLHUP) != 0)
    }

    pub fn kill(&mut self) -> io::Result<()> {
        let result = unsafe {
            libc::syscall(
                libc::SYS_pidfd_send_signal,
                self.handle.as_raw_fd(),
                libc::SIGKILL,
                null::<libc::siginfo_t>(),
                0u32,
            )
        };
        if result < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

pub fn verify_spawned(
    kind: ServiceKey,
    identity: &ServiceIdentity,
    expected: &Path,
) -> Result<(), ProcessIdentityError> {
    let root = process_directory(identity.process_id);
    let start = start_ticks(&root)?;
    verify_listener(kind, &root, expected)?;
    if start_ticks(&root)? != start {
        return Err(ProcessIdentityError::Mismatch("process lifetime changed"));
    }
    Ok(())
}

fn verify_listener(
    kind: ServiceKey,
    root: &Path,
    expected: &Path,
) -> Result<(), ProcessIdentityError> {
    verify_executable(root, expected)?;
    if !owns_listener(kind, root)? {
        return Err(ProcessIdentityError::Mismatch("loopback listening socket"));
    }
    Ok(())
}

fn verify_executable(root: &Path, expected: &Path) -> Result<(), ProcessIdentityError> {
    if fs::read_link(root.join("exe"))? != expected.canonicalize()? {
        return Err(ProcessIdentityError::Mismatch("executable path"));
    }
    if fs::metadata(root)?.uid() != fs::metadata("/proc/self")?.uid() {
        return Err(ProcessIdentityError::Mismatch("process user"));
    }
    Ok(())
}

fn process_directory(pid: u32) -> PathBuf {
    PathBuf::from(format!("/proc/{pid}"))
}

fn start_ticks(root: &Path) -> io::Result<u64> {
    let stat = fs::read_to_string(root.join("stat"))?;
    stat.rsplit_once(')')
        .and_then(|(_, fields)| fields.split_whitespace().nth(19))
        .and_then(|ticks| ticks.parse().ok())
        .ok_or_else(|| io::Error::other("Invalid Linux process start time"))
}

fn owns_listener(kind: ServiceKey, process: &Path) -> io::Result<bool> {
    let address = kind.address();
    let IpAddr::V4(ip) = address.ip() else {
        return Ok(false);
    };
    let local = format!(
        "{:08X}:{:04X}",
        u32::from_ne_bytes(ip.octets()),
        address.port()
    );
    let table = fs::read_to_string(process.join("net/tcp"))?;
    let sockets = table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.get(1) == Some(&local.as_str()) && fields.get(3) == Some(&"0A") {
                fields.get(9).map(|inode| format!("socket:[{inode}]"))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    for descriptor in fs::read_dir(process.join("fd"))? {
        let descriptor = descriptor?;
        match fs::read_link(descriptor.path()) {
            Ok(target)
                if sockets
                    .iter()
                    .any(|socket| target.as_os_str() == socket.as_str()) =>
            {
                return Ok(true);
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(false)
}
