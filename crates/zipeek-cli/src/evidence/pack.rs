use super::{
    collect::{collect, latest_suite},
    writer,
};
use crate::error::Result;
use chrono::Utc;
use serde_json::{Value, json};
use std::{fs, path::Path};

#[derive(Clone, Copy)]
pub enum EvidenceScope<'a> {
    All,
    Latest,
    Run(&'a Path),
}

pub struct PackOptions<'a> {
    pub scope: EvidenceScope<'a>,
    pub output: Option<&'a Path>,
    pub diagnostics: bool,
    pub recorder: Option<&'a Path>,
    pub include_videos: bool,
}

pub async fn pack(root: &Path, options: PackOptions<'_>) -> Result<()> {
    let PackOptions {
        scope,
        output,
        diagnostics,
        recorder,
        include_videos,
    } = options;
    let e2e = root.join("target/e2e");
    let all = matches!(scope, EvidenceScope::All);
    let source = match scope {
        EvidenceScope::All => e2e.canonicalize()?,
        EvidenceScope::Latest => latest_suite(&e2e)?,
        EvidenceScope::Run(path) => path.canonicalize()?,
    };
    let evidence_root = e2e.canonicalize()?;
    if all && source != evidence_root || !all && source.parent() != Some(evidence_root.as_path()) {
        return Err("E2E suite evidence must be a direct child of target/e2e".into());
    }
    let recorder_bytes = recorder
        .map(|path| -> Result<Vec<u8>> {
            if fs::symlink_metadata(path)?.file_type().is_symlink() {
                return Err("Recorder JSON symlinks are refused".into());
            }
            let bytes = fs::read(path)?;
            let parsed: Value = serde_json::from_slice(&bytes)?;
            if !parsed["steps"].is_array() {
                return Err("Recorder JSON must contain a steps array".into());
            }
            Ok(bytes)
        })
        .transpose()?;
    let mut paths = Vec::new();
    if all {
        for entry in fs::read_dir(&source)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with("root-") {
                if entry.file_type()?.is_symlink() {
                    return Err("E2E suite evidence symlinks are refused".into());
                }
                if entry.file_type()?.is_dir() {
                    collect(
                        &entry.path(),
                        &source,
                        diagnostics,
                        include_videos,
                        &mut paths,
                    )?;
                }
            }
        }
    } else {
        collect(&source, &source, diagnostics, include_videos, &mut paths)?;
    }
    if paths.is_empty() {
        return Err("No E2E evidence files available for packaging".into());
    }
    paths.sort();
    let generated_at = Utc::now();
    let timestamp = generated_at.format("%Y%m%d-%H%M%S");
    let destination = output.map(Path::to_path_buf).unwrap_or_else(|| {
        if all {
            e2e.join(format!("zipeek-e2e-all-{timestamp}.zip"))
        } else {
            e2e.join(format!(
                "zipeek-e2e-{}-{timestamp}.zip",
                source.file_name().unwrap().to_string_lossy()
            ))
        }
    });
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut cases = 0;
    let mut failed = 0;
    let mut videos = 0;
    for path in &paths {
        if path.file_name().is_some_and(|name| name == "scenario.json") {
            cases += 1;
            let value: Value = serde_json::from_slice(&fs::read(path)?)?;
            if value["status"] == "failed" {
                failed += 1;
            }
        }
        if path.file_name().is_some_and(|name| name == "recording.mp4") {
            videos += 1;
        }
    }

    let metadata = json!({
        "format": "zipeek-e2e-evidence-v2",
        "generatedAtUtc": generated_at.to_rfc3339(),
        "scope": if all { "all-suites" } else { "single-suite" },
        "scenarioCount": cases,
        "failedCount": failed,
        "recordingCount": videos,
        "videosIncluded": include_videos,
        "diagnosticsIncluded": diagnostics,
        "recordedFlowIncluded": recorder_bytes.is_some(),
        "warning": "Review evidence before sharing. Screenshots and logs may contain private text or URLs."
    });
    let manifest = serde_json::to_vec_pretty(&metadata)?;
    writer::write_archive(
        &source,
        &destination,
        &paths,
        recorder_bytes.as_deref(),
        &manifest,
    )
    .await?;
    println!("E2E evidence: {}", destination.display());
    Ok(())
}
