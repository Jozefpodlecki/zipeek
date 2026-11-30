pub(super) const INSERT_WORD: &str = r#"
    INSERT INTO words (
        id, simplified, traditional, pinyin, pinyin_numeric,
        english, part_of_speech, hsk2_level, hsk3_level, frequency
    )
"#;

pub(super) const INSERT_SENSE: &str = r#"
    INSERT INTO word_senses (
        word_id, sense_order, gloss, source, source_ref, source_gloss_order
    )
"#;

pub(super) const INSERT_DISPLAY: &str = r#"
    INSERT INTO sense_display (
        word_id, sense_order, definition, derivation, sense_kind
    )
"#;

pub(super) const INSERT_QUALIFIER: &str = r#"
    INSERT INTO sense_qualifiers (
        word_id, sense_order, qualifier_kind, qualifier_code,
        source_annotation, extraction_method
    )
"#;

pub(super) const INSERT_RELATION: &str = r#"
    INSERT INTO sense_relations (
        word_id, sense_order, relation_order, relation_type,
        target_simplified, target_traditional, target_pinyin,
        source_annotation, extraction_method
    )
"#;

pub(super) const INSERT_READING: &str = r#"
    INSERT INTO character_readings (
        character, traditional, pinyin_numeric, source_line
    )
"#;

pub(super) const POPULATE_MEMBERSHIPS: [&str; 3] = [
    r#"
    INSERT INTO word_hsk_membership (word_id, system, level)
    SELECT id, 'hsk2', hsk2_level
    FROM words
    WHERE hsk2_level IS NOT NULL
      AND id NOT IN (
          SELECT word_id FROM word_hsk_membership WHERE system = 'hsk2'
      )
    "#,
    r#"
    INSERT INTO word_hsk_membership (word_id, system, level)
    SELECT id, 'hsk3', hsk3_level
    FROM words
    WHERE hsk3_level IS NOT NULL
      AND id NOT IN (
          SELECT word_id FROM word_hsk_membership WHERE system = 'hsk3'
      )
    "#,
    r#"
    INSERT INTO word_pos_membership (word_id, pos)
    SELECT DISTINCT w.id, trim(p.pos)
    FROM words AS w
    CROSS JOIN UNNEST(string_split(w.part_of_speech, ',')) AS p(pos)
    WHERE w.part_of_speech IS NOT NULL
      AND trim(p.pos) <> ''
      AND NOT EXISTS (
          SELECT 1 FROM word_pos_membership AS existing
          WHERE existing.word_id = w.id AND existing.pos = trim(p.pos)
      )
    "#,
];
