use std::{error::Error, path::Path};

pub fn prepare_from_upstream(root: &Path) -> Result<usize, Box<dyn Error + Send + Sync>> {
    Ok(zipeek_db_gen::strokes::prepare_source(
        &root.join("crates/zipeek-db-gen/data/MANIFEST.toml"),
    )?)
}
