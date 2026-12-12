use crate::cli;
use crate::integrity;
use std::env::temp_dir;
use std::process::id;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
#[test]
fn native_selection_uses_verified_manifest_without_a_browser_gzip() -> super::Result<()> {
    let root = temp_dir().join(format!(
        "zipeek-native-dictionary-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    let bundle = root.join(cli::STATIC_ROOT);
    fs::create_dir_all(&bundle)?;
    let name = "hanzi-20261124-214934.duckdb";
    let path = bundle.join(name);
    fs::write(&path, b"test dictionary")?;
    let (size, digest) = integrity::hash_file(&path)?;
    let mut report = serde_json::json!({"engine":"v2.0.0","storage_compatibility":"v2.0.0","files":[{"path":name,"size_bytes":size,"sha256":digest}]});
    let manifest = bundle.join("hanzi.manifest.json");
    fs::write(&manifest, serde_json::to_vec(&report)?)?;
    assert_eq!(super::installed_native_dictionary(&root)?.path, path);
    fs::write(&path, b"tampered dictionary")?;
    assert!(super::installed_native_dictionary(&root).is_err());
    report["files"][0]["path"] = "../outside.duckdb".into();
    fs::write(&manifest, serde_json::to_vec(&report)?)?;
    assert!(super::installed_native_dictionary(&root).is_err());
    let duplicate = report["files"][0].clone();
    report["files"].as_array_mut().unwrap().push(duplicate);
    fs::write(&manifest, serde_json::to_vec(&report)?)?;
    assert!(super::installed_native_dictionary(&root).is_err());
    fs::remove_dir_all(root)?;
    Ok(())
}

use super::{install::install_dictionary_files, manifest::MANIFEST, update_html};
use std::fs;
#[test]
fn preload_update_preserves_manifest_hint() {
    let html = r#"<link id="dictionary-manifest-preload" rel="preload" as="fetch" href="hanzi.manifest.json"><link id="dictionary-preload" rel="preload" as="fetch" href=""><link rel="stylesheet" href="">"#;
    let updated = update_html(html, "hanzi-20261107-120000.duckdb.gz").unwrap();
    assert!(updated.contains("href=\"hanzi.manifest.json\""));
    assert!(updated.contains("href=\"hanzi-20261107-120000.duckdb.gz\""));
    assert!(updated.contains("rel=\"stylesheet\" href=\"\""));
    assert!(update_html(html, "../bad.duckdb").is_err());
    assert!(update_html(&updated, "hanzi.duckdb").is_err());
}
#[test]
fn installing_dictionary_preserves_unrelated_static_assets() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = temp_dir().join(format!("zipeek-db-install-{}-{unique}", id()));
    let stage = root.join("stage");
    let dest = root.join("static");
    let backup = root.join("backup");
    let html = root.join("index.html");
    fs::create_dir_all(stage.join("notices")).unwrap();
    fs::create_dir_all(dest.join("practice")).unwrap();
    fs::create_dir_all(dest.join("courses")).unwrap();
    fs::create_dir_all(dest.join("brand")).unwrap();
    fs::write(dest.join("practice/white-tiger.webp"), b"white tiger").unwrap();
    fs::write(dest.join("courses/card.png"), b"course image").unwrap();
    fs::write(dest.join("brand/logo.png"), b"brand image").unwrap();
    fs::write(dest.join("custom.txt"), b"unrelated asset").unwrap();
    fs::write(dest.join("hanzi-20261106-111200.duckdb"), b"old db").unwrap();
    fs::write(dest.join("hanzi-20261106-111200.duckdb.gz"), b"old gz").unwrap();
    fs::write(dest.join("hanzi.manifest.json"), b"old manifest").unwrap();
    fs::write(stage.join("hanzi-20261117-200000.duckdb"), b"new db").unwrap();
    fs::write(stage.join("hanzi-20261117-200000.duckdb.gz"), b"new gz").unwrap();
    fs::write(stage.join("hanzi.manifest.json"), b"new manifest").unwrap();
    fs::write(&html, b"original html").unwrap();
    let names = vec![
        "hanzi-20261117-200000.duckdb".to_owned(),
        "hanzi-20261117-200000.duckdb.gz".to_owned(),
        MANIFEST.to_owned(),
    ];
    install_dictionary_files(&stage, &dest, &backup, &html, "new html", &names).unwrap();
    for (path, expected) in [
        ("practice/white-tiger.webp", b"white tiger".as_slice()),
        ("courses/card.png", b"course image".as_slice()),
        ("brand/logo.png", b"brand image".as_slice()),
        ("custom.txt", b"unrelated asset".as_slice()),
        ("hanzi-20261117-200000.duckdb", b"new db".as_slice()),
        ("hanzi-20261117-200000.duckdb.gz", b"new gz".as_slice()),
    ] {
        assert_eq!(fs::read(dest.join(path)).unwrap(), expected);
    }
    assert!(!dest.join("hanzi-20261106-111200.duckdb").exists());
    assert!(!dest.join("hanzi-20261106-111200.duckdb.gz").exists());
    assert_eq!(
        fs::read(backup.join("hanzi-20261106-111200.duckdb")).unwrap(),
        b"old db"
    );
    assert_eq!(
        fs::read(backup.join("hanzi.manifest.json")).unwrap(),
        b"old manifest"
    );
    assert_eq!(fs::read(&html).unwrap(), b"new html");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn install_rejects_unrelated_manifest_paths_without_touching_assets() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = temp_dir().join(format!("zipeek-db-reject-{}-{unique}", id()));
    let stage = root.join("stage");
    let dest = root.join("static");
    fs::create_dir_all(stage.join("practice")).unwrap();
    fs::create_dir_all(dest.join("practice")).unwrap();
    fs::write(stage.join("practice/white-tiger.webp"), b"injected").unwrap();
    fs::write(dest.join("practice/white-tiger.webp"), b"original").unwrap();
    let html = root.join("index.html");
    fs::write(&html, b"original html").unwrap();
    assert!(
        install_dictionary_files(
            &stage,
            &dest,
            &root.join("backup"),
            &html,
            "new html",
            &["practice/white-tiger.webp".to_owned()],
        )
        .is_err()
    );
    assert_eq!(
        fs::read(dest.join("practice/white-tiger.webp")).unwrap(),
        b"original"
    );
    assert_eq!(fs::read(&html).unwrap(), b"original html");
    fs::remove_dir_all(root).unwrap();
}
