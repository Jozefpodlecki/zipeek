mod backgrounds;
mod certificates;
pub mod command;
pub mod frontend;
pub mod preflight;
mod vendor;

use crate::error::Result;
pub use backgrounds::prepare as backgrounds_prepare;
use std::path::Path;
pub use vendor::{Asset, install, prepare};

pub fn prepare_all(root: &Path) -> Result<()> {
    vendor::prepare_all(root)?;
    vendor::prepare_fonts(root)?;
    backgrounds::prepare(root)?;
    backgrounds::verify(root)
}

pub fn verify_all(root: &Path) -> Result<()> {
    vendor::verify_all(root)?;
    vendor::verify_fonts(root)?;
    backgrounds::verify(root)
}

pub fn verify_desktop(root: &Path) -> Result<()> {
    vendor::verify(root, Asset::Summary)?;
    vendor::verify_fonts(root)?;
    backgrounds::verify(root)
}
