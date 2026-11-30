pub(super) const INSERT_SOURCE: &str = r#"
    INSERT INTO data_sources (
        source_id,
        source_name,
        source_version,
        source_sha256,
        license_id,
        provenance_uri
    ) VALUES ($1, 'Hanzi Writer Data', $2, $3, 'Arphic Public License', $4)
"#;

pub(super) const INSERT_REFERENCES: &str = r#"
    INSERT INTO character_stroke_references (
        character,
        stroke_count,
        strokes_json,
        medians_json,
        source_id
    )
"#;
