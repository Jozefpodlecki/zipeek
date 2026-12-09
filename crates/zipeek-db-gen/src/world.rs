use crate::staged_csv::StagedCsv;
use thiserror::Error;
use zipeek_assets::inputs::VerifiedInputs;
use zipeek_db::native::{Connection, DatabaseSession};

#[derive(Debug, Error)]
pub enum WorldImportError {
    #[error("Required world source is missing: {0}")]
    MissingSource(&'static str),
    #[error("Invalid world CSV header: {0}")]
    Header(&'static str),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Statement(#[from] zipeek_db::native::StatementError),
    #[error(transparent)]
    Database(#[from] zipeek_db::native::Error),
    #[error(transparent)]
    Validation(#[from] crate::grammar::GrammarImportError),
    #[error("World material inventory has empty sets or unresolved vocabulary references")]
    InvalidInventory,
    #[error("Unresolved authored vocabulary readings: {0:?}")]
    UnresolvedVocabulary(Vec<String>),
    #[error("Duplicate canonical vocabulary memberships at set:position: {0:?}")]
    DuplicateVocabulary(Vec<String>),
}

struct Source {
    name: &'static str,
    header: &'static str,
    types: &'static str,
    insert: &'static str,
}

const SOURCES: &[Source] = &[
    Source {
        name: "world-regions",
        header: "id,title,display_order",
        types: "{'id':'VARCHAR','title':'VARCHAR','display_order':'UINTEGER'}",
        insert: "INSERT INTO world_regions (id,title,display_order) SELECT id,title,display_order FROM source ORDER BY ALL",
    },
    Source {
        name: "world-features",
        header: "id,region_id,title,display_order",
        types: "{'id':'VARCHAR','region_id':'VARCHAR','title':'VARCHAR','display_order':'UINTEGER'}",
        insert: "INSERT INTO world_features (id,region_id,title,display_order) SELECT id,region_id,title,display_order FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-sets",
        header: "id,kind,title,description,display_order",
        types: "{'id':'VARCHAR','kind':'VARCHAR','title':'VARCHAR','description':'VARCHAR','display_order':'UINTEGER'}",
        insert: "INSERT INTO material_sets (id,kind,title,description,display_order) SELECT id,kind,title,description,display_order FROM source ORDER BY ALL",
    },
    Source {
        name: "world-feature-sets",
        header: "feature_id,set_id,display_order",
        types: "{'feature_id':'VARCHAR','set_id':'VARCHAR','display_order':'UINTEGER'}",
        insert: "INSERT INTO world_feature_sets (feature_id,set_id,display_order) SELECT feature_id,set_id,display_order FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-pinyin-items",
        header: "id,module_id,display_order,title,summary,explanation",
        types: "{'id':'VARCHAR','module_id':'INTEGER','display_order':'INTEGER','title':'VARCHAR','summary':'VARCHAR','explanation':'VARCHAR'}",
        insert: "INSERT INTO pinyin_items (id,title,summary,explanation) SELECT id,title,summary,explanation FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-pinyin-examples",
        header: "lesson_id,example_order,example_text,explanation",
        types: "{'lesson_id':'VARCHAR','example_order':'UINTEGER','example_text':'VARCHAR','explanation':'VARCHAR'}",
        insert: "INSERT INTO pinyin_examples (item_id,position,example_text,explanation) SELECT lesson_id,example_order,example_text,explanation FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-grammar-teaching",
        header: "id,category_id,pattern_id,label,explanation,hanzi,pinyin,translation",
        types: "{'id':'INTEGER','category_id':'INTEGER','pattern_id':'INTEGER','label':'VARCHAR','explanation':'VARCHAR','hanzi':'VARCHAR','pinyin':'VARCHAR','translation':'VARCHAR'}",
        insert: "INSERT INTO grammar_teaching (id,pattern_id,explanation,hanzi,pinyin,translation) SELECT id,pattern_id,explanation,hanzi,pinyin,translation FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-grammar",
        header: "set_id,position,pattern_id",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','pattern_id':'INTEGER'}",
        insert: "INSERT INTO material_grammar_members (set_id,position,pattern_id) SELECT set_id,position,pattern_id FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-characters",
        header: "set_id,position,character",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','character':'VARCHAR'}",
        insert: "INSERT INTO material_character_members (set_id,position,character) SELECT set_id,position,character FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-radicals",
        header: "set_id,position,radical_number",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','radical_number':'INTEGER'}",
        insert: "INSERT INTO material_radical_members (set_id,position,radical_number) SELECT set_id,position,radical_number FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-pinyin",
        header: "set_id,position,item_id",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','item_id':'VARCHAR'}",
        insert: "INSERT INTO material_pinyin_members (set_id,position,item_id) SELECT set_id,position,item_id FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-vocabulary",
        header: "set_id,position,simplified,pinyin_numeric",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','simplified':'VARCHAR','pinyin_numeric':'VARCHAR'}",
        insert: "INSERT INTO material_vocabulary_members (set_id, position, entry_id) SELECT s.set_id, s.position, (SELECT min(e.entry_id) FROM (SELECT id AS entry_id, simplified, pinyin_numeric FROM lexical_entries UNION ALL SELECT entry_id, simplified, pinyin AS pinyin_numeric FROM lexical_forms) e WHERE e.simplified = s.simplified AND e.pinyin_numeric = s.pinyin_numeric) FROM source s ORDER BY s.set_id, s.position",
    },
];

pub fn import_world(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<(), WorldImportError> {
    let files = SOURCES
        .iter()
        .map(|source| {
            inputs
                .source(source.name)
                .map(|file| file.file().bytes())
                .ok_or(WorldImportError::MissingSource(source.name))
        })
        .collect::<Result<Vec<_>, _>>()?;
    import_files(connection, &files)
}

pub fn validate_vocabulary(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<(), WorldImportError> {
    let source = inputs
        .source("materials-vocabulary")
        .ok_or(WorldImportError::MissingSource("materials-vocabulary"))?;
    let staged = StagedCsv::new(source.file().bytes())?;
    let path = staged.escaped_path()?;
    let query = format!(
        r#"
SELECT s.set_id || ':' || s.simplified || ':' || s.pinyin_numeric
FROM read_csv('{path}', header = true, all_varchar = true) s
WHERE NOT EXISTS (
    SELECT 1 FROM (SELECT simplified, pinyin_numeric FROM lexical_entries UNION ALL SELECT simplified, pinyin AS pinyin_numeric FROM lexical_forms) e
    WHERE e.simplified = s.simplified AND e.pinyin_numeric = s.pinyin_numeric
)
ORDER BY s.set_id, CAST(s.position AS UINTEGER)
"#
    );
    let mut result = connection.query(&query, zipeek_db::native::Parameters::None)?;
    let mut missing = Vec::new();
    while let Some(chunk) = result.next_chunk()? {
        let vector = chunk.get_vector_at::<String>(0)?;
        missing.extend(vector.reader()?.iter().flatten().map(str::to_owned));
    }
    if !missing.is_empty() {
        return Err(WorldImportError::UnresolvedVocabulary(missing));
    }
    drop(result);
    let query = format!(r#"
WITH targets AS (
    SELECT id AS entry_id, simplified, pinyin_numeric FROM lexical_entries
    UNION ALL
    SELECT entry_id, simplified, pinyin AS pinyin_numeric FROM lexical_forms
), resolved AS (
    SELECT s.set_id, CAST(s.position AS UINTEGER) AS position,
        (SELECT min(e.entry_id) FROM targets e
         WHERE e.simplified = s.simplified AND e.pinyin_numeric = s.pinyin_numeric) AS entry_id
    FROM read_csv('{path}', header = true, all_varchar = true) s
), ranked AS (
    SELECT set_id, position, row_number() OVER (PARTITION BY set_id, entry_id ORDER BY position) AS occurrence
    FROM resolved
)
SELECT set_id || ':' || position
FROM ranked
WHERE occurrence > 1
ORDER BY set_id, position
"#);
    let mut result = connection.query(&query, zipeek_db::native::Parameters::None)?;
    let mut duplicates = Vec::new();
    while let Some(chunk) = result.next_chunk()? {
        let vector = chunk.get_vector_at::<String>(0)?;
        duplicates.extend(vector.reader()?.iter().flatten().map(str::to_owned));
    }
    if !duplicates.is_empty() { return Err(WorldImportError::DuplicateVocabulary(duplicates)); }
    Ok(())
}

fn import_files(connection: &Connection, files: &[&[u8]]) -> Result<(), WorldImportError> {
    if files.len() != SOURCES.len() {
        return Err(WorldImportError::InvalidInventory);
    }
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    for (source, bytes) in SOURCES.iter().zip(files) {
        let text = std::str::from_utf8(bytes).map_err(|_| WorldImportError::Header(source.name))?;
        let header = text.lines().next().unwrap_or_default();
        let quoted = source
            .header
            .split(',')
            .map(|name| format!("\"{name}\""))
            .collect::<Vec<_>>()
            .join(",");
        if header != source.header && header != quoted {
            return Err(WorldImportError::Header(source.name));
        }
        if !text.lines().skip(1).any(|line| !line.trim().is_empty()) {
            continue;
        }
        let staged = StagedCsv::new(bytes)?;
        let path = staged.escaped_path()?;
        let reader = format!(
            "read_csv('{path}', header = false, skip = 1, auto_detect = false, delim = ',', quote = '\"', escape = '\"', strict_mode = true, null_padding = false, ignore_errors = false, nullstr = '', force_not_null = ['description'], columns = {})",
            source.types
        );
        let reader = if source.name == "materials-sets" {
            reader
        } else {
            reader.replace(", force_not_null = ['description']", "")
        };
        transaction.execute(
            &source
                .insert
                .replace("FROM source", &format!("FROM {reader}")),
        )?;
    }
    if crate::grammar::count(connection, zipeek_db::world::EMPTY_SETS)? != 0 {
        return Err(WorldImportError::InvalidInventory);
    }
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests;
