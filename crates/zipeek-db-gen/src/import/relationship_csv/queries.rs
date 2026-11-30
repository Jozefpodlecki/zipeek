pub(super) const INSERT_RELATIONSHIPS: &str = r#"
    INSERT INTO word_relations (
        relation_id,
        source_spelling,
        relation_type,
        target_spelling,
        source_word_id,
        target_word_id,
        source_resolution,
        target_resolution
    )
    WITH source_entries AS (
        SELECT
            trim("word") AS source_spelling,
            trim("relation") AS relation_type,
            trim("related_word") AS target_spelling
        FROM read_csv(
            '{path}',
            header = false,
            skip = 1,
            auto_detect = false,
            delim = ',',
            quote = '"',
            escape = '"',
            columns = {'word': 'VARCHAR', 'relation': 'VARCHAR', 'related_word': 'VARCHAR'}
        )
    ),
    spellings AS (
        SELECT
            simplified AS spelling,
            MIN(id) AS unique_id,
            COUNT(*) AS matches
        FROM words
        GROUP BY simplified
    ),
    resolved AS (
        SELECT
            entries.source_spelling,
            entries.relation_type,
            entries.target_spelling,
            CASE WHEN source.matches = 1 THEN source.unique_id ELSE NULL END AS source_word_id,
            CASE WHEN target.matches = 1 THEN target.unique_id ELSE NULL END AS target_word_id,
            CASE
                WHEN source.matches IS NULL THEN 'missing'
                WHEN source.matches = 1 THEN 'resolved'
                ELSE 'ambiguous'
            END AS source_resolution,
            CASE
                WHEN target.matches IS NULL THEN 'missing'
                WHEN target.matches = 1 THEN 'resolved'
                ELSE 'ambiguous'
            END AS target_resolution
        FROM source_entries AS entries
        LEFT JOIN spellings AS source ON source.spelling = entries.source_spelling
        LEFT JOIN spellings AS target ON target.spelling = entries.target_spelling
    )
    SELECT
        row_number() OVER (ORDER BY source_spelling, relation_type, target_spelling),
        source_spelling,
        relation_type,
        target_spelling,
        source_word_id,
        target_word_id,
        source_resolution,
        target_resolution
    FROM resolved
    ORDER BY source_spelling, relation_type, target_spelling
"#;

pub(super) const RELATIONSHIP_COUNTS: &str = r#"
    SELECT
        COUNT(*)::VARCHAR,
        COUNT(*) FILTER (
            WHERE source_resolution = 'resolved' AND target_resolution = 'resolved'
        )::VARCHAR,
        COUNT(*) FILTER (
            WHERE (source_resolution = 'ambiguous' OR target_resolution = 'ambiguous')
                AND source_resolution <> 'missing'
                AND target_resolution <> 'missing'
        )::VARCHAR,
        COUNT(*) FILTER (
            WHERE (source_resolution = 'missing' OR target_resolution = 'missing')
                AND source_resolution <> 'ambiguous'
                AND target_resolution <> 'ambiguous'
        )::VARCHAR,
        COUNT(*) FILTER (
            WHERE (source_resolution = 'missing' AND target_resolution = 'ambiguous')
                OR (source_resolution = 'ambiguous' AND target_resolution = 'missing')
        )::VARCHAR
    FROM word_relations
"#;
