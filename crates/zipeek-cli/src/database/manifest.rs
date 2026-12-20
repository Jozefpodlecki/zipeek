use crate::cli;
use crate::{error::Result, integrity::hash_file};
use serde_json::Value;
use std::{
    collections::HashSet,
    fs,
    path::{Component, Path, PathBuf},
};

pub struct ValidatedBundle {
    pub report: Value,
    pub database: String,
    pub compressed: Option<String>,
    pub files: Vec<String>,
}

pub const MANIFEST: &str = "hanzi.manifest.json";
pub const REQUIRED: &[&str] = &[
    "hanzi.diagnostics.json",
    "INPUTS.toml",
    "ATTRIBUTION.md",
    "notices/HSK-LICENSE.txt",
    "notices/HSK-SOURCE-README.txt",
    "notices/CC-BY-SA-4.0.txt",
    "notices/PROVERBS-NOTICE.md",
    "notices/ARPHICPL.TXT",
    "notices/CJK-DECOMP-LICENSE.txt",
    "notices/CJK-DECOMP-README.md",
    "notices/LICENSE.txt",
];
const BROWSE: &[&str] = &[
    "lexical_entries",
    "character_readings",
    "graphic_units",
    "graphic_unit_representations",
    "lexical_graphic_units",
    "graphic_decompositions",
    "graphic_decomposition_members",
    "graphic_glyphs",
    "graphic_strokes",
    "graphic_handwriting_selections",
    "graphic_indexing_schemes",
    "graphic_index_categories",
    "graphic_index_category_forms",
    "graphic_index_assignments",
    "hanzi_build_layouts",
    "grammar_categories",
    "grammar_patterns",
    "grammar_pattern_categories",
    "grammar_pattern_relations",
    "grammar_teaching",
    "grammar_required_markers",
    "grammar_example_realizations",
    "grammar_slot_order_constraints",
    "grammar_guided_choices",
    "grammar_guided_questions",
    "grammar_pattern_notations",
    "grammar_functions",
    "grammar_pattern_functions",
    "grammar_relation_types",
    "grammar_realizations",
    "grammatical_feature_roles",
    "grammatical_features",
    "grammatical_feature_values",
    "grammar_realization_slots",
    "grammar_slot_feature_constraints",
    "grammar_slot_agreements",
    "grammar_usage_constraints",
    "grammar_pattern_localizations",
    "grammar_marker_rules",
    "grammar_example_transcriptions",
    "grammar_example_translations",
    "lexical_metadata",
    "lexical_senses",
    "lexical_glosses",
    "lexical_sense_pos",
    "lexical_sense_categories",
    "lexical_forms",
    "lexical_classifiers",
    "lexical_grammar_links",
];
const ENRICHMENT: &[&str] = &[
    "lexical_senses",
    "lexical_glosses",
    "lexical_sense_categories",
    "lexical_sense_qualifiers",
    "parts_of_speech",
    "categories",
];

pub fn checked_file(root: &Path, name: &str) -> Result<PathBuf> {
    if name.is_empty()
        || name.contains('\\')
        || name.contains(':')
        || name
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(format!("Invalid database artifact path: {name}").into());
    }
    let relative = Path::new(name);
    if relative
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(format!("Unsafe database artifact path: {name}").into());
    }
    let mut cursor = root.to_path_buf();
    for part in relative.components() {
        cursor.push(part.as_os_str());
        if fs::symlink_metadata(&cursor)?.file_type().is_symlink() {
            return Err(format!("Artifact symlink refused: {}", cursor.display()).into());
        }
    }
    if !cursor.is_file() {
        return Err(format!("Artifact is not a file: {}", cursor.display()).into());
    }
    Ok(cursor)
}

pub fn dictionary_name(path: &str) -> bool {
    if path == "hanzi.duckdb" {
        return true;
    }
    let Some(stamp) = path
        .strip_prefix("hanzi-")
        .and_then(|name| name.strip_suffix(".duckdb"))
    else {
        return false;
    };
    stamp.len() == 15
        && stamp.as_bytes()[8] == b'-'
        && stamp
            .bytes()
            .enumerate()
            .all(|(i, byte)| i == 8 || byte.is_ascii_digit())
}

pub struct NativeDictionaryArtifact {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub sha256: String,
}

