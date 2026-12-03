pub(super) const INSERT_SOURCE: &str = r#"
    INSERT INTO data_sources (
        source_id,
        source_name,
        source_version,
        source_sha256,
        license_id,
        provenance_uri
    ) VALUES ($1, $2, $3, $4, $5, $6)
"#;

pub(super) const INSERT_RADICAL: &str = r#"
    INSERT INTO radicals (radical_number, radical_glyph, source_id)
"#;

pub(super) const INSERT_RADICAL_FORM: &str = r#"
    INSERT INTO radical_forms (
        radical_number,
        source_radical_key,
        radical_symbol,
        unified_ideograph,
        form_kind,
        source_id
    )
"#;

pub(super) const CREATE_RADICAL_STAGE: &str = r#"
    CREATE TEMP TABLE unicode_radical_stage (
        character VARCHAR,
        radical_number INTEGER,
        source_radical_key VARCHAR,
        residual_strokes INTEGER,
        relation_kind VARCHAR
    )
"#;

pub(super) const INSERT_RADICAL_STAGE: &str = r#"
    INSERT INTO unicode_radical_stage (
        character,
        radical_number,
        source_radical_key,
        residual_strokes,
        relation_kind
    )
"#;

pub(super) const INSERT_CHARACTER_RADICALS: &str = r#"
    INSERT INTO character_radicals (
        character,
        radical_number,
        source_radical_key,
        residual_strokes,
        relation_kind,
        source_id
    )
    SELECT
        stage.character,
        stage.radical_number,
        stage.source_radical_key,
        stage.residual_strokes,
        stage.relation_kind,
        $1
    FROM unicode_radical_stage AS stage
    JOIN characters AS dictionary
        ON dictionary.character = stage.character
"#;

pub(super) const DROP_RADICAL_STAGE: &str = "DROP TABLE unicode_radical_stage";

pub(super) const CREATE_STROKE_STAGE: &str = r#"
    CREATE TEMP TABLE unicode_strokes_stage (
        character VARCHAR,
        stroke_count INTEGER
    )
"#;

pub(super) const INSERT_STROKE_STAGE: &str = r#"
    INSERT INTO unicode_strokes_stage (character, stroke_count)
"#;

pub(super) const INSERT_CHARACTER_STROKES: &str = r#"
    INSERT INTO character_stroke_counts (character, stroke_count, source_id)
    SELECT stage.character, stage.stroke_count, $1
    FROM unicode_strokes_stage AS stage
    JOIN characters AS dictionary
        ON dictionary.character = stage.character
"#;

pub(super) const DROP_STROKE_STAGE: &str = "DROP TABLE unicode_strokes_stage";
