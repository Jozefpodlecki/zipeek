CREATE TEMP TABLE lexical_graphic_stage AS
SELECT DISTINCT c AS unit_id
FROM (
    SELECT simplified AS written FROM lexical_entries
    UNION SELECT traditional FROM lexical_entries
    UNION SELECT simplified FROM lexical_forms
    UNION SELECT traditional FROM lexical_forms
) AS forms,
    UNNEST(STRING_SPLIT(written, '')) AS t(c)
WHERE REGEXP_FULL_MATCH(c, '[〇㐀-䶿一-鿿豈-﫿𠀀-𪛟𪜀-𫜿𫝀-𫠟𫠠-𬺯𬺰-𮯯𮯰-𮹟丽-𯨟𰀀-𱍏𱍐-𲎯𲎰-𳑿]');

INSERT INTO graphic_units (id) SELECT unit_id FROM lexical_graphic_stage WHERE true ON CONFLICT DO NOTHING;
INSERT INTO graphic_unit_representations (unit_id, ordinal, text, unicode_scalar)
SELECT unit_id, 1, unit_id, UNICODE(unit_id) FROM lexical_graphic_stage WHERE true ON CONFLICT DO NOTHING;
INSERT INTO lexical_graphic_units (unit_id) SELECT unit_id FROM lexical_graphic_stage;
DROP TABLE lexical_graphic_stage;

INSERT INTO word_characters (word_id, character_position, character)
SELECT
    id,
    i,
    SUBSTRING(simplified, i, 1)
FROM lexical_entries,
    UNNEST(RANGE(1, LENGTH(simplified) + 1)) AS t(i)
WHERE REGEXP_FULL_MATCH(SUBSTRING(simplified, i, 1), '[〇㐀-䶿一-鿿豈-﫿𠀀-𪛟𪜀-𫜿𫝀-𫠟𫠠-𬺯𬺰-𮯯𮯰-𮹟丽-𯨟𰀀-𱍏𱍐-𲎯𲎰-𳑿]');

INSERT INTO character_readings (character, traditional, pinyin_numeric, source_line)
SELECT
    simplified,
    MIN(traditional),
    pinyin_numeric,
    MIN(id)
FROM lexical_entries
WHERE hanzi_count = 1
    AND character_count = 1
GROUP BY simplified, pinyin_numeric;

INSERT INTO pinyin_syllable_candidates (pinyin_numeric, attested_character_count)
SELECT
    pinyin_numeric,
    COUNT(DISTINCT character)
FROM character_readings
GROUP BY pinyin_numeric;

INSERT INTO character_gloss_candidates (character, source_word_id, sense_order, gloss)
SELECT
    w.simplified,
    w.id,
    s.sense_order,
    COALESCE(
        NULLIF(STRING_AGG(g.gloss, CHR(59) || ' ' ORDER BY g.gloss_order), ''),
        s.definition,
        s.definition_zh
    )
FROM lexical_entries AS w
JOIN lexical_senses AS s ON s.entry_id = w.id
LEFT JOIN lexical_glosses AS g ON g.sense_id = s.id
WHERE w.hanzi_count = 1
    AND w.character_count = 1
GROUP BY w.simplified, w.id, s.sense_order, s.definition, s.definition_zh;

INSERT INTO data_sources (
    source_id,
    source_name,
    source_version,
    source_sha256,
    license_id,
    provenance_uri
)
SELECT
    'lexical:' || id::VARCHAR,
    attribution,
    filename,
    sha256,
    license,
    COALESCE(upstream_reference, filename)
FROM lexical_source_snapshots;
