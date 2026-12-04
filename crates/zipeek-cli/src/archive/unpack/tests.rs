use std::{
    env::temp_dir,
    fs::{create_dir_all, read_to_string, remove_dir_all, write},
    path::{Path, PathBuf},
    process::id,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::fs as async_fs;

use crate::archive::pack as pack_archive;

use super::{
    extract::{ArchiveLimits, extract_with_limits},
    install::{protected_generated_asset, rollback},
    *,
};

#[tokio::test]
async fn archive_limits_reject_excessive_entry_size_count_and_total() -> Result<()> {
    let parent = temp_dir().join(format!(
        "zipeek-archive-limit-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    create_dir_all(&parent)?;
    let archive = parent.join("source.zip");
    crate::archive::test_support::create_zip(
        &archive,
        &[("first.txt", &[b'x'; 16]), ("second.txt", &[b'x'; 16])],
    )
    .await?;
    let stage = parent.join("stage");
    let defaults = ArchiveLimits {
        entries: 2,
        entry_bytes: 16,
        total_bytes: 32,
    };
    assert!(
        extract_with_limits(&archive, &stage, defaults)
            .await
            .is_ok()
    );
    let too_many = ArchiveLimits {
        entries: 1,
        ..defaults
    };
    assert!(
        extract_with_limits(&archive, &stage, too_many)
            .await
            .is_err()
    );
    let too_large = ArchiveLimits {
        entry_bytes: 15,
        ..defaults
    };
    assert!(
        extract_with_limits(&archive, &stage, too_large)
            .await
            .is_err()
    );
    let too_much = ArchiveLimits {
        total_bytes: 31,
        ..defaults
    };
    assert!(
        extract_with_limits(&archive, &stage, too_much)
            .await
            .is_err()
    );
    remove_dir_all(&parent)?;
    Ok(())
}

#[tokio::test]
async fn archive_rejects_case_colliding_source_files() -> Result<()> {
    let parent = temp_dir().join(format!(
        "zipeek-case-collision-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    create_dir_all(&parent)?;
    let archive = parent.join("source.zip");
    crate::archive::test_support::create_zip(
        &archive,
        &[
            ("docs/Readme.md", b"fixture"),
            ("docs/README.md", b"fixture"),
        ],
    )
    .await?;
    let result = extract(&archive, &parent.join("stage")).await;
    assert!(result.is_err());
    remove_dir_all(parent)?;
    Ok(())
}

#[tokio::test]
async fn interrupted_move_restore_uses_saved_originals() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-rollback-move-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let backup = root.join("target/zipeek-unpack/rollback");
    async_fs::create_dir_all(&backup).await?;
    async_fs::write(root.join("README.md"), "replacement").await?;
    async_fs::write(root.join("NEW.md"), "new").await?;
    async_fs::write(backup.join("README.md"), "original").await?;
    rollback(
        &root,
        &backup,
        &[("README.md".into(), true), ("NEW.md".into(), false)],
        &[],
    )
    .await?;
    assert_eq!(
        async_fs::read_to_string(root.join("README.md")).await?,
        "original"
    );
    assert!(!root.join("NEW.md").exists());
    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[tokio::test]
async fn incomplete_rollback_refuses_reinstall() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-recovery-guard-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let rollback = root.join("target/zipeek-unpack/rollback");
    async_fs::create_dir_all(&rollback).await?;
    async_fs::write(rollback.join("README.md"), "recoverable").await?;
    let stage = root.join("target/zipeek-unpack/stage");
    async_fs::create_dir_all(&stage).await?;
    async_fs::write(stage.join("README.md"), "new").await?;
    assert!(
        restore(&root, &stage, Path::new("fixture.zip"))
            .await
            .is_err()
    );
    assert_eq!(
        async_fs::read_to_string(rollback.join("README.md")).await?,
        "recoverable"
    );
    assert!(!root.join("README.md").exists());
    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[tokio::test]
async fn staged_files_install_by_move_and_remove_temporary_rollback() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-archive-move-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let stage = root.join("target/zipeek-unpack/stage");
    async_fs::create_dir_all(&stage).await?;
    async_fs::write(root.join("README.md"), "previous").await?;
    async_fs::write(stage.join("README.md"), "replacement").await?;
    async_fs::write(stage.join("NEW.md"), "new").await?;
    restore(&root, &stage, Path::new("fixture.zip")).await?;
    assert_eq!(
        async_fs::read_to_string(root.join("README.md")).await?,
        "replacement"
    );
    assert_eq!(async_fs::read_to_string(root.join("NEW.md")).await?, "new");
    assert!(!stage.join("README.md").exists());
    assert!(!stage.join("NEW.md").exists());
    assert!(!async_fs::try_exists(root.join("target/zipeek-unpack/rollback")).await?);
    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[test]
fn generated_web_assets_are_not_restored() {
    assert!(!protected_generated_asset(Path::new(
        "crates/zipeek-web/index.html"
    )));
    assert!(protected_generated_asset(Path::new(
        "crates/zipeek-web/static/hanzi.manifest.json"
    )));
    assert!(protected_generated_asset(Path::new(
        "crates/zipeek-web/static/hanzi.duckdb.gz"
    )));
    assert!(protected_generated_asset(Path::new(
        "crates/zipeek-web/static/hanzi-strokes/characters.json"
    )));
    assert!(!protected_generated_asset(Path::new(
        "crates/zipeek-web/static/courses/grammar-autumn-bridge.png"
    )));
    assert!(!protected_generated_asset(Path::new(
        "crates/zipeek-web/static/courses/pinyin-landscape.png"
    )));
    assert!(!protected_generated_asset(Path::new(
        "crates/zipeek-web/static/brand/zipeek-mark.png"
    )));
    assert!(!protected_generated_asset(Path::new(
        "crates/zipeek-web/static/practice/dragon.webp"
    )));
    assert!(protected_generated_asset(Path::new(
        "crates/zipeek-web/static/docs/index.json"
    )));
    assert!(!protected_generated_asset(Path::new(
        "crates/zipeek-web/src/main.rs"
    )));
}

#[tokio::test]
async fn restoring_source_preserves_regenerated_web_assets() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-preserve-assets-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let stage = root.join("target/fixture-stage");
    for directory in [&root, &stage] {
        async_fs::create_dir_all(directory.join("crates/zipeek-web/static")).await?;
        async_fs::create_dir_all(directory.join("crates/zipeek-web/src")).await?;
    }
    for file in [
        "index.html",
        "static/hanzi.manifest.json",
        "static/hanzi.duckdb.gz",
    ] {
        let path = format!("crates/zipeek-web/{file}");
        async_fs::write(root.join(&path), "locally-generated").await?;
        async_fs::write(stage.join(&path), "archived").await?;
    }
    for directory in [&root, &stage] {
        async_fs::create_dir_all(directory.join("crates/zipeek-web/static/courses")).await?;
    }
    async_fs::write(
        root.join("crates/zipeek-web/static/courses/grammar-autumn-bridge.png"),
        "old-artwork",
    )
    .await?;
    async_fs::write(
        stage.join("crates/zipeek-web/static/courses/grammar-autumn-bridge.png"),
        "new-artwork",
    )
    .await?;
    async_fs::write(
        stage.join("crates/zipeek-web/static/courses/pinyin-landscape.png"),
        "new-pinyin-artwork",
    )
    .await?;
    async_fs::write(
        stage.join("crates/zipeek-web/static/courses/vocabulary-peony-garden.png"),
        "new-vocabulary-artwork",
    )
    .await?;
    async_fs::create_dir_all(stage.join("crates/zipeek-web/static/practice")).await?;
    async_fs::write(
        stage.join("crates/zipeek-web/static/practice/dragon.webp"),
        "new-dragon-artwork",
    )
    .await?;
    async_fs::write(
        stage.join("crates/zipeek-web/src/main.rs"),
        "updated-source",
    )
    .await?;
    async_fs::write(
        root.join("crates/zipeek-web/static/courses/old-unused-image.png"),
        "obsolete",
    )
    .await?;
    async_fs::create_dir_all(root.join("crates/zipeek-web/static/practice")).await?;
    async_fs::write(
        root.join("crates/zipeek-web/static/practice/old-creature.webp"),
        "obsolete",
    )
    .await?;
    restore(&root, &stage, Path::new("fixture.zip")).await?;
    assert!(
        !root
            .join("crates/zipeek-web/static/courses/old-unused-image.png")
            .exists()
    );
    assert!(
        !root
            .join("crates/zipeek-web/static/practice/old-creature.webp")
            .exists()
    );
    for file in [
        "index.html",
        "static/hanzi.manifest.json",
        "static/hanzi.duckdb.gz",
    ] {
        let path = format!("crates/zipeek-web/{file}");
        assert_eq!(
            async_fs::read_to_string(root.join(path)).await?,
            if file == "index.html" {
                "archived"
            } else {
                "locally-generated"
            }
        );
    }
    assert_eq!(
        async_fs::read_to_string(root.join("crates/zipeek-web/src/main.rs")).await?,
        "updated-source"
    );
    assert_eq!(
        async_fs::read_to_string(
            root.join("crates/zipeek-web/static/courses/grammar-autumn-bridge.png")
        )
        .await?,
        "new-artwork"
    );
    assert_eq!(
        async_fs::read_to_string(
            root.join("crates/zipeek-web/static/courses/pinyin-landscape.png")
        )
        .await?,
        "new-pinyin-artwork"
    );

    assert_eq!(
        async_fs::read_to_string(
            root.join("crates/zipeek-web/static/courses/vocabulary-peony-garden.png")
        )
        .await?,
        "new-vocabulary-artwork"
    );

    assert_eq!(
        async_fs::read_to_string(root.join("crates/zipeek-web/static/practice/dragon.webp"))
            .await?,
        "new-dragon-artwork"
    );

    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[tokio::test]
async fn legacy_archive_hanzi_strokes_are_not_extracted() -> Result<()> {
    let parent = temp_dir().join(format!(
        "zipeek-hanzi-unpack-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    create_dir_all(&parent)?;
    let archive = parent.join("legacy.zip");
    crate::archive::test_support::create_zip(
        &archive,
        &[
            (
                "crates/zipeek-web/static/hanzi-strokes/characters.json",
                b"archived",
            ),
            ("README.md", b"retained"),
        ],
    )
    .await?;
    let stage = parent.join("stage");
    extract(&archive, &stage).await?;
    assert!(
        !stage
            .join("crates/zipeek-web/static/hanzi-strokes")
            .exists()
    );
    assert_eq!(read_to_string(stage.join("README.md"))?, "retained");
    remove_dir_all(parent)?;
    Ok(())
}

#[test]
fn complete_source_release_requires_workspace_manifests() -> Result<()> {
    let parent = temp_dir().join(format!(
        "zipeek-release-validation-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let root = parent.join("project");
    let stage = parent.join("stage");
    create_dir_all(&root)?;
    create_dir_all(&stage)?;
    write(root.join("Cargo.toml"), "[workspace]")?;
    assert!(validate_source_stage(&root, &stage).is_err());
    for required in [
        "Cargo.toml",
        "Cargo.lock",
        "Makefile.toml",
        "crates/zipeek-cli/Cargo.toml",
        "crates/zipeek-web/Cargo.toml",
    ] {
        let path = stage.join(required);
        create_dir_all(path.parent().ok_or("invalid fixture path")?)?;
        write(path, "fixture")?;
    }
    validate_source_stage(&root, &stage)?;
    remove_dir_all(parent)?;
    Ok(())
}

#[tokio::test]
async fn rollback_restores_replaced_files_and_directories() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-rollback-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let backup = root.join("target/zipeek-unpack/rollback");
    async_fs::create_dir_all(root.join("docs")).await?;
    async_fs::create_dir_all(backup.join("docs")).await?;
    async_fs::write(root.join("docs/changed.md"), "replacement").await?;
    async_fs::write(backup.join("docs/original.md"), "original").await?;
    async_fs::write(root.join("README.md"), "replacement").await?;
    async_fs::write(backup.join("README.md"), "original").await?;
    rollback(
        &root,
        &backup,
        &[(PathBuf::from("README.md"), true)],
        &[("docs".to_owned(), true)],
    )
    .await?;
    assert_eq!(
        async_fs::read_to_string(root.join("README.md")).await?,
        "original"
    );
    assert_eq!(
        async_fs::read_to_string(root.join("docs/original.md")).await?,
        "original"
    );
    assert!(!async_fs::try_exists(root.join("docs/changed.md")).await?);
    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[tokio::test]
async fn incomplete_release_rejects_before_modifying_checkout() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-incomplete-release-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    async_fs::create_dir_all(&root).await?;
    async_fs::write(root.join("Cargo.toml"), "[workspace]").await?;
    async_fs::write(root.join("README.md"), "old version").await?;
    let archive = root.join("target/incomplete.zip");
    pack_archive(&root, &archive).await?;
    async_fs::write(root.join("README.md"), "local changes").await?;

    assert!(unpack(&root, &archive).await.is_err());
    assert_eq!(
        async_fs::read_to_string(root.join("README.md")).await?,
        "local changes"
    );
    assert!(!async_fs::try_exists(root.join("target/zipeek-unpack/rollback")).await?);
    assert!(!async_fs::try_exists(root.join("target/zipeek-unpack/stage")).await?);
    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[tokio::test]
async fn malformed_zip_does_not_modify_checkout() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-bad-zip-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    async_fs::create_dir_all(&root).await?;
    async_fs::write(root.join("README.md"), "original").await?;
    let archive = root.join("invalid.zip");
    async_fs::write(&archive, "not a ZIP archive").await?;
    assert!(unpack(&root, &archive).await.is_err());
    assert_eq!(
        async_fs::read_to_string(root.join("README.md")).await?,
        "original"
    );
    assert!(!async_fs::try_exists(root.join("target/zipeek-unpack/rollback")).await?);
    assert!(!async_fs::try_exists(root.join("target/zipeek-unpack/stage")).await?);
    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[tokio::test]
async fn old_vendor_preparation_script_is_removed() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-cli-cleanup-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let web_scripts = root.join("crates/zipeek-web/scripts");
    async_fs::create_dir_all(&web_scripts).await?;
    async_fs::write(web_scripts.join("arrow.mjs"), "export const ready = true;").await?;
    let zip = root.join("target/clean.zip");
    pack_archive(&root, &zip).await?;
    async_fs::write(web_scripts.join("prepare-duckdb.cjs"), "outdated").await?;
    unpack(&root, &zip).await?;
    assert!(!async_fs::try_exists(web_scripts.join("prepare-duckdb.cjs")).await?);
    assert!(async_fs::try_exists(web_scripts.join("arrow.mjs")).await?);
    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[tokio::test]
async fn removed_crate_js_and_tests_are_cleared() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-cli-interop-cleanup-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
    ));
    let crate_root = root.join("crates/demo");
    for (directory, filename) in [
        ("src", "lib.rs"),
        ("js", "bridge.js"),
        ("tests", "http_integration.rs"),
    ] {
        let path = crate_root.join(directory);
        async_fs::create_dir_all(&path).await?;
        async_fs::write(path.join(filename), "current").await?;
    }
    let archive = root.join("target/managed.zip");
    pack_archive(&root, &archive).await?;

    async_fs::write(crate_root.join("src/obsolete.rs"), "stale").await?;
    async_fs::write(crate_root.join("js/transport.js"), "stale").await?;
    async_fs::write(crate_root.join("tests/obsolete.rs"), "stale").await?;
    async_fs::write(crate_root.join("local-notes.txt"), "preserve").await?;
    unpack(&root, &archive).await?;

    for (directory, obsolete) in [
        ("src", "obsolete.rs"),
        ("js", "transport.js"),
        ("tests", "obsolete.rs"),
    ] {
        assert!(!async_fs::try_exists(crate_root.join(directory).join(obsolete)).await?);
    }
    assert_eq!(
        async_fs::read_to_string(crate_root.join("local-notes.txt")).await?,
        "preserve",
    );
    assert!(!async_fs::try_exists(root.join("target/zipeek-unpack/rollback")).await?);
    async_fs::remove_dir_all(root).await?;
    Ok(())
}

#[tokio::test]
async fn archive_restores_managed_files_without_persistent_backup() -> Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-cli-test-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let source = root.join("crates/demo/src");
    async_fs::create_dir_all(&source).await?;
    async_fs::write(source.join("lib.rs"), "original").await?;
    async_fs::write(source.join("stale.rs"), "stale").await?;
    let zip = root.join("target/check.zip");
    pack_archive(&root, &zip).await?;
    async_fs::remove_file(source.join("stale.rs")).await?;
    async_fs::write(source.join("lib.rs"), "edited").await?;
    unpack(&root, &zip).await?;
    assert_eq!(
        async_fs::read_to_string(source.join("lib.rs")).await?,
        "original"
    );
    assert_eq!(
        async_fs::read_to_string(source.join("stale.rs")).await?,
        "stale"
    );
    assert!(!async_fs::try_exists(root.join("target/zipeek-unpack/rollback")).await?);
    async_fs::remove_dir_all(root).await?;
    Ok(())
}
