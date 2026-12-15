pub const INSERT_SOURCE: &str = r#"
    INSERT INTO data_sources (
        source_id,
        source_name,
        source_version,
        source_sha256,
        license_id,
        provenance_uri
    ) VALUES ($1, $2, $3, $4, $5, $6)
"#;

pub const INSERT_INDEX_SCHEME: &str = "INSERT INTO graphic_indexing_schemes (code, label, source_id) VALUES ('kangxi', 'Kangxi radicals', $1)";

pub const INSERT_RADICAL: &str = r#"
    INSERT INTO graphic_index_categories (id, scheme_code, category_key, label, source_id)
"#;

pub const INSERT_RADICAL_FORM: &str = r#"
    INSERT INTO graphic_index_category_forms (
        category_id,
        source_form_key,
        symbol_unit_id,
        representation_unit_id,
        role_code,
        source_id
    )
"#;

pub const CREATE_RADICAL_STAGE: &str = r#"
    CREATE TEMP TABLE unicode_radical_stage (
        character VARCHAR,
        radical_number INTEGER,
        source_radical_key VARCHAR,
        residual_strokes INTEGER,
        relation_kind VARCHAR
    )
"#;

pub const INSERT_RADICAL_STAGE: &str = r#"
    INSERT INTO unicode_radical_stage (
        character,
        radical_number,
        source_radical_key,
        residual_strokes,
        relation_kind
    )
"#;

pub const INSERT_CHARACTER_RADICALS: &str = r#"
    INSERT INTO graphic_index_assignments (
        unit_id,
        category_id,
        source_form_key,
        form_source_id,
        residual_strokes,
        relation_code,
        source_id
    )
    SELECT
        stage.character,
        stage.radical_number,
        stage.source_radical_key,
        $2,
        stage.residual_strokes,
        stage.relation_kind,
        $1
    FROM unicode_radical_stage AS stage
    JOIN lexical_graphic_units AS dictionary
        ON dictionary.unit_id = stage.character
"#;

pub const DROP_RADICAL_STAGE: &str = "DROP TABLE unicode_radical_stage";

pub const CREATE_STROKE_STAGE: &str = r#"
    CREATE TEMP TABLE unicode_strokes_stage (
        character VARCHAR,
        stroke_count INTEGER
    )
"#;

pub const INSERT_STROKE_STAGE: &str = r#"
    INSERT INTO unicode_strokes_stage (character, stroke_count)
"#;

pub const INSERT_CHARACTER_STROKES: &str = r#"
    INSERT INTO graphic_stroke_counts (unit_id, stroke_count, source_id)
    SELECT stage.character, stage.stroke_count, $1
    FROM unicode_strokes_stage AS stage
    JOIN lexical_graphic_units AS dictionary
        ON dictionary.unit_id = stage.character
"#;

pub const DROP_STROKE_STAGE: &str = "DROP TABLE unicode_strokes_stage";
