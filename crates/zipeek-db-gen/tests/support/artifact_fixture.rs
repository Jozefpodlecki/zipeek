use std::{
    env::temp_dir,
    error::Error,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio, id},
    sync::atomic::{AtomicU64, Ordering},
};
use zipeek_assets::decompositions::DecompositionSourceIndex;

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

    pub(super) fn dictionary(&self, empty: bool) -> Result<PathBuf, Box<dyn Error>> {
        let path = self.directory(if empty { "empty.pb" } else { "curated.pb" });
        let mut dictionary: zipeek_data_protocol::Dictionary = serde_json::from_str(include_str!(
            "../../../zipeek-data-compiler/data/metadata.json"
        ))?;
        if empty {
            dictionary.entry_id_high_water = 0;
            dictionary.sense_id_high_water = 0;
            dictionary.retired_entry_ids.clear();
            dictionary.retired_sense_ids.clear();
            dictionary.omissions.clear();
        } else {
            dictionary.entries = include_str!("../fixtures/canonical-regression.jsonl")
                .lines()
                .map(serde_json::from_str)
                .collect::<Result<_, _>>()?;
            dictionary.entry_id_high_water = 2854;
            dictionary.sense_id_high_water = 3808;
        }
        fs::write(&path, zipeek_data_protocol::encode_dictionary(dictionary)?)?;
        Ok(path)
    }

    pub(super) fn manifest(&self, empty: bool) -> Result<PathBuf, Box<dyn Error>> {
        let root = self.directory(if empty {
            "empty-inputs"
        } else {
            "fallback-inputs"
        });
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

        for (name, path) in [
            ("vocabulary-categories", "categories.csv"),
            ("grammar-categories", "grammar/categories.csv"),
            ("grammar-patterns", "grammar/patterns.csv"),
            (
                "grammar-pattern-categories",
                "grammar/pattern_categories.csv",
            ),
            ("grammar-relations", "grammar/relations.csv"),
            ("grammar-required-markers", "grammar/required_markers.csv"),
            ("grammar-example-realizations", "grammar/example_realizations.csv"),
            ("grammar-slot-order", "grammar/slot_order.csv"),
            ("grammar-guided-choices", "grammar/guided_choices.csv"),
            ("grammar-guided-questions", "grammar/guided_questions.csv"),
            ("grammar-pattern-notations", "grammar/pattern_notations.csv"),
            ("grammar-functions", "grammar/functions.csv"),
            ("grammar-pattern-functions", "grammar/pattern_functions.csv"),
            ("grammar-relation-types", "grammar/relation_types.csv"),
            ("grammar-realizations", "grammar/realizations.csv"),
            ("grammar-feature-roles", "grammar/feature_roles.csv"),
            ("grammar-features", "grammar/features.csv"),
            ("grammar-feature-values", "grammar/feature_values.csv"),
            ("grammar-slots", "grammar/slots.csv"),
            ("grammar-slot-features", "grammar/slot_features.csv"),
            ("grammar-slot-agreements", "grammar/slot_agreements.csv"),
            ("grammar-usage-constraints", "grammar/usage_constraints.csv"),
            ("grammar-localizations", "grammar/localizations.csv"),
            ("grammar-marker-rules", "grammar/marker_rules.csv"),
            ("grammar-example-transcriptions", "grammar/example_transcriptions.csv"),
            ("grammar-example-translations", "grammar/example_translations.csv"),

            ("world-feature-sets", "world/feature_sets.csv"),
            ("world-features", "world/features.csv"),
            ("world-regions", "world/regions.csv"),
            ("materials-characters", "materials/characters.csv"),
            ("materials-grammar", "materials/grammar.csv"),
            (
                "materials-grammar-teaching",
                "materials/grammar_teaching.csv",
            ),
            ("materials-pinyin", "materials/pinyin.csv"),
            ("materials-pinyin-examples", "materials/pinyin_examples.csv"),
            ("materials-pinyin-items", "materials/pinyin_items.csv"),
            ("materials-radicals", "materials/radicals.csv"),
            ("materials-sets", "materials/sets.csv"),
            ("materials-vocabulary", "materials/vocabulary.csv"),
        ] {
            stage_file(&data.join(path), &root.join(path))?;
            if path.starts_with("materials/") || name == "world-feature-sets" {
                let file = root.join(path);
                let text = fs::read_to_string(&file)?;
                let filtered = if matches!(
                    name,
                    "materials-vocabulary"
                        | "materials-characters"
                        | "materials-radicals"
                        | "world-feature-sets"
                ) {
                    format!("{}\n", text.lines().next().ok_or("Missing header")?)
                } else if name == "materials-sets" {
                    text.lines()
                        .filter(|line| {
                            !line.starts_with("vocabulary-")
                                && !line.starts_with("characters-")
                                && !line.starts_with("radicals-")
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                        + "\n"
                } else {
                    text
                };
                fs::write(file, filtered)?;
            }
            add_input(&mut manifest, &root, name, path, false, "NOTICE.txt")?;
        }

        for (name, path) in [
            ("unicode-cjk-radicals", "unicode/17.0.0/CJKRadicals.txt"),
            ("unicode-unihan-archive", "unicode/17.0.0/Unihan.zip"),
        ] {
            stage_file(&data.join(path), &root.join(path))?;
            add_input(&mut manifest, &root, name, path, false, "LICENSE.txt")?;
        }

        let stroke_root = root.join("hanzi-writer-source");
        fs::create_dir_all(&stroke_root)?;
        let strokes = br#"{"strokes":["M 0 0 L 1 1"],"medians":[[[0,0],[1,1]]]}"#;
        let license = fs::read(data.join("hanzi-writer-source/ARPHICPL.TXT"))?;
        fs::write(stroke_root.join("ARPHICPL.TXT"), &license)?;
        let revision = stroke_fixture_commit(&stroke_root, strokes, &license)?;
        let index = serde_json::json!({
            "repository": "https://github.com/chanind/hanzi-writer-data.git",
            "revision": revision,
            "files": [{
                "path": "data/女.json",
                "size_bytes": strokes.len(),
                "sha256": checksum(strokes),
            }],
            "license": {
                "path": "ARPHICPL.TXT",
                "size_bytes": license.len(),
                "sha256": checksum(&license),
            },
        });
        fs::write(stroke_root.join("source.json"), serde_json::to_vec(&index)?)?;
        add_input(
            &mut manifest,
            &root,
            "hanzi-writer",
            "hanzi-writer-source/source.json",
            false,
            "hanzi-writer-source/ARPHICPL.TXT",
        )?;
        manifest.push_str(&format!(
            "\n[[notices]]\npath = \"hanzi-writer-source/ARPHICPL.TXT\"\nsha256 = \"{}\"\n",
            checksum(&license)
        ));

        let corpus = "好:a(女,子)\n林:ra(木)\n超:sbl(走,召)\n召:d(刀,口)\n".as_bytes();
        let license = b"Apache License Version 2.0 (synthetic fixture)";
        let readme = b"Gavin Grover Apache Licence (synthetic fixture)";
        let index = DecompositionSourceIndex::new("a".repeat(40), corpus, license, readme)?;
        fs::create_dir_all(root.join("cjk-decomposition"))?;
        fs::write(root.join("cjk-decomposition/cjk-decomp.txt"), corpus)?;
        fs::write(
            root.join("cjk-decomposition/source.json"),
            serde_json::to_vec(&index)?,
        )?;
        add_input(
            &mut manifest,
            &root,
            "cjk-decomposition",
            "cjk-decomposition/source.json",
            true,
            "cjk-decomposition/CJK-DECOMP-LICENSE.txt",
        )?;
        for (name, bytes) in [
            ("CJK-DECOMP-LICENSE.txt", license.as_slice()),
            ("CJK-DECOMP-README.md", readme.as_slice()),
        ] {
            let path = format!("cjk-decomposition/{name}");
            fs::write(root.join(&path), bytes)?;
            manifest.push_str(&format!(
                "\n[[notices]]\npath = \"{path}\"\nsha256 = \"{}\"\n",
                checksum(bytes)
            ));
        }

        for (source, name) in [
            (fixture.join("NOTICE.txt"), "NOTICE.txt"),
            (data.join("unicode/17.0.0/LICENSE.txt"), "LICENSE.txt"),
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

fn stroke_fixture_commit(
    root: &Path,
    strokes: &[u8],
    license: &[u8],
) -> Result<String, Box<dyn Error>> {
    git(root, &["init", "--bare", "cache.git"], b"")?;
    let blob = git(
        root,
        &["--git-dir=cache.git", "hash-object", "-w", "--stdin"],
        strokes,
    )?;
    let notice = git(
        root,
        &["--git-dir=cache.git", "hash-object", "-w", "--stdin"],
        license,
    )?;
    let data_tree = git(
        root,
        &["--git-dir=cache.git", "mktree", "-z"],
        format!("100644 blob {blob}\t女.json\0").as_bytes(),
    )?;
    let tree = git(
        root,
        &["--git-dir=cache.git", "mktree", "-z"],
        format!(
            "100644 blob {notice}\tARPHICPL.TXT{}040000 tree {data_tree}\tdata\0",
            '\0'
        )
        .as_bytes(),
    )?;
    let revision = git(
        root,
        &["--git-dir=cache.git", "commit-tree", &tree],
        b"stroke fixture\n",
    )?;
    git(
        root,
        &[
            "--git-dir=cache.git",
            "update-ref",
            "refs/zipeek/pinned",
            &revision,
        ],
        b"",
    )?;
    Ok(revision)
}

fn git(root: &Path, args: &[&str], input: &[u8]) -> Result<String, Box<dyn Error>> {
    let mut child = Command::new("git")
        .current_dir(root)
        .args(args)
        .env("GIT_AUTHOR_NAME", "Zipeek Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "Zipeek Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("Missing fixture Git stdin")?
        .write_all(input)?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!(
            "Fixture Git failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn checksum(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn stage_file(source: &Path, destination: &Path) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, destination)?;
    Ok(())
}

#[test]
fn editing_staged_fixture_preserves_source_bytes() -> Result<(), Box<dyn Error>> {
    let fixture = Fixture::new()?;
    let source = fixture.directory("source.csv");
    let staged = fixture.directory("staged/source.csv");
    fs::write(&source, "authoritative source")?;
    stage_file(&source, &staged)?;
    fs::write(staged, "filtered fixture")?;
    assert_eq!(fs::read_to_string(source)?, "authoritative source");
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
            eprintln!(
                "Could not remove test directory {}: {error}",
                self.0.display()
            );
        }
    }
}
