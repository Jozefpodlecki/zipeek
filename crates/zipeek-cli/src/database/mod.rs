use crate::cli;
mod approved;
mod candidate;
mod compress;
mod generate;
mod install;
mod manifest;
mod preload;
mod schema;

use crate::error::Result;
pub use approved::install_approved;
pub use compress::compress_latest;
pub use generate::{check, generate};
pub use install::install;
pub use schema::check as check_dictionary_schema;
use manifest::validate;
pub use manifest::{installed_native_dictionary, is_dictionary_bundle_path};
pub use preload::{installed_web_asset, update_html};
use std::path::Path;

pub fn browse_check(root: &Path) -> Result<()> {
    let installed = root.join(cli::STATIC_ROOT);
    let report = validate(root, &installed, false)?.report;
    let tables = report["tables"]
        .as_array()
        .ok_or("Missing dictionary tables")?;
    for name in ["word_search_documents", "word_search_keys"] {
        if !tables.iter().any(|table| table.as_str() == Some(name)) {
            return Err(format!("Installed dictionary is missing search table {name}").into());
        }
    }
    println!("Installed dictionary bundle and Browse/search schema verified");
    Ok(())
}

pub fn validate_candidate(root: &Path, bundle: &Path) -> Result<()> {
    validate(root, bundle, false).map(|_| ())
}

#[cfg(test)]
mod tests;
