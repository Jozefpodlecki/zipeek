use zipeek_db::dictionary::{word_english_gloss_rows, word_summary_rows};
use zipeek_db::native::{Connection, Parameters};

use crate::artifact::ArtifactError;

const POPULATE_DOCUMENTS: &str = r#"
INSERT INTO word_search_documents (word_id, english_text)
WITH sense_text AS (
    SELECT s.entry_id, s.sense_order,
           concat_ws(' ', string_agg(g.gloss, ' ' ORDER BY g.gloss_order), s.definition) AS text
    FROM lexical_senses s LEFT JOIN lexical_glosses g ON g.sense_id = s.id
    GROUP BY s.entry_id, s.sense_order, s.definition
), documents AS (
    SELECT entry_id, string_agg(text, ' ' ORDER BY sense_order) AS text
    FROM sense_text GROUP BY entry_id
)
SELECT w.id, coalesce(d.text, '')
FROM lexical_entries w LEFT JOIN documents d ON d.entry_id = w.id
ORDER BY w.id
"#;

const KEY_ROWS: &str = r#"
WITH forms AS (
    SELECT id AS word_id, 0 AS form_order, simplified, traditional, pinyin_numeric FROM lexical_entries
    UNION ALL
    SELECT entry_id, form_order, simplified, traditional, pinyin FROM lexical_forms
), normalized AS (
    SELECT word_id, form_order, simplified, traditional,
           trim(regexp_replace(replace(replace(lower(pinyin_numeric), 'u:', 'v'), 'ü', 'v'), '[[:space:]]+', ' ', 'g')) AS pinyin_sequence
    FROM forms
)
SELECT word_id, form_order, simplified, traditional,
       regexp_replace(pinyin_sequence, '[^a-z]', '', 'g') AS pinyin_plain,
       regexp_replace(pinyin_sequence, '[^a-z0-9]', '', 'g') AS pinyin_numeric,
       pinyin_sequence
FROM normalized
"#;

const POPULATE_AMBIENT: &str = r#"
INSERT INTO ambient_characters (position, character)
WITH ranked AS (
    SELECT wc.character,
           row_number() OVER (ORDER BY MIN(e.hsk3_level) NULLS LAST,
               MIN(e.frequency_rank) NULLS LAST,
               COUNT(DISTINCT e.id) DESC, wc.character) AS position
    FROM word_characters wc
    JOIN lexical_entry_proficiency_projection e ON e.id = wc.word_id
    GROUP BY wc.character
)
SELECT CAST(position AS UINTEGER), character
FROM ranked WHERE position <= 256
"#;

fn execute(connection: &Connection, statement: &str) -> Result<(), ArtifactError> {
    connection
        .execute(statement, Parameters::None)
        .map_err(|source| ArtifactError::Query {
            query: statement.to_owned(),
            source,
        })?;
    Ok(())
}

pub(crate) fn populate(connection: &Connection) -> Result<(), ArtifactError> {
    tracing::info!("Building materialised word summaries");
    execute(
        connection,
        &format!("INSERT INTO word_summaries {}", word_summary_rows("SELECT id FROM lexical_entries")),
    )?;
    execute(
        connection,
        &format!("INSERT INTO word_english_glosses {}", word_english_gloss_rows("SELECT id FROM lexical_entries")),
    )?;
    execute(connection, POPULATE_DOCUMENTS)?;
    execute(
        connection,
        &format!("INSERT INTO word_search_keys (word_id, form_order, simplified, traditional, pinyin_plain, pinyin_numeric, pinyin_sequence) {KEY_ROWS} ORDER BY word_id, form_order"),
    )?;
    tracing::info!("Building ambient Hanzi projection");
    execute(connection, POPULATE_AMBIENT)?;
    verify(connection)
}

pub(crate) fn count(connection: &Connection, query: &str) -> Result<i64, ArtifactError> {
    let failure = |source| ArtifactError::Query {
        query: query.to_owned(),
        source,
    };
    let mut result = connection.query(query, Parameters::None).map_err(failure)?;
    let chunk = result
        .next_chunk()
        .map_err(failure)?
        .ok_or(ArtifactError::LogicalMismatch {
            stage: "dictionary search count",
        })?;
    let vector = chunk.get_vector_at::<i64>(0).map_err(failure)?;
    let reader = vector.reader().map_err(failure)?;
    reader
        .iter()
        .next()
        .flatten()
        .copied()
        .ok_or(ArtifactError::LogicalMismatch {
            stage: "dictionary search count",
        })
}

