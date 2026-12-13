use super::inputs::{prepared_inputs, web_root};
use super::{Asset, PREPARE_VERSION};
use crate::error::Result;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn digest(path: &Path) -> Result<String> {
    Ok(crate::integrity::hash_file(path)?.1)
}

pub(super) fn fingerprint(web: &Path, asset: Asset) -> Result<Value> {
    let mut items = Vec::new();
    for path in prepared_inputs(web, asset)? {
        items.push(json!([
            path.strip_prefix(web)?.to_string_lossy().replace('\\', "/"),
            digest(&path)?
        ]));
    }
    items.sort_by(|left, right| left[0].as_str().cmp(&right[0].as_str()));
    items.dedup();
    Ok(json!({"format": PREPARE_VERSION, "asset": asset.name(), "inputs": items}))
}

pub(super) fn stamp_path(web: &Path, asset: Asset) -> PathBuf {
    web.join("static/vendor")
        .join(asset.name())
        .join(".zipeek-prepared.json")
}

pub fn verify(root: &Path, asset: Asset) -> Result<()> {
    let web = web_root(root);
    let stamp = stamp_path(&web, asset);
    let data: Value = serde_json::from_slice(&fs::read(&stamp).map_err(|_| {
        format!(
            "Missing prepared {} assets ({}). Run cargo make prepare-assets",
            asset.name(),
            stamp.display()
        )
    })?)?;
    let expected = fingerprint(&web, asset)?;
    if data["source"] != expected {
        return Err(format!(
            "Stale {} assets; run cargo make prepare-assets",
            asset.name()
        )
        .into());
    }
    let dir = web.join("static/vendor").join(asset.name());
    for name in asset.files() {
        let path = dir.join(name);
        if !path.is_file() {
            return Err(format!(
                "Missing prepared asset {}; run cargo make prepare-assets",
                path.display()
            )
            .into());
        }
        let hash = digest(&path)?;
        if data["outputs"][*name].as_str() != Some(hash.as_str()) {
            return Err(format!(
                "Missing or changed prepared asset {}; run cargo make prepare-assets",
                path.display()
            )
            .into());
        }
    }
    Ok(())
}

pub fn verify_all(root: &Path) -> Result<()> {
    for asset in [Asset::Duckdb, Asset::Summary] {
        verify(root, asset)?;
    }
    println!("Web assets verified (DuckDB-WASM, Arrow, summary)");
    Ok(())
}

pub(super) fn stamp(root: &Path, asset: Asset) -> Result<()> {
    let web = web_root(root);
    let output = web.join("static/vendor").join(asset.name());
    let mut outputs = serde_json::Map::new();
    for name in asset.files() {
        outputs.insert((*name).to_string(), json!(digest(&output.join(name))?));
    }
    let stamp = json!({"source": fingerprint(&web, asset)?, "outputs": outputs});
    fs::write(stamp_path(&web, asset), serde_json::to_vec_pretty(&stamp)?)?;
    verify(root, asset)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires the prepared local npm vendor inputs"]
    fn fingerprints_match_normal_and_verbatim_workspace_paths() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()?;
        let ordinary = PathBuf::from(root.to_string_lossy().trim_start_matches(r"\\?\"));
        for asset in [Asset::Duckdb, Asset::Summary] {
            assert_eq!(
                fingerprint(&web_root(&root), asset)?,
                fingerprint(&web_root(&ordinary), asset)?
            );
        }
        Ok(())
    }
}
