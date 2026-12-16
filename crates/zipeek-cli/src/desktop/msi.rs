use std::path::Path;

use clap::ValueEnum;

use crate::error::Result;

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
pub enum MsiProfile {
    #[default]
    Standard,
    WithServices,
}

#[cfg(not(windows))]
pub fn verify(_root: &Path, _path: &Path, _profile: MsiProfile) -> Result<()> {
    Err("MSI verification requires Windows".into())
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::verify;
