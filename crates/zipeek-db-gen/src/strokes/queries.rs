pub const INSERT_SOURCE: &str = r#"
    INSERT INTO data_sources (
        source_id,
        source_name,
        source_version,
        source_sha256,
        license_id,
        provenance_uri
    ) VALUES ($1, 'Hanzi Writer Data', $2, $3, 'Arphic Public License', $4)
"#;

pub const INSERT_GLYPHS: &str = r#"
    INSERT INTO graphic_glyphs (id, unit_id, source_id, source_key, stroke_count)
"#;

pub const INSERT_STROKES: &str = r#"
    INSERT INTO graphic_strokes (glyph_id, ordinal, path_json, median_json)
"#;

pub const INSERT_SELECTIONS: &str = r#"
    INSERT INTO graphic_handwriting_selections (unit_id, glyph_id)
"#;
