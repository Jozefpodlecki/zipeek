use std::env::temp_dir;
use std::process::id;

use crate::error::Result;
use std::fs;
use super::prepare::publish;

#[test]
fn publish_replaces_old_assets_after_staging() -> Result<()> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = temp_dir().join(format!("zipeek-web-publish-{}-{unique}", id()));
    let current = root.join("duckdb");
    let stage = root.join("duckdb.zipeek-staging");
    fs::create_dir_all(&current)?;
    fs::create_dir_all(&stage)?;
    fs::write(current.join("old"), "old")?;
    fs::write(stage.join("new"), "new")?;
    let result = (|| -> Result<()> {
        publish(&stage, &current)?;
        assert!(!current.join("old").exists());
        assert_eq!(fs::read_to_string(current.join("new"))?, "new");
        assert!(!stage.exists());
        assert!(!root.join("duckdb.zipeek-previous").exists());
        Ok(())
    })();
    fs::remove_dir_all(root)?;
    result
}

