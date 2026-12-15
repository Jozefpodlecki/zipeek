use crate::{
    grammar::{self, GrammarImportError},
    staged_csv::StagedCsv,
};
use std::str;
use std::{io::Error as IoError, time::Instant};
use thiserror::Error;
use zipeek_assets::inputs::VerifiedInputs;
use zipeek_db::{
    native::{Connection, DatabaseSession, Error as DatabaseError, StatementError},
    world,
};

#[derive(Debug, Error)]
pub enum WorldImportError {
    #[error("Required world source is missing: {0}")]
    MissingSource(&'static str),
    #[error("Invalid world CSV header: {0}")]
    Header(&'static str),
    #[error(transparent)]
    Io(#[from] IoError),
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error(transparent)]
    Validation(#[from] GrammarImportError),
    #[error("World material inventory contains empty sets")]
    InvalidInventory,
    #[error("Learning target registry has {0} unresolved canonical identities")]
    UnresolvedTargets(i64),
    #[error(
        "CC-CEDICT vocabulary assignments are incomplete, duplicated or invalid ({0} violations)"
    )]
    InvalidVocabularyAssignments(i64),
    #[error("Resolved CC-CEDICT vocabulary coverage is incomplete ({0} missing entries)")]
    IncompleteVocabularyCoverage(i64),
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
        insert: "INSERT INTO material_members (set_id,kind,position,target_type,item_id) SELECT set_id,'grammar',position,'grammar_construction',CAST(pattern_id AS VARCHAR) FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-characters",
        header: "set_id,position,character",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','character':'VARCHAR'}",
        insert: "INSERT INTO material_members (set_id,kind,position,target_type,item_id) SELECT set_id,'character',position,'graphic_unit',CAST(character AS VARCHAR) FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-radicals",
        header: "set_id,position,radical_number",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','radical_number':'INTEGER'}",
        insert: "INSERT INTO material_members (set_id,kind,position,target_type,item_id) SELECT set_id,'radical',position,'graphic_index_category',CAST(radical_number AS VARCHAR) FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-pinyin",
        header: "set_id,position,item_id",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','item_id':'VARCHAR'}",
        insert: "INSERT INTO material_members (set_id,kind,position,target_type,item_id) SELECT set_id,'pinyin',position,'pronunciation_lesson',CAST(item_id AS VARCHAR) FROM source ORDER BY ALL",
    },
    Source {
        name: "materials-vocabulary",
        header: "set_id,position,record_id",
        types: "{'set_id':'VARCHAR','position':'UINTEGER','record_id':'UINTEGER'}",
        insert: r#"
INSERT INTO material_members (set_id, kind, position, target_type, item_id)
WITH candidates AS (
    SELECT s.set_id, s.position, r.entry_id,
        row_number() OVER (
            PARTITION BY r.entry_id
            ORDER BY CASE WHEN r.status IN ('imported', 'merged') THEN 0 ELSE 1 END,
                s.set_id, s.position, s.record_id
        ) AS occurrence
    FROM source s
    JOIN lexical_source_resolutions r ON r.record_id = s.record_id
    JOIN lexical_source_snapshots snap ON snap.id = r.snapshot_id AND snap.kind = 'cc_cedict'
    WHERE r.entry_id IS NOT NULL
)
SELECT set_id, 'vocabulary', position, 'lexical_entry', CAST(entry_id AS VARCHAR) FROM candidates WHERE occurrence = 1
ORDER BY set_id, position
"#,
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

fn validate_vocabulary_assignments(
    connection: &Connection,
    reader: &str,
) -> Result<(), WorldImportError> {
    let query = format!(
        r#"
WITH assignments AS (SELECT * FROM {reader}), records AS (
    SELECT r.record_id FROM lexical_source_resolutions r
    JOIN lexical_source_snapshots snap ON snap.id = r.snapshot_id
    WHERE snap.kind = 'cc_cedict'
), violations AS (
    SELECT 1 FROM assignments a
    LEFT JOIN material_sets m ON m.id = a.set_id AND m.kind = 'vocabulary'
    LEFT JOIN records r ON r.record_id = a.record_id
    WHERE m.id IS NULL OR r.record_id IS NULL OR a.position IS NULL OR a.position = 0
    UNION ALL
    SELECT 1 FROM assignments GROUP BY record_id HAVING count(*) > 1
    UNION ALL
    SELECT 1 FROM assignments GROUP BY set_id, position HAVING count(*) > 1
    UNION ALL
    SELECT 1 FROM records r
    WHERE NOT EXISTS (SELECT 1 FROM assignments a WHERE a.record_id = r.record_id)
)
SELECT count(*) FROM violations
"#
    );
    let violations = grammar::count(connection, &query)?;
    if violations != 0 {
        return Err(WorldImportError::InvalidVocabularyAssignments(violations));
    }
    Ok(())
}

fn validate_vocabulary_coverage(connection: &Connection) -> Result<(), WorldImportError> {
    let missing = grammar::count(
        connection,
        r#"
SELECT count(DISTINCT r.entry_id)
FROM lexical_source_resolutions r
JOIN lexical_source_snapshots snap ON snap.id = r.snapshot_id
WHERE snap.kind = 'cc_cedict' AND r.entry_id IS NOT NULL
    AND NOT EXISTS (SELECT 1 FROM material_members m WHERE m.target_type = 'lexical_entry' AND m.item_id = CAST(r.entry_id AS VARCHAR))
"#,
    )?;
    if missing != 0 {
        return Err(WorldImportError::IncompleteVocabularyCoverage(missing));
    }
    Ok(())
}

fn import_files(connection: &Connection, files: &[&[u8]]) -> Result<(), WorldImportError> {
    if files.len() != SOURCES.len() {
        return Err(WorldImportError::InvalidInventory);
    }
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    for (source, bytes) in SOURCES.iter().zip(files) {
        let text = str::from_utf8(bytes).map_err(|_| WorldImportError::Header(source.name))?;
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
        if source.name == "materials-grammar" {
            DatabaseSession::new(connection).execute_batch(
                "learning_targets.sql",
                include_str!("learning_targets.sql"),
            )?;
            let unresolved = grammar::count(connection, "SELECT count(*) FROM unresolved_learning_targets")?;
            if unresolved != 0 {
                return Err(WorldImportError::UnresolvedTargets(unresolved));
            }
        }
        if !text.lines().skip(1).any(|line| !line.trim().is_empty()) {
            continue;
        }
        let started = Instant::now();
        tracing::info!(
            source = source.name,
            bytes = bytes.len(),
            "World source import started"
        );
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
        if source.name == "materials-vocabulary" {
            validate_vocabulary_assignments(connection, &reader)?;
        }
        transaction.execute(
            &source
                .insert
                .replace("FROM source", &format!("FROM {reader}")),
        )?;
        if source.name == "materials-vocabulary" {
            validate_vocabulary_coverage(connection)?;
        }
        tracing::info!(
            source = source.name,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "World source import completed"
        );
    }
    if grammar::count(connection, world::EMPTY_SETS)? != 0 {
        return Err(WorldImportError::InvalidInventory);
    }
    let started = Instant::now();
    tracing::info!("Building material progress manifest");
    transaction.execute(
        r#"
INSERT INTO material_progress_manifest (set_id, total_items, membership_fingerprint)
SELECT set_id, count(*)::UINTEGER,
    sha256(string_agg(sha256(domain || ':' || material_id), '' ORDER BY domain, material_id))
FROM material_membership
GROUP BY set_id
"#,
    )?;
    tracing::info!(
        elapsed_ms = started.elapsed().as_millis() as u64,
        "Material progress manifest completed"
    );
    tracing::info!("Committing world inventory transaction");
    let started = Instant::now();
    transaction.commit()?;
    tracing::info!(
        elapsed_ms = started.elapsed().as_millis() as u64,
        "World inventory transaction committed"
    );
    Ok(())
}

#[cfg(test)]
mod tests;
