use super::SpeechError;
#[cfg(target_os = "windows")]
use crate::desktop_paths::explorer_path;
use std::path::Path;
#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
use std::process::Command;

pub(super) fn open(path: &str) -> Result<(), SpeechError> {
    let path = Path::new(path);
    if !path.is_absolute() || !path.is_dir() {
        return Err(SpeechError::Directory(
            "Cache directory is unavailable".into(),
        ));
    }
    #[cfg(target_os = "windows")]
    let result = Command::new("explorer.exe")
        .arg(explorer_path(path))
        .spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(path).spawn();
    #[cfg(target_os = "linux")]
    let result = Command::new("xdg-open").arg(path).spawn();
    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    return result
        .map(|_| ())
        .map_err(|error| SpeechError::Directory(error.to_string()));
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    Err(SpeechError::Directory(
        "Folder opening is unavailable on this host".into(),
    ))
}
