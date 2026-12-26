use std::mem::size_of;
use std::ptr::null_mut;
use std::{
    ffi::{OsString, c_void},
    io,
    net::IpAddr,
    os::windows::{ffi::OsStringExt, process::ExitStatusExt},
    path::{Path, PathBuf},
    process::ExitStatus,
};

use super::ProcessIdentityError;
use crate::services::registry::ServiceKey;

type Handle = isize;
const PROCESS_TERMINATE: u32 = 0x0001;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const SYNCHRONIZE: u32 = 0x0010_0000;
const TOKEN_QUERY: u32 = 0x0008;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
const TCP_TABLE_OWNER_PID_LISTENER: u32 = 3;
const AF_INET: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
struct FileTime {
    low: u32,
    high: u32,
}

#[repr(C)]
struct TokenUser {
    sid: *mut c_void,
    attributes: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(access: u32, inherit: i32, process_id: u32) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
    fn GetCurrentProcess() -> Handle;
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

#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(process: Handle, desired_access: u32, token: *mut Handle) -> i32;
    fn GetTokenInformation(
        token: Handle,
        class: u32,
        information: *mut c_void,
        length: u32,
        returned: *mut u32,
    ) -> i32;
    fn EqualSid(first: *const c_void, second: *const c_void) -> i32;
}

#[link(name = "iphlpapi")]
unsafe extern "system" {
    fn GetExtendedTcpTable(
        table: *mut c_void,
        size: *mut u32,
        order: i32,
        family: u32,
        class: u32,
        reserved: u32,
    ) -> u32;
}

struct ProcessHandle(Handle);

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub struct RecoveredProcess {
    handle: ProcessHandle,
    pid: u32,
    creation_time: u64,
}

impl RecoveredProcess {
    pub fn open(pid: u32) -> io::Result<Self> {
        let handle = unsafe {
            OpenProcess(
                PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE,
                0,
                pid,
            )
        };
        if handle == 0 {
            return Err(io::Error::last_os_error());
        }
        let handle = ProcessHandle(handle);
        let creation_time = creation_time(handle.0)?;
        Ok(Self {
            handle,
            pid,
            creation_time,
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
        if !owns_listener(kind, self.pid)? {
            return Err(ProcessIdentityError::Mismatch("loopback listening socket"));
        }
        if self.try_wait()?.is_some() || creation_time(self.handle.0)? != self.creation_time {
            return Err(ProcessIdentityError::Mismatch("process lifetime changed"));
        }
        Ok(())
    }

    pub fn verify_identity(&mut self, expected: &Path) -> Result<(), ProcessIdentityError> {
        if self.try_wait()?.is_some() || creation_time(self.handle.0)? != self.creation_time {
            return Err(ProcessIdentityError::Mismatch("process lifetime changed"));
        }
        let actual = executable(self.handle.0)?.canonicalize()?;
        let expected = expected.canonicalize()?;
        if actual != expected {
            return Err(ProcessIdentityError::Mismatch("executable path"));
        }
        if !same_user(self.handle.0)? {
            return Err(ProcessIdentityError::Mismatch("process user"));
        }
        Ok(())
    }

    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        match unsafe { WaitForSingleObject(self.handle.0, 0) } {
            WAIT_TIMEOUT => Ok(None),
            WAIT_OBJECT_0 => {
                let mut exit_code = 0;
                if unsafe { GetExitCodeProcess(self.handle.0, &mut exit_code) } == 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(Some(ExitStatus::from_raw(exit_code)))
            }
            _ => Err(io::Error::last_os_error()),
        }
    }

    pub fn kill(&mut self) -> io::Result<()> {
        if unsafe { TerminateProcess(self.handle.0, 1) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

fn creation_time(handle: Handle) -> io::Result<u64> {
    let mut creation = FileTime { low: 0, high: 0 };
    let (mut exit, mut kernel, mut user) = (creation, creation, creation);
    if unsafe { GetProcessTimes(handle, &mut creation, &mut exit, &mut kernel, &mut user) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((u64::from(creation.high) << 32) | u64::from(creation.low))
}

fn executable(handle: Handle) -> io::Result<PathBuf> {
    let mut buffer = vec![0u16; 32768];
    let mut length = buffer.len() as u32;
    if unsafe { QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut length) } == 0 {
        return Err(io::Error::last_os_error());
    }
    buffer.truncate(length as usize);
    Ok(PathBuf::from(OsString::from_wide(&buffer)))
}

fn token_user(process: Handle) -> io::Result<Vec<usize>> {
    let mut token = 0;
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let token = ProcessHandle(token);
    let mut length = 0;
    unsafe {
        GetTokenInformation(token.0, 1, null_mut(), 0, &mut length);
    }
    if length < size_of::<TokenUser>() as u32 || length > 64 * 1024 {
        return Err(io::Error::other("Invalid Windows token user size"));
    }
    let mut buffer = vec![0usize; (length as usize).div_ceil(size_of::<usize>())];
    if unsafe { GetTokenInformation(token.0, 1, buffer.as_mut_ptr().cast(), length, &mut length) }
        == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(buffer)
}

fn same_user(process: Handle) -> io::Result<bool> {
    let actual = token_user(process)?;
    let expected = token_user(unsafe { GetCurrentProcess() })?;
    let actual = unsafe { &*actual.as_ptr().cast::<TokenUser>() };
    let expected = unsafe { &*expected.as_ptr().cast::<TokenUser>() };
    Ok(unsafe { EqualSid(actual.sid, expected.sid) } != 0)
}

fn owns_listener(kind: ServiceKey, pid: u32) -> io::Result<bool> {
    let address = kind.address();
    let IpAddr::V4(ip) = address.ip() else {
        return Ok(false);
    };
    let mut size = 0;
    let result = unsafe {
        GetExtendedTcpTable(
            null_mut(),
            &mut size,
            0,
            AF_INET,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        )
    };
    if result != ERROR_INSUFFICIENT_BUFFER {
        return Err(io::Error::from_raw_os_error(result as i32));
    }
    for _ in 0..3 {
        if size < 4 || size > 16 * 1024 * 1024 {
            return Err(io::Error::other("Invalid Windows TCP table size"));
        }
        let mut table = vec![0u32; (size as usize).div_ceil(4)];
        let result = unsafe {
            GetExtendedTcpTable(
                table.as_mut_ptr().cast(),
                &mut size,
                0,
                AF_INET,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            )
        };
        if result == ERROR_INSUFFICIENT_BUFFER {
            continue;
        }
        if result != 0 {
            return Err(io::Error::from_raw_os_error(result as i32));
        }
        let returned_words = (size as usize) / size_of::<u32>();
        let returned = table
            .get(..returned_words)
            .filter(|words| !words.is_empty())
            .ok_or_else(|| io::Error::other("Invalid returned TCP table size"))?;
        let count = returned[0] as usize;
        let rows = &returned[1..];
        if count > rows.len() / 6 {
            return Err(io::Error::other("Truncated Windows TCP table"));
        }
        return Ok(rows.chunks_exact(6).take(count).any(|row| {
            row[0] == 2
                && row[1] == u32::from_ne_bytes(ip.octets())
                && u16::from_be(row[2] as u16) == address.port()
                && row[5] == pid
        }));
    }
    Err(io::Error::other(
        "Windows TCP table changed during inspection",
    ))
}
