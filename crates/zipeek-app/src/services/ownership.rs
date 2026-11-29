use super::registry::ServiceKey;

use std::io::Result as IoResult;
use std::path::Path;

#[cfg(windows)]
mod windows {
    use std::process::id as process_id;
    use super::super::registry::ServiceKey;
    use serde::{Deserialize, Serialize};
    use std::{
        env,
        ffi::OsString,
        fs, io,
        os::windows::{ffi::OsStringExt, process::ExitStatusExt},
        path::{Path, PathBuf},
        process::ExitStatus,
    };

    type Handle = isize;
    const PROCESS_TERMINATE: u32 = 0x0001;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 258;
    const INFINITE: u32 = 0xffff_ffff;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, process_id: u32) -> Handle;
        fn CloseHandle(handle: Handle) -> i32;
        fn GetProcessTimes(
            handle: Handle,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn QueryFullProcessImageNameW(
            handle: Handle,
            flags: u32,
            path: *mut u16,
            length: *mut u32,
        ) -> i32;
        fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
        fn TerminateProcess(handle: Handle, exit_code: u32) -> i32;
        fn GetExitCodeProcess(handle: Handle, exit_code: *mut u32) -> i32;
    }

    #[derive(Serialize, Deserialize)]
    struct OwnershipRecord {
        pid: u32,
        creation_time: u64,
        executable: PathBuf,
        owner_pid: u32,
        owner_creation_time: u64,
    }

    pub(in crate::services) struct RecoveredProcess {
        handle: Handle,
        pid: u32,
    }
    unsafe impl Send for RecoveredProcess {}

    impl Drop for RecoveredProcess {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }

    impl RecoveredProcess {
        fn open(pid: u32) -> io::Result<Self> {
            Self::open_with_access(
                pid,
                PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE,
            )
        }

        fn open_with_access(pid: u32, access: u32) -> io::Result<Self> {
            let handle = unsafe { OpenProcess(access, 0, pid) };
            if handle == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(Self { handle, pid })
        }

        fn creation_time(&self) -> io::Result<u64> {
            let mut zero = FileTime { low: 0, high: 0 };
            let (mut exit, mut kernel, mut user) = (zero, zero, zero);
            if unsafe { GetProcessTimes(self.handle, &mut zero, &mut exit, &mut kernel, &mut user) }
                == 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok((u64::from(zero.high) << 32) | u64::from(zero.low))
        }

        fn executable(&self) -> io::Result<PathBuf> {
            let mut buf = vec![0u16; 32768];
            let mut length = buf.len() as u32;
            if unsafe { QueryFullProcessImageNameW(self.handle, 0, buf.as_mut_ptr(), &mut length) }
                == 0
            {
                return Err(io::Error::last_os_error());
            }
            buf.truncate(length as usize);
            Ok(PathBuf::from(OsString::from_wide(&buf)))
        }

        pub(in crate::services) fn id(&self) -> u32 {
            self.pid
        }

        pub(in crate::services) fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
            match unsafe { WaitForSingleObject(self.handle, 0) } {
                WAIT_TIMEOUT => Ok(None),
                WAIT_OBJECT_0 => {
                    let mut exit_code = 0;
                    if unsafe { GetExitCodeProcess(self.handle, &mut exit_code) } == 0 {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(Some(ExitStatus::from_raw(exit_code)))
                }
                _ => Err(io::Error::last_os_error()),
            }
        }

        pub(in crate::services) fn kill(&mut self) -> io::Result<()> {
            if unsafe { TerminateProcess(self.handle, 1) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }

        pub(in crate::services) fn wait(&mut self) -> io::Result<ExitStatus> {
            if unsafe { WaitForSingleObject(self.handle, INFINITE) } != WAIT_OBJECT_0 {
                return Err(io::Error::last_os_error());
            }
            self.try_wait()?
                .ok_or_else(|| io::Error::other("process not signaled after wait"))
        }
    }

    fn record_path(kind: ServiceKey) -> Option<PathBuf> {
        let folder = env::var_os("LOCALAPPDATA")?;
        Some(
            PathBuf::from(folder)
                .join("Zipeek")
                .join("managed-services")
                .join(format!("{}.json", kind.name())),
        )
    }

    fn same_executable(actual: &Path, expected: &Path) -> bool {
        let Ok(actual) = actual.canonicalize() else {
            return false;
        };
        let Ok(expected) = expected.canonicalize() else {
            return false;
        };
        actual
            .to_string_lossy()
            .eq_ignore_ascii_case(&expected.to_string_lossy())
    }

    pub(in crate::services) fn remember(
        kind: ServiceKey,
        pid: u32,
        executable: &Path,
    ) -> io::Result<()> {
        let process = RecoveredProcess::open(pid)?;
        let actual = process.executable()?;
        if !same_executable(&actual, executable) {
            return Err(io::Error::other("spawned executable identity mismatch"));
        }
        let Some(path) = record_path(kind) else {
            return Err(io::Error::other("LOCALAPPDATA is unset"));
        };
        let record = OwnershipRecord {
            pid,
            creation_time: process.creation_time()?,
            executable: actual,
            owner_pid: process_id(),
            owner_creation_time: RecoveredProcess::open(process_id())?.creation_time()?,
        };
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("invalid record path"))?;
        fs::create_dir_all(parent)?;
        let temporary = path.with_extension(format!("{}.tmp", pid));
        fs::write(
            &temporary,
            serde_json::to_vec(&record).map_err(io::Error::other)?,
        )?;
        if path.exists() {
            fs::remove_file(&path)?;
        }
        if let Err(error) = fs::rename(&temporary, &path) {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
        Ok(())
    }

    pub(in crate::services) fn forget(kind: ServiceKey) {
        if let Some(path) = record_path(kind) {
            let _ = fs::remove_file(path);
        }
    }

    pub(in crate::services) fn recover(
        kind: ServiceKey,
        executable: &Path,
    ) -> Option<RecoveredProcess> {
        let path = record_path(kind)?;
        let bytes = fs::read(&path).ok()?;
        let record: OwnershipRecord = match serde_json::from_slice(&bytes) {
            Ok(record) => record,
            Err(_) => {
                forget(kind);
                return None;
            }
        };
        if record.owner_pid != process_id() {
            match RecoveredProcess::open_with_access(
                record.owner_pid,
                PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE,
            ) {
                Ok(mut owner) => {
                    if owner.creation_time().ok() == Some(record.owner_creation_time)
                        && matches!(owner.try_wait(), Ok(None))
                    {
                        return None;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return None,
                Err(_) => {}
            }
        }
        let process = match RecoveredProcess::open(record.pid) {
            Ok(process) => process,
            Err(_) => {
                forget(kind);
                return None;
            }
        };
        let valid = process.creation_time().ok() == Some(record.creation_time)
            && process.try_executable_matches(&record.executable, executable)
            && matches!(
                unsafe { WaitForSingleObject(process.handle, 0) },
                WAIT_TIMEOUT
            );
        if valid {
            Some(process)
        } else {
            forget(kind);
            None
        }
    }

    impl RecoveredProcess {
        fn try_executable_matches(&self, recorded: &Path, expected: &Path) -> bool {
            self.executable().is_ok_and(|actual| {
                same_executable(&actual, recorded) && same_executable(&actual, expected)
            })
        }
    }
}

#[cfg(windows)]
pub(super) use windows::{RecoveredProcess, forget, recover, remember};

#[cfg(not(windows))]
pub(in crate::services) fn remember(
    _: ServiceKey,
    _: u32,
    _: &Path,
) -> IoResult<()> {
    Ok(())
}
#[cfg(not(windows))]
pub(in crate::services) fn forget(_: ServiceKey) {}

#[cfg(not(windows))]
pub(in crate::services) fn recover(
    _: ServiceKey,
    _: &Path,
) -> Option<()> {
    None
}
