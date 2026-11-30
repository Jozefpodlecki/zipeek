pub(super) const READ_CSV: &str = r#"
SELECT
    to_json(
        struct_pack(
            traditional := traditional_chinese,
            english_translation := english_translation,
            source_title := source_title
        )
    )::VARCHAR
FROM read_csv(
    '{path}',
    header = true,
    all_varchar = true,
    delim = ',',
    quote = '"',
    escape = '"',
    strict_mode = true,
    null_padding = false,
    ignore_errors = false,
    parallel = false
)
"#;

pub(super) const INSERT_SOURCE: &str = r#"
INSERT INTO data_sources (
    source_id,
    source_name,
    source_version,
    source_sha256,
    license_id,
    provenance_uri
)
VALUES ($1, $2, $3, $4, $5, $6)
"#;

pub(super) const INSERT_PROVERBS: &str = r#"
INSERT INTO proverbs (
    proverb_id,
    traditional,
    english_translation,
    source_id
)
"#;
