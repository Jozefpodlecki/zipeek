use async_zip::Compression;
use std::{
    env::temp_dir,
    fs::{self},
    path::{Path, PathBuf},
    process::id,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

use super::{
    writer::{compression_method, write_zip},
    *,
};

fn fixture_root() -> Result<PathBuf> {
    let root = temp_dir().join(format!(
        "zipeek-pack-test-{}-{}-{}",
        id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
        NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(root.join("nested"))?;
    fs::write(root.join("Cargo.toml"), "[workspace]\n")?;
    fs::write(root.join("nested/src.rs"), "fn main() {}\n")?;
    Ok(root)
}

#[test]
fn already_compressed_assets_are_stored_without_recompression() {
    for name in [
        "image.png",
        "image.webp",
        "IMAGE.PNG",
        "archive.zip",
        "dictionary.gz",
        "font.woff2",
        "audio.ogg",
        "picture.avif",
        "code.wasm",
    ] {
        assert_eq!(compression_method(Path::new(name)), Compression::Stored);
    }
    for name in ["source.rs", "characters.json", "README.md"] {
        assert_eq!(compression_method(Path::new(name)), Compression::Deflate);
    }
}

#[tokio::test]
async fn unicode_source_paths_round_trip_with_utf8_headers() -> Result<()> {
    let root = fixture_root()?;
    let name = "词典/成语及俗语词典.json";
    fs::create_dir_all(root.join("词典"))?;
    let contents = "{\"成语\":\"你好\"}";
    fs::write(root.join(name), contents)?;
    let archive = root.join("target/unicode.zip");
    pack(&root, &archive).await?;
    let entries = crate::archive::test_support::read_zip(&archive).await?;
    assert_eq!(
        entries.get(name).map(Vec::as_slice),
        Some(contents.as_bytes())
    );
    let bytes = fs::read(&archive)?;
    let encoded_name = name.as_bytes();
    let mut headers = 0;
    for (signature, flag_offset, name_offset) in [(b"PK\x03\x04", 6, 30), (b"PK\x01\x02", 8, 46)] {
        for (offset, candidate) in bytes.windows(4).enumerate() {
            if candidate == signature
                && bytes.get(offset + name_offset..offset + name_offset + encoded_name.len())
                    == Some(encoded_name)
            {
                let flags = u16::from_le_bytes([
                    bytes[offset + flag_offset],
                    bytes[offset + flag_offset + 1],
                ]);
                assert_ne!(flags & (1 << 11), 0);
                headers += 1;
            }
        }
    }
    assert_eq!(headers, 2);
    let restored = root.join("target/restored");
    crate::archive::unpack(&restored, &archive).await?;
    assert_eq!(fs::read_to_string(restored.join(name))?, contents);
    fs::remove_dir_all(root)?;
    Ok(())
}

#[tokio::test]
async fn nested_output_archive_is_excluded_from_input() -> Result<()> {
    let root = fixture_root()?;
    let archive = root.join("nested/source.zip");
    fs::write(&archive, "previous package")?;
    pack(&root, &archive).await?;
    let entries = crate::archive::test_support::read_zip(&archive).await?;
    assert_eq!(entries.len(), 2);
    assert!(entries.contains_key("Cargo.toml"));
    assert!(entries.contains_key("nested/src.rs"));
    assert!(!entries.contains_key("nested/source.zip"));
    assert!(entries.keys().all(|name| !name.contains("zip.part-")));
    assert!(!root.join("nested/source.zip.part").exists());
    fs::remove_dir_all(root)?;
    Ok(())
}

#[tokio::test]
async fn new_nested_output_archive_excludes_active_temporary_file() -> Result<()> {
    let root = fixture_root()?;
    let archive = root.join("nested/source.zip");

    pack(&root, &archive).await?;

    let entries = crate::archive::test_support::read_zip(&archive).await?;
    assert_eq!(entries.len(), 2);
    assert!(entries.contains_key("Cargo.toml"));
    assert!(entries.contains_key("nested/src.rs"));
    assert!(entries.keys().all(|name| !name.contains("zip.part-")));

    fs::remove_dir_all(root)?;
    Ok(())
}

#[tokio::test]
async fn failed_archive_write_keeps_existing_output_and_cleans_staging() -> Result<()> {
    let root = fixture_root()?;
    let archive = root.join("source.zip");
    fs::write(&archive, "original")?;
    let missing = root.join("missing");
    assert!(
        write_zip(
            &missing,
            &archive,
            crate::archive::paths::SourceFiles::new(&missing)
        )
        .await
        .is_err()
    );
    assert_eq!(fs::read(&archive)?, b"original");
    let temporary_files = fs::read_dir(&root)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().contains("zip.part-"))
        .count();
    assert_eq!(temporary_files, 0);
    fs::remove_dir_all(root)?;
    Ok(())
}
