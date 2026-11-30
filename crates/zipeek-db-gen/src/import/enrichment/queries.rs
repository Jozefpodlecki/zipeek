pub(super) const INSERT_CHARACTER: &str = r#"
    INSERT INTO characters (
        character,
        unicode_scalar
    )
"#;

pub(super) const INSERT_WORD_CHARACTER: &str = r#"
    INSERT INTO word_characters (
        word_id,
        character_position,
        character
    )
"#;

pub(super) const INSERT_VOCABULARY_IDENTITY: &str = r#"
    INSERT INTO vocabulary_identities (
        word_id,
        reading_key,
        candidate_key,
        identity_status
    )
"#;

pub(super) const INSERT_PINYIN_CANDIDATES: &str = r#"
    INSERT INTO pinyin_syllable_candidates (
        pinyin_numeric,
        attested_character_count
    )
    SELECT
        pinyin_numeric,
        COUNT(DISTINCT character)
    FROM character_readings
    WHERE trim(pinyin_numeric) <> ''
    GROUP BY pinyin_numeric
"#;

pub(super) const INSERT_CHARACTER_GLOSSES: &str = r#"
    INSERT INTO character_gloss_candidates (
        character,
        source_word_id,
        sense_order,
        gloss
    )
    SELECT
        word.simplified,
        word.id,
        sense.sense_order,
        sense.gloss
    FROM words AS word
    JOIN word_senses AS sense
        ON sense.word_id = word.id
    JOIN characters AS character
        ON character.character = word.simplified
    WHERE length(word.simplified) = 1
"#;

pub(super) const INSERT_DICTIONARY_VERSION: &str = r#"
    INSERT INTO dictionary_versions (
        snapshot_fingerprint,
        provenance,
        word_count,
        sense_count
    )
    VALUES (
        $1,
        'generated-verified-input-manifest',
        $2,
        $3
    )
"#;
