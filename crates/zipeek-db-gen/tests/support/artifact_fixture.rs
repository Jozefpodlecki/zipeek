use std::{
    env::temp_dir,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::id,
    sync::atomic::{AtomicU64, Ordering},
};

use sha2::{Digest, Sha256};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

pub(super) struct Fixture(PathBuf);

impl Fixture {
    pub(super) fn new() -> Result<Self, Box<dyn Error>> {
        let path = temp_dir().join(format!(
            "zipeek-artifact-{}-{}",
            id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }

    pub(super) fn directory(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub(super) fn manifest(&self, empty: bool) -> Result<PathBuf, Box<dyn Error>> {
        let root = self.directory(if empty { "empty-inputs" } else { "fallback-inputs" });
        fs::create_dir_all(&root)?;
        let project = Path::new(env!("CARGO_MANIFEST_DIR"));
        let data = project.join("data");
        let fixture = project.join(if empty {
            "tests/fixtures/artifact-empty"
        } else {
            "tests/fixtures/fallback"
        });

        let mut manifest = String::from(concat!(
            "duckdb_engine = \"v2.0.0\"\n",
            "storage_compatibility_version = \"v2.0.0\"\n",
            "duckdb_wasm_package = \"@duckdb/duckdb-wasm@1.33.1-dev114.0\"\n",
            "reproducibility = \"logical-content-with-artifact-checksums\"\n",
        ));

        stage_file(&fixture.join("hsk.json"), &root.join("hsk.json"))?;
        add_input(&mut manifest, &root, "hsk-primary", "hsk.json", false, "NOTICE.txt")?;

        if empty {
            fs::write(root.join("cedict.u8"), b"# no dictionary entries\n")?;
        } else {
            stage_file(&fixture.join("cedict.u8"), &root.join("cedict.u8"))?;
        }
        add_input(&mut manifest, &root, "cc-cedict-fallback", "cedict.u8", false, "NOTICE.txt")?;

        for (name, path) in [
            ("unicode-cjk-radicals", "unicode/17.0.0/CJKRadicals.txt"),
            ("unicode-unihan-archive", "unicode/17.0.0/Unihan.zip"),
        ] {
            stage_file(&data.join(path), &root.join(path))?;
            add_input(&mut manifest, &root, name, path, false, "LICENSE.txt")?;
        }

        let original_index: serde_json::Value =
            serde_json::from_slice(&fs::read(data.join("hanzi-writer/source.json"))?)?;
        let revision = original_index["revision"].as_str().ok_or("missing Hanzi revision")?;
        let path = "hanzi-writer/data/女.json";
        stage_file(&data.join(path), &root.join(path))?;
        let strokes = fs::read(root.join(path))?;
        let license = fs::read(data.join("hanzi-writer/ARPHICPL.TXT"))?;
        let index = serde_json::json!({
            "repository": "https://github.com/chanind/hanzi-writer-data.git",
            "revision": revision,
            "files": [{
                "path": "data/女.json",
                "size_bytes": strokes.len(),
                "sha256": checksum(&strokes),
            }],
            "license": {
                "path": "ARPHICPL.TXT",
                "size_bytes": license.len(),
                "sha256": checksum(&license),
            },
        });
        fs::create_dir_all(root.join("hanzi-writer"))?;
        fs::write(root.join("hanzi-writer/source.json"), serde_json::to_vec(&index)?)?;
        add_input(
            &mut manifest,
            &root,
            "hanzi-writer",
            "hanzi-writer/source.json",
            true,
            "ARPHICPL.TXT",
        )?;

        let corpus = "好:a(女,子)\n林:ra(木)\n超:sbl(走,召)\n召:d(刀,口)\n".as_bytes();
        let license = b"Apache License Version 2.0 (synthetic fixture)";
        let readme = b"Gavin Grover Apache Licence (synthetic fixture)";
        let index = zipeek_db_gen::decompositions::DecompositionSourceIndex::new("a".repeat(40), corpus, license, readme)?;
        fs::create_dir_all(root.join("cjk-decomposition"))?;
        fs::write(root.join("cjk-decomposition/cjk-decomp.txt"), corpus)?;
        fs::write(root.join("cjk-decomposition/source.json"), serde_json::to_vec(&index)?)?;
        add_input(&mut manifest, &root, "cjk-decomposition", "cjk-decomposition/source.json", true, "cjk-decomposition/CJK-DECOMP-LICENSE.txt")?;
        for (name, bytes) in [("CJK-DECOMP-LICENSE.txt", license.as_slice()), ("CJK-DECOMP-README.md", readme.as_slice())] {
            let path = format!("cjk-decomposition/{name}");
            fs::write(root.join(&path), bytes)?;
            manifest.push_str(&format!("\n[[notices]]\npath = \"{path}\"\nsha256 = \"{}\"\n", checksum(bytes)));
        }

        fs::write(
            root.join("proverbs.csv"),
            concat!(
                "traditional_chinese,english_translation,source_title\n",
                "水有源頭,Rivers have sources.,",
                "\"A Collection of Chinese Proverbs (William Scarborough, 1875)\"\n",
            ),
        )?;
        add_input(
            &mut manifest,
            &root,
            "chinese-proverbs",
            "proverbs.csv",
            false,
            "NOTICE.txt",
        )?;

        for (source, name) in [
            (fixture.join("NOTICE.txt"), "NOTICE.txt"),
            (data.join("unicode/17.0.0/LICENSE.txt"), "LICENSE.txt"),
            (data.join("hanzi-writer/ARPHICPL.TXT"), "ARPHICPL.TXT"),
        ] {
            let target = root.join(name);
            stage_file(&source, &target)?;
            let digest = checksum(&fs::read(&target)?);
            manifest.push_str(&format!(
                "\n[[notices]]\npath = \"{name}\"\nsha256 = \"{digest}\"\n"
            ));
        }
        let manifest_path = root.join("MANIFEST.toml");
        fs::write(&manifest_path, manifest)?;
        Ok(manifest_path)
    }
}

fn checksum(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn stage_file(source: &Path, destination: &Path) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::hard_link(source, destination).is_err() {
        fs::copy(source, destination)?;
    }
    Ok(())
}

fn add_input(
    manifest: &mut String,
    root: &Path,
    name: &str,
    path: &str,
    indexed: bool,
    notice: &str,
) -> Result<(), Box<dyn Error>> {
    let bytes = fs::read(root.join(path))?;
    let size = bytes.len();
    let digest = checksum(&bytes);
    manifest.push_str(&format!(
        "\n[[inputs]]\nname = \"{name}\"\npath = \"{path}\"\nsize_bytes = {size}\nsha256 = \"{digest}\"\nnotices = [\"{notice}\"]\n"
    ));
    if indexed {
        manifest.push_str("file_index = true\n");
    }
    Ok(())
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("Could not remove test directory {}: {error}", self.0.display());
        }
    }
}

