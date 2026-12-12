use std::io::Error as IoError;
use std::str;
use thiserror::Error;
use zipeek_db::native::Error as NativeError;
use zipeek_db::native::StatementError;
use zipeek_db::native::{Connection, DatabaseSession, Parameters};

use crate::staged_csv::StagedCsv;
use zipeek_assets::inputs::VerifiedInputs;

#[derive(Debug, Error)]
pub enum GrammarImportError {
    #[error("required verified grammar source {0} is missing")]
    MissingSource(&'static str),
    #[error("invalid grammar CSV header for {0}")]
    InvalidHeader(&'static str),
    #[error("grammar CSV import failed: {0}")]
    Io(#[from] IoError),
    #[error("grammar database operation failed: {0}")]
    Database(#[from] NativeError),
    #[error("grammar SQL statement failed: {0}")]
    Statement(#[from] StatementError),
    #[error("grammar catalogue is incomplete or contains invalid relationships")]
    InvalidCatalogue,
}

struct GrammarSource {
    name: &'static str,
    table: &'static str,
    columns: &'static str,
    types: &'static str,
}

const SOURCES: [GrammarSource; 4] = [
    GrammarSource {
        name: "grammar-categories",
        table: "grammar_categories",
        columns: "id,name,description",
        types: "{'id':'INTEGER','name':'VARCHAR','description':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-patterns",
        table: "grammar_patterns",
        columns: "id,label,pinyin,explanation,provenance,short_label,pattern,function",
        types: "{'id':'INTEGER','label':'VARCHAR','pinyin':'VARCHAR','explanation':'VARCHAR','provenance':'VARCHAR','short_label':'VARCHAR','pattern':'VARCHAR','function':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-pattern-categories",
        table: "grammar_pattern_categories",
        columns: "pattern_id,category_id",
        types: "{'pattern_id':'INTEGER','category_id':'INTEGER'}",
    },
    GrammarSource {
        name: "grammar-relations",
        table: "grammar_pattern_relations",
        columns: "pattern_id,related_pattern_id,relation",
        types: "{'pattern_id':'INTEGER','related_pattern_id':'INTEGER','relation':'VARCHAR'}",
    },
];

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct GrammarImportSummary {
    pub patterns: i64,
    pub categories: i64,
    pub relations: i64,
}

pub(crate) fn import_grammar(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<GrammarImportSummary, GrammarImportError> {
    let files = SOURCES
        .iter()
        .map(|source| {
            inputs
                .source(source.name)
                .map(|verified| verified.file().bytes())
                .ok_or(GrammarImportError::MissingSource(source.name))
        })
        .collect::<Result<Vec<_>, _>>()?;
    import_files(connection, &files)
}

fn validate_header(source: &GrammarSource, bytes: &[u8]) -> Result<bool, GrammarImportError> {
    let text = str::from_utf8(bytes).map_err(|_| GrammarImportError::InvalidHeader(source.name))?;
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default();
    let quoted = source
        .columns
        .split(',')
        .map(|column| format!("\"{column}\""))
        .collect::<Vec<_>>()
        .join(",");
    if header != source.columns && header != quoted {
        return Err(GrammarImportError::InvalidHeader(source.name));
    }
    Ok(lines.any(|line| !line.trim().is_empty()))
}

pub(crate) fn count(connection: &Connection, query: &str) -> Result<i64, GrammarImportError> {
    let mut result = connection.query(query, Parameters::None)?;
    let chunk = result
        .next_chunk()?
        .ok_or(GrammarImportError::InvalidCatalogue)?;
    let reader = chunk.get_vector_at::<i64>(0)?.reader()?;
    let value = reader
        .iter()
        .next()
        .flatten()
        .copied()
        .ok_or(GrammarImportError::InvalidCatalogue)?;
    Ok(value)
}

fn import_files(
    connection: &Connection,
    files: &[&[u8]],
) -> Result<GrammarImportSummary, GrammarImportError> {
    if files.len() != SOURCES.len() {
        return Err(GrammarImportError::InvalidCatalogue);
    }
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    for (source, bytes) in SOURCES.iter().zip(files) {
        if !validate_header(source, bytes)? {
            if source.table == "grammar_pattern_relations" {
                continue;
            }
            return Err(GrammarImportError::InvalidCatalogue);
        }
        let staged = StagedCsv::new(bytes)?;
        let path = staged.escaped_path()?;
        let columns = source
            .columns
            .split(',')
            .map(|column| format!("\"{column}\""))
            .collect::<Vec<_>>()
            .join(",");
        let sql = format!(
            "INSERT INTO {table} ({columns}) SELECT {columns} FROM read_csv('{path}', header = false, skip = 1, auto_detect = false, delim = ',', quote = '\"', escape = '\"', strict_mode = true, null_padding = false, ignore_errors = false, columns = {types})",
            table = source.table,
            columns = columns,
            types = source.types,
        );
        transaction.execute(&sql)?;
    }
    let summary = GrammarImportSummary {
        patterns: count(connection, "SELECT count(*) FROM grammar_patterns")?,
        categories: count(connection, "SELECT count(*) FROM grammar_categories")?,
        relations: count(connection, "SELECT count(*) FROM grammar_pattern_relations")?,
    };
    if summary.patterns == 0
        || summary.categories == 0
        || count(
            connection,
            r#"
        SELECT count(*) FROM grammar_patterns p
        WHERE length(trim(p.label)) = 0 OR length(trim(p.explanation)) = 0 OR length(trim(p.provenance)) = 0
           OR (SELECT count(*) FROM grammar_pattern_categories m WHERE m.pattern_id = p.id) <> 1
        "#,
        )? != 0
        || count(
            connection,
            "SELECT count(*) FROM grammar_categories c WHERE length(trim(c.name)) = 0 OR length(trim(c.description)) = 0",
        )? != 0
    {
        return Err(GrammarImportError::InvalidCatalogue);
    }
    transaction.commit()?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use crate::artifact;
    use crate::schema;

    use crate::database::GeneratorDatabase;

    use super::*;
    use std::path::Path;

    #[test]
    fn imports_filesystem_curriculum() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/MANIFEST.toml");
        let files = SOURCES
            .iter()
            .map(|source| {
                zipeek_assets::inputs::verify_source_index(&manifest, source.name)
                    .unwrap()
                    .unwrap()
            })
            .collect::<Vec<_>>();
        let bytes = files.iter().map(|file| file.bytes()).collect::<Vec<_>>();
        let db = GeneratorDatabase::open().unwrap();
        schema::create_schema(db.connection()).unwrap();
        let summary = import_files(db.connection(), &bytes).unwrap();
        assert_eq!(
            summary,
            GrammarImportSummary {
                patterns: 543,
                categories: 100,
                relations: 0
            }
        );
        let snapshot = artifact::read_snapshot(db.connection()).unwrap();
        assert_eq!(snapshot.grammar_pattern_categories.len(), 543);
        assert_eq!(
            count(
                db.connection(),
                r#"SELECT count(*) FROM grammar_patterns WHERE "function" IS NOT NULL"#
            )
            .unwrap(),
            111
        );
        assert_eq!(count(db.connection(), r#"SELECT count(*) FROM grammar_patterns WHERE id = 26 AND short_label = '不 + Adj' AND "function" = 'negation'"#).unwrap(), 1);
        assert_eq!(count(db.connection(), r#"SELECT count(*) FROM grammar_patterns WHERE short_label IS NULL AND pattern IS NULL AND "function" IS NULL"#).unwrap(), 432);
    }

    #[test]
    fn rejects_incorrect_headers() {
        assert!(validate_header(&SOURCES[0], b"id,title,description\n1,x,y\n").is_err());
        assert_eq!(
            validate_header(&SOURCES[3], b"pattern_id,related_pattern_id,relation\n").unwrap(),
            false
        );
    }
}
