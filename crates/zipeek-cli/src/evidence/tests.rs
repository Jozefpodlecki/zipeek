use chrono::Utc;
use std::fs::read_to_string;

use super::{EvidenceScope, PackOptions, clean, collect::eligible};
use std::env::temp_dir;
use std::fs::{create_dir_all, read_dir, remove_dir_all, write};
use std::path::Path;
use std::process::id;
use std::thread::current;

#[test]
fn export_only_permitted_evidence() {
    assert!(eligible(
        Path::new("run/scenario/steps.jsonl"),
        false,
        false
    ));
    assert!(eligible(Path::new("run/build.log"), false, false));
    assert!(eligible(
        Path::new("run/scenario/video/recording.mp4"),
        false,
        true
    ));
    assert!(!eligible(
        Path::new("run/scenario/video/recording.mp4"),
        false,
        false
    ));
    assert!(eligible(
        Path::new("run/scenario/timeline/checkpoint.png"),
        false,
        false
    ));
    assert!(!eligible(
        Path::new("run/scenario/secret.json"),
        true,
        false
    ));
    assert!(!eligible(
        Path::new("run/scenario/browser.json"),
        false,
        false
    ));
    assert!(eligible(
        Path::new("run/scenario/browser.json"),
        true,
        false
    ));
}