pub fn installed_native_dictionary(root: &Path) -> Result<NativeDictionaryArtifact> {
    let bundle = root.join(cli::STATIC_ROOT);
    if fs::symlink_metadata(&bundle)?.file_type().is_symlink() || !bundle.is_dir() {
        return Err("Invalid installed dictionary directory".into());
    }
    let report: Value = serde_json::from_reader(fs::File::open(checked_file(&bundle, MANIFEST)?)?)?;
    if report["engine"] != "v2.0.0" || report["storage_compatibility"] != "v2.0.0" {
        return Err("Native dictionary engine/storage compatibility mismatch".into());
    }
    let files = report["files"]
        .as_array()
        .ok_or("Missing dictionary files")?;
    let databases: Vec<_> = files
        .iter()
        .filter(|entry| {
            entry["path"]
                .as_str()
                .is_some_and(|name| name.ends_with(".duckdb"))
        })
        .collect();
    if databases.len() != 1 {
        return Err("Dictionary manifest must include exactly one native database".into());
    }
    let entry = databases[0];
    let name = entry["path"]
        .as_str()
        .ok_or("Missing native dictionary path")?;
    if !dictionary_name(name) {
        return Err("Invalid native dictionary filename".into());
    }
    let path = checked_file(&bundle, name)?;
    let (size, digest) = hash_file(&path)?;
    if size == 0
        || entry["size_bytes"].as_u64() != Some(size)
        || entry["sha256"].as_str() != Some(&digest)
    {
        return Err("Native dictionary size/checksum mismatch".into());
    }
    Ok(NativeDictionaryArtifact {
        path,
        size_bytes: size,
        sha256: digest,
    })
}

pub fn validate(root: &Path, bundle: &Path, enriched: bool) -> Result<ValidatedBundle> {
    if fs::symlink_metadata(bundle)?.file_type().is_symlink() || !bundle.is_dir() {
        return Err("Invalid dictionary bundle directory".into());
    }
    let report: Value = serde_json::from_reader(fs::File::open(checked_file(bundle, MANIFEST)?)?)?;
    if report["engine"] != "v2.0.0"
        || report["storage_compatibility"] != "v2.0.0"
        || report["wasm_package"] != "@duckdb/duckdb-wasm@1.33.1-dev114.0"
    {
        return Err("Dictionary engine/storage/WASM compatibility mismatch".into());
    }
    if report["rows"].as_u64().is_none() {
        return Err("Invalid dictionary row count".into());
    }
    let files = report["files"]
        .as_array()
        .ok_or("Missing dictionary files")?;
    let mut seen = HashSet::new();
    let mut databases = Vec::new();
    let mut compressed = None;
    for entry in files {
        let name = entry["path"].as_str().ok_or("Missing artifact path")?;
        if name == MANIFEST || !seen.insert(name.to_owned()) {
            return Err(format!("Duplicate dictionary artifact: {name}").into());
        }
        let path = checked_file(bundle, name)?;
        let (size, digest) = hash_file(&path)?;
        if entry["size_bytes"].as_u64() != Some(size) || entry["sha256"].as_str() != Some(&digest) {
            return Err(format!("Dictionary checksum mismatch: {name}").into());
        }
        if dictionary_name(name) {
            databases.push(name.to_owned());
        }
    }
    if databases.len() != 1 {
        return Err("Dictionary manifest must include exactly one database".into());
    }
    for required in REQUIRED {
        if !seen.contains(*required) {
            return Err(format!("Missing required artifact: {required}").into());
        }
    }
    let (_, inputs_digest) = hash_file(&checked_file(
        root,
        "crates/zipeek-db-gen/data/MANIFEST.toml",
    )?)?;
    if files
        .iter()
        .find(|file| file["path"] == "INPUTS.toml")
        .and_then(|file| file["sha256"].as_str())
        != Some(inputs_digest.as_str())
    {
        return Err("Bundle does not match pinned generator inputs".into());
    }
    let table_names = report["tables"]
        .as_array()
        .ok_or("Missing schema table list")?;
    for table in BROWSE.iter().chain(if enriched {
        ENRICHMENT.iter()
    } else {
        [].iter()
    }) {
        if !table_names.iter().any(|name| name.as_str() == Some(*table)) {
            return Err(format!("Dictionary is missing table {table}").into());
        }
    }
    let database = databases.remove(0);
    if seen.contains(&format!("{database}.gz")) {
        compressed = Some(format!("{database}.gz"));
    }
    Ok(ValidatedBundle {
        report,
        database,
        compressed,
        files: seen.into_iter().collect(),
    })
}

pub fn installed_database_name(name: &str) -> bool {
    dictionary_name(name) || name.strip_suffix(".gz").is_some_and(dictionary_name)
}

pub fn dictionary_bundle_name(name: &str) -> bool {
    name == MANIFEST || REQUIRED.contains(&name) || installed_database_name(name)
}

pub fn is_dictionary_bundle_path(relative: &Path) -> bool {
    relative
        .to_str()
        .is_some_and(|name| dictionary_bundle_name(&name.replace('\\', "/")))
}
