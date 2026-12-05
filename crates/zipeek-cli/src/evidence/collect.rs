use crate::error::Result;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn eligible(path: &Path, diagnostics: bool, include_videos: bool) -> bool {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    matches!(
        name,
        "steps.jsonl"
            | "scenario.json"
            | "suite.json"
            | "passed.txt"
            | "failure.txt"
            | "failure.png"
            | "summary.txt"
            | "setup-failure.txt"
            | "browser-failure.txt"
            | "video-failure.txt"
            | "status.json"
            | "build.log"
            | "trunk.log"
            | "static-server.log"
            | "fixture-server.log"
            | "http.log"
    ) || include_videos && name == "recording.mp4"
        || diagnostics && matches!(name, "browser.json" | "ai-fixture-requests.json")
        || path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            == Some("timeline")
            && path.extension().and_then(|ext| ext.to_str()) == Some("png")
}

pub fn collect(
    folder: &Path,
    base: &Path,
    diagnostics: bool,
    include_videos: bool,
    output: &mut Vec<PathBuf>,
) -> Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if fs::symlink_metadata(&path)?.file_type().is_symlink() {
            return Err(format!("Evidence symlink refused: {}", path.display()).into());
        }
        if path.is_dir() {
            if matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some("dist" | "target" | "node_modules" | "vendor")
            ) {
                continue;
            }
            collect(&path, base, diagnostics, include_videos, output)?;
        } else if path.is_file() && eligible(&path, diagnostics, include_videos) {
            let _ = path.strip_prefix(base)?;
            output.push(path);
        }
    }
    Ok(())
}

pub fn latest_suite(e2e: &Path) -> Result<PathBuf> {
    let mut candidates = Vec::new();
    for entry in fs::read_dir(e2e)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() || !entry.file_name().to_string_lossy().starts_with("root-")
        {
            continue;
        }
        let path = entry.path();
        let has_summary = path.join("suite.json").exists() || path.join("summary.txt").exists();
        let mut scenario_files = Vec::new();
        if !has_summary {
            collect(&path, &path, false, false, &mut scenario_files)?;
        }
        if has_summary
            || scenario_files
                .iter()
                .any(|file| file.file_name().is_some_and(|name| name == "scenario.json"))
        {
            candidates.push((entry.metadata()?.modified()?, path));
        }
    }
    candidates.sort_by(|a, b| a.cmp(b));
    Ok(candidates
        .pop()
        .ok_or("No completed E2E evidence run found")?
        .1
        .canonicalize()?)
}
