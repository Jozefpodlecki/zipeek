use std::{fs, path::Path};
use crate::error::Result;

pub fn clean(root: &Path) -> Result<usize> {
    let target = root.join("target");
    let e2e = target.join("e2e");
    if !fs::exists(&e2e)? {
        if fs::symlink_metadata(&e2e).is_ok() {
            return Err("Refusing to clean E2E evidence through a symlink".into());
        }
        return Ok(0);
    }
    if fs::symlink_metadata(&target)?.file_type().is_symlink()
        || fs::symlink_metadata(&e2e)?.file_type().is_symlink()
    {
        return Err("Refusing to clean E2E evidence through a symlink".into());
    }
    if !e2e.is_dir() {
        return Err("E2E evidence path is not a directory".into());
    }

    let mut entries = Vec::new();
    for entry in fs::read_dir(&e2e)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if !kind.is_dir() && !kind.is_file() {
            return Err(format!(
                "Refusing to clean special entry: {}",
                entry.path().display()
            )
            .into());
        }
        entries.push((entry.path(), kind.is_dir()));
    }
    for (path, is_dir) in &entries {
        if *is_dir {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    }
    println!(
        "Cleaned {} E2E evidence entries in {}",
        entries.len(),
        e2e.display()
    );
    Ok(entries.len())
}