#[test]
fn cleaning_removes_previous_runs_but_preserves_non_e2e_target_files() {
    let root = temp_dir().join(format!("zipeek-e2e-clean-{}-{:?}", id(), current().id()));
    let evidence = root.join("target/e2e");
    create_dir_all(evidence.join("root-123/scene")).unwrap();
    write(evidence.join("root-123/scene/scenario.json"), "{}").unwrap();
    write(evidence.join("old.zip"), "old").unwrap();
    write(root.join("target/keep.txt"), "keep").unwrap();
    assert_eq!(clean(&root).unwrap(), 2);
    assert!(evidence.is_dir());
    assert_eq!(
        read_to_string(root.join("target/keep.txt")).unwrap(),
        "keep"
    );
    assert_eq!(clean(&root).unwrap(), 0);
    remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn cleaning_preflight_refuses_symlink_entries_without_deleting_other_runs() {
    use std::os::unix::fs::symlink;
    let root = temp_dir().join(format!("zipeek-e2e-entry-link-{}", id()));
    let evidence = root.join("target/e2e");
    create_dir_all(&evidence).unwrap();
    write(evidence.join("root-123.json"), "preserve").unwrap();
    symlink(root.join("elsewhere"), evidence.join("unsafe")).unwrap();
    assert!(clean(&root).is_err());
    assert!(evidence.join("root-123.json").is_file());
    remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn cleaning_refuses_symlinked_evidence_directory() {
    use std::os::unix::fs::symlink;
    let root = temp_dir().join(format!("zipeek-e2e-link-{}", id()));
    let outside = root.join("outside");
    create_dir_all(root.join("target")).unwrap();
    create_dir_all(&outside).unwrap();
    write(outside.join("preserve.txt"), "safe").unwrap();
    symlink(&outside, root.join("target/e2e")).unwrap();
    assert!(clean(&root).is_err());
    assert!(outside.join("preserve.txt").is_file());
    remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn all_suite_archive_keeps_evidence_from_separate_runs_in_distinct_paths() {
    use super::pack;
    let root = temp_dir().join(format!("zipeek-e2e-all-{}-{:?}", id(), current().id()));
    let evidence = root.join("target/e2e");
    for (suite, status) in [("root-one", "passed"), ("root-two", "failed")] {
        let case = evidence.join(suite).join("sample");
        create_dir_all(&case).unwrap();
        let report = serde_json::json!({"status": status});
        write(
            case.join("scenario.json"),
            serde_json::to_vec(&report).unwrap(),
        )
        .unwrap();
    }
    let output = root.join("export.zip");
    pack(
        &root,
        PackOptions {
            scope: EvidenceScope::All,
            output: Some(&output),
            diagnostics: false,
            recorder: None,
            include_videos: false,
        },
    )
    .await
    .unwrap();
    let archive = crate::archive::test_support::read_zip(&output)
        .await
        .unwrap();
    assert!(archive.contains_key("root-one/sample/scenario.json"));
    assert!(archive.contains_key("root-two/sample/scenario.json"));
    let manifest = std::str::from_utf8(&archive["manifest.json"]).unwrap();
    let summary: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    assert_eq!(summary["scope"], "all-suites");
    assert_eq!(summary["scenarioCount"], 2);
    assert_eq!(summary["failedCount"], 1);
    drop(archive);
    remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn default_evidence_archive_has_utc_timestamp_and_contains_recordings() {
    use super::pack;
    let root = temp_dir().join(format!(
        "zipeek-e2e-timestamp-{}-{:?}",
        id(),
        current().id()
    ));
    let suite = root.join("target/e2e/root-one/sample");
    create_dir_all(suite.join("video")).unwrap();
    write(suite.join("scenario.json"), r#"{"status":"passed"}"#).unwrap();
    write(suite.join("video/recording.mp4"), b"video-fixture").unwrap();
    let before = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    pack(
        &root,
        PackOptions {
            scope: EvidenceScope::All,
            output: None,
            diagnostics: false,
            recorder: None,
            include_videos: true,
        },
    )
    .await
    .unwrap();
    let after = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let archives = read_dir(root.join("target/e2e"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "zip"))
        .collect::<Vec<_>>();
    assert_eq!(archives.len(), 1);
    let name = archives[0].file_name().unwrap().to_string_lossy();
    assert!(
        name == format!("zipeek-e2e-all-{before}.zip")
            || name == format!("zipeek-e2e-all-{after}.zip"),
        "unexpected evidence archive name: {name}"
    );
    let archive = crate::archive::test_support::read_zip(&archives[0])
        .await
        .unwrap();
    assert!(archive.contains_key("root-one/sample/video/recording.mp4"));
    let manifest = std::str::from_utf8(&archive["manifest.json"]).unwrap();
    let metadata: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    assert_eq!(metadata["videosIncluded"], true);
    assert_eq!(metadata["recordingCount"], 1);
    assert!(metadata["generatedAtUtc"].as_str().is_some());
    drop(archive);
    remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn all_suite_archive_does_not_package_unrelated_target_directories() {
    use super::pack;
    let root = temp_dir().join(format!("zipeek-e2e-scope-{}", id()));
    let evidence = root.join("target/e2e");
    let case = evidence.join("root-one/scenario");
    create_dir_all(&case).unwrap();
    write(case.join("summary.txt"), "valid").unwrap();
    let unrelated = evidence.join("other-folder");
    create_dir_all(&unrelated).unwrap();
    write(unrelated.join("failure.txt"), "must not export").unwrap();
    let output = root.join("evidence.zip");
    pack(
        &root,
        PackOptions {
            scope: EvidenceScope::All,
            output: Some(&output),
            diagnostics: false,
            recorder: None,
            include_videos: false,
        },
    )
    .await
    .unwrap();
    let archive = crate::archive::test_support::read_zip(&output)
        .await
        .unwrap();
    assert!(archive.contains_key("root-one/scenario/summary.txt"));
    assert!(!archive.contains_key("other-folder/failure.txt"));
    drop(archive);
    remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn pack_skips_dist_and_recordings_by_default_but_preserves_failure_evidence() {
    use super::pack;
    let root = temp_dir().join(format!("zipeek-e2e-small-{}-{:?}", id(), current().id()));
    let suite = root.join("target/e2e/root-evidence");
    let case = suite.join("broken");
    create_dir_all(case.join("video")).unwrap();
    create_dir_all(suite.join("dist/vendor")).unwrap();
    write(suite.join("dist/hanzi.duckdb"), vec![7; 1024]).unwrap();
    write(suite.join("dist/vendor/wasm.wasm"), vec![8; 1024]).unwrap();
    write(case.join("scenario.json"), r#"{"status":"failed"}"#).unwrap();
    write(case.join("failure.txt"), "failed step").unwrap();
    write(suite.join("trunk.log"), "startup log").unwrap();
    write(case.join("video/recording.mp4"), vec![3; 1024]).unwrap();
    let output = root.join("compact.zip");
    pack(
        &root,
        PackOptions {
            scope: EvidenceScope::All,
            output: Some(&output),
            diagnostics: false,
            recorder: None,
            include_videos: false,
        },
    )
    .await
    .unwrap();
    let archive = crate::archive::test_support::read_zip(&output)
        .await
        .unwrap();
    assert!(archive.contains_key("root-evidence/broken/failure.txt"));
    assert!(archive.contains_key("root-evidence/trunk.log"));
    assert!(archive.contains_key("root-evidence/broken/scenario.json"));
    assert!(!archive.contains_key("root-evidence/broken/video/recording.mp4"));
    assert!(!archive.contains_key("root-evidence/dist/hanzi.duckdb"));
    let manifest = std::str::from_utf8(&archive["manifest.json"]).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&manifest).unwrap()["recordingCount"],
        0
    );
    drop(archive);
    let videos = root.join("with-videos.zip");
    pack(
        &root,
        PackOptions {
            scope: EvidenceScope::All,
            output: Some(&videos),
            diagnostics: false,
            recorder: None,
            include_videos: true,
        },
    )
    .await
    .unwrap();
    let archive = crate::archive::test_support::read_zip(&videos)
        .await
        .unwrap();
    assert!(archive.contains_key("root-evidence/broken/video/recording.mp4"));
    assert!(!archive.contains_key("root-evidence/dist/vendor/wasm.wasm"));
    drop(archive);
    remove_dir_all(root).unwrap();
}