pub(crate) fn verify(connection: &Connection) -> Result<(), ArtifactError> {
    let expected_glosses = word_english_gloss_rows("SELECT id FROM lexical_entries");
    let expected_summaries = word_summary_rows("SELECT id FROM lexical_entries");
    for (table, expected) in [
        ("word_summaries", expected_summaries),
        ("word_english_glosses", expected_glosses),
        ("word_search_keys", KEY_ROWS.to_owned()),
    ] {
        let query = format!(
            "WITH expected AS MATERIALIZED ({expected}) SELECT (SELECT count(*) FROM (SELECT * FROM expected EXCEPT SELECT * FROM {table})) + (SELECT count(*) FROM (SELECT * FROM {table} EXCEPT SELECT * FROM expected))"
        );
        if count(connection, &query)? != 0 {
            return Err(ArtifactError::LogicalMismatch {
                stage: "materialised dictionary retrieval projections",
            });
        }
    }
    for query in [
        "SELECT count(*) FROM lexical_entries AS w LEFT JOIN word_summaries AS s ON s.word_id = w.id WHERE s.word_id IS NULL",
        "SELECT count(*) FROM word_summaries AS s LEFT JOIN lexical_entries AS w ON w.id = s.word_id WHERE w.id IS NULL",
        "SELECT (SELECT count(*) FROM ambient_characters) - (SELECT least(count(DISTINCT character), 256) FROM word_characters)",
        "SELECT (SELECT count(*) FROM lexical_entries) - (SELECT count(*) FROM word_search_documents)",
        "SELECT (SELECT count(*) FROM lexical_entries) + (SELECT count(*) FROM lexical_forms) - (SELECT count(*) FROM word_search_keys)",
        "SELECT count(*) FROM word_search_keys WHERE length(simplified) = 0",
        "SELECT count(*) FROM word_search_documents AS d LEFT JOIN lexical_entries AS w ON w.id = d.word_id WHERE w.id IS NULL",
        "SELECT count(*) FROM word_search_keys AS k LEFT JOIN lexical_entries AS w ON w.id = k.word_id WHERE w.id IS NULL",
    ] {
        if count(connection, query)? != 0 {
            return Err(ArtifactError::LogicalMismatch {
                stage: "dictionary search index coverage",
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{database::GeneratorDatabase, schema::create_schema};
    use std::error::Error as StdError;

    #[test]
    fn populated_keys_normalize_pinyin_and_keep_original_word_ids() -> Result<(), Box<dyn StdError>>
    {
        let database = GeneratorDatabase::open()?;
        let connection = database.connection();
        create_schema(connection)?;
        connection.execute(
            "INSERT INTO lexical_entries (id, simplified, traditional, pinyin, pinyin_numeric, kind, review_status, hanzi_count, character_count) VALUES (5, '商店', '商店', 'shāng diàn', 'shang1 dian4', 'word', 'reviewed', 2, 2)",
            Parameters::None,
        )?;
        connection.execute("INSERT INTO lexical_entries (id, simplified, traditional, pinyin, pinyin_numeric, kind, review_status, hanzi_count, character_count) VALUES (6, '女', '女', 'nǚ', 'nü3', 'word', 'reviewed', 1, 1)", Parameters::None)?;
        connection.execute(
            "INSERT INTO lexical_senses (id,entry_id,sense_order,definition) VALUES (1,5,1,'shop')",
            Parameters::None,
        )?;
        connection.execute(
            "INSERT INTO lexical_glosses VALUES (1,1,'Store'), (1,2,'store'), (1,3,'shop')",
            Parameters::None,
        )?;
        populate(connection)?;
        assert_eq!(count(connection, "SELECT count(*) FROM word_summaries WHERE word_id = 5 AND english = 'Store; store; shop' AND first_english = english")?, 1);
        assert_eq!(count(connection, "SELECT count(*) FROM word_summaries WHERE word_id = 6 AND english IS NULL AND first_english IS NULL AND part_of_speech IS NULL")?, 1);
        assert_eq!(count(connection, "SELECT count(*) FROM word_english_glosses WHERE word_id = 5")?, 2);
        assert_eq!(
            count(
                connection,
                "SELECT count(*) FROM word_search_keys WHERE word_id = 6 AND pinyin_plain = 'nv' AND pinyin_numeric = 'nv3' AND pinyin_sequence = 'nv3'"
            )?,
            1
        );
        assert_eq!(
            count(
                connection,
                "SELECT count(*) FROM word_search_keys WHERE word_id = 5 AND pinyin_plain = 'shangdian' AND pinyin_numeric = 'shang1dian4' AND pinyin_sequence = 'shang1 dian4'"
            )?,
            1
        );
        assert_eq!(
            count(
                connection,
                "SELECT count(*) FROM word_search_documents WHERE word_id = 5 AND english_text = 'Store store shop shop'"
            )?,
            1
        );
        Ok(())
    }

    #[test]
    fn search_documents_include_real_senses() -> Result<(), Box<dyn StdError>> {
        let database = GeneratorDatabase::open()?;
        let connection = database.connection();
        create_schema(connection)?;
        connection.execute(
            "INSERT INTO lexical_entries (id, simplified, traditional, pinyin, pinyin_numeric, kind, review_status, hanzi_count, character_count) VALUES (7, '商店', '商店', 'shāngdiàn', 'shang1 dian4', 'word', 'reviewed', 2, 2)",
            Parameters::None,
        )?;
        connection.execute("INSERT INTO lexical_senses (id,entry_id,sense_order,definition) VALUES (1,7,1,'retail store')", Parameters::None)?;
        populate(connection)?;
        assert_eq!(
            count(
                connection,
                "SELECT count(*) FROM word_search_documents WHERE word_id = 7 AND english_text = 'retail store'"
            )?,
            1
        );
        Ok(())
    }
}
