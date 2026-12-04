mod backgrounds;
pub mod command;
pub mod frontend;
pub mod preflight;
mod vendor;

use std::path::Path;
use crate::error::Result;
pub use backgrounds::prepare as backgrounds_prepare;
pub use vendor::{Asset, install, prepare};

pub fn prepare_all(root: &Path) -> Result<()> {
    vendor::prepare_all(root)?;
    backgrounds::prepare(root)?;
    backgrounds::verify(root)
}

pub fn verify_all(root: &Path) -> Result<()> {
    vendor::verify_all(root)?;
    backgrounds::verify(root)
}

pub fn verify_desktop(root: &Path) -> Result<()> {
    vendor::verify(root, Asset::Summary)?;
    backgrounds::verify(root)
}
