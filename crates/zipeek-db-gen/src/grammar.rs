use std::io::Error as IoError;
use std::str;
use thiserror::Error;
use zipeek_db::native::Error as NativeError;
use zipeek_db::native::StatementError;
use zipeek_db::native::*;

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

const SOURCES: &[GrammarSource] = &[
    GrammarSource {
        name: "grammar-categories",
        table: "grammar_categories",
        columns: "id,name,description",
        types: "{'id':'INTEGER','name':'VARCHAR','description':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-patterns",
        table: "grammar_patterns",
        columns: "id,label,explanation,provenance,short_label",
        types: "{'id':'INTEGER','label':'VARCHAR','explanation':'VARCHAR','provenance':'VARCHAR','short_label':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-pattern-categories",
        table: "grammar_pattern_categories",
        columns: "pattern_id,category_id",
        types: "{'pattern_id':'INTEGER','category_id':'INTEGER'}",
    },
    GrammarSource {
        name: "grammar-pattern-notations",
        table: "grammar_pattern_notations",
        columns: "pattern_id,system_code,ordinal,text",
        types: "{'pattern_id':'INTEGER','system_code':'VARCHAR','ordinal':'UINTEGER','text':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-functions",
        table: "grammar_functions",
        columns: "code,label,icon_key",
        types: "{'code':'VARCHAR','label':'VARCHAR','icon_key':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-pattern-functions",
        table: "grammar_pattern_functions",
        columns: "pattern_id,function_code,ordinal",
        types: "{'pattern_id':'INTEGER','function_code':'VARCHAR','ordinal':'UINTEGER'}",
    },
    GrammarSource {
        name: "grammar-relation-types",
        table: "grammar_relation_types",
        columns: "code,label",
        types: "{'code':'VARCHAR','label':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-relations",
        table: "grammar_pattern_relations",
        columns: "pattern_id,related_pattern_id,relation",
        types: "{'pattern_id':'INTEGER','related_pattern_id':'INTEGER','relation':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-realizations",
        table: "grammar_realizations",
        columns: "pattern_id,realization_id,template,description",
        types: "{'pattern_id':'INTEGER','realization_id':'UINTEGER','template':'VARCHAR','description':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-feature-roles",
        table: "grammatical_feature_roles",
        columns: "code",
        types: "{'code':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-features",
        table: "grammatical_features",
        columns: "code,label",
        types: "{'code':'VARCHAR','label':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-feature-values",
        table: "grammatical_feature_values",
        columns: "feature_code,value_code,label",
        types: "{'feature_code':'VARCHAR','value_code':'VARCHAR','label':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-slots",
        table: "grammar_realization_slots",
        columns: "pattern_id,realization_id,slot_id,role_code,label,min_occurrences,max_occurrences",
        types: "{'pattern_id':'INTEGER','realization_id':'UINTEGER','slot_id':'UINTEGER','role_code':'VARCHAR','label':'VARCHAR','min_occurrences':'UINTEGER','max_occurrences':'UINTEGER'}",
    },
    GrammarSource {
        name: "grammar-slot-features",
        table: "grammar_slot_feature_constraints",
        columns: "pattern_id,realization_id,slot_id,feature_code,value_code",
        types: "{'pattern_id':'INTEGER','realization_id':'UINTEGER','slot_id':'UINTEGER','feature_code':'VARCHAR','value_code':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-slot-agreements",
        table: "grammar_slot_agreements",
        columns: "pattern_id,realization_id,left_slot_id,right_slot_id,feature_code",
        types: "{'pattern_id':'INTEGER','realization_id':'UINTEGER','left_slot_id':'UINTEGER','right_slot_id':'UINTEGER','feature_code':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-usage-constraints",
        table: "grammar_usage_constraints",
        columns: "pattern_id,ordinal,language_code,description",
        types: "{'pattern_id':'INTEGER','ordinal':'UINTEGER','language_code':'VARCHAR','description':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-localizations",
        table: "grammar_pattern_localizations",
        columns: "pattern_id,language_code,label,explanation",
        types: "{'pattern_id':'INTEGER','language_code':'VARCHAR','label':'VARCHAR','explanation':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-required-markers",
        table: "grammar_required_markers",
        columns: "pattern_id,marker",
        types: "{'pattern_id':'INTEGER','marker':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-marker-rules",
        table: "grammar_marker_rules",
        columns: "pattern_id,first_marker,second_marker",
        types: "{'pattern_id':'INTEGER','first_marker':'VARCHAR','second_marker':'VARCHAR'}",
    },
    GrammarSource {
        name: "materials-grammar-teaching",
        table: "grammar_teaching",
        columns: "id,category_id,pattern_id,label,explanation,orthography_code,example_text",
        types: "{'id':'UINTEGER','category_id':'INTEGER','pattern_id':'INTEGER','label':'VARCHAR','explanation':'VARCHAR','orthography_code':'VARCHAR','example_text':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-example-transcriptions",
        table: "grammar_example_transcriptions",
        columns: "example_id,system_code,ordinal,text",
        types: "{'example_id':'UINTEGER','system_code':'VARCHAR','ordinal':'UINTEGER','text':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-example-translations",
        table: "grammar_example_translations",
        columns: "example_id,language_code,ordinal,text",
        types: "{'example_id':'UINTEGER','language_code':'VARCHAR','ordinal':'UINTEGER','text':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-guided-questions",
        table: "grammar_guided_questions",
        columns: "category_id,question_id,prompt,rationale,language_code",
        types: "{'category_id':'INTEGER','question_id':'UINTEGER','prompt':'VARCHAR','rationale':'VARCHAR','language_code':'VARCHAR'}",
    },
    GrammarSource {
        name: "grammar-guided-choices",
        table: "grammar_guided_choices",
        columns: "category_id,question_id,ordinal,text,is_correct",
        types: "{'category_id':'INTEGER','question_id':'UINTEGER','ordinal':'UINTEGER','text':'VARCHAR','is_correct':'BOOLEAN'}",
    },
    GrammarSource {
        name: "grammar-slot-order",
        table: "grammar_slot_order_constraints",
        columns: "pattern_id,realization_id,before_slot_id,after_slot_id",
        types: "{'pattern_id':'INTEGER','realization_id':'UINTEGER','before_slot_id':'UINTEGER','after_slot_id':'UINTEGER'}",
    },
    GrammarSource {
        name: "grammar-example-realizations",
        table: "grammar_example_realizations",
        columns: "example_id,pattern_id,realization_id",
        types: "{'example_id':'UINTEGER','pattern_id':'INTEGER','realization_id':'UINTEGER'}",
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
            continue;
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
    if count(
            connection,
            r#"
        SELECT count(*) FROM grammar_patterns p
        WHERE length(trim(p.label)) = 0 OR length(trim(p.explanation)) = 0 OR length(trim(p.provenance)) = 0
        "#,
        )? != 0
        || count(
            connection,
            "SELECT count(*) FROM grammar_categories c WHERE length(trim(c.name)) = 0 OR length(trim(c.description)) = 0",
        )? != 0
    {
        return Err(GrammarImportError::InvalidCatalogue);
    }
    if count(connection, r#"
        SELECT count(*) FROM grammar_guided_questions q
        WHERE (SELECT count(*) FROM grammar_guided_choices c
               WHERE c.category_id = q.category_id AND c.question_id = q.question_id) < 2
           OR (SELECT count(*) FROM grammar_guided_choices c
               WHERE c.category_id = q.category_id AND c.question_id = q.question_id AND c.is_correct) <> 1
    "#)? != 0 || count(connection, r#"
        WITH RECURSIVE paths(pattern_id, realization_id, first_slot, last_slot) AS (
            SELECT pattern_id, realization_id, before_slot_id, after_slot_id
            FROM grammar_slot_order_constraints
            UNION
            SELECT p.pattern_id, p.realization_id, p.first_slot, c.after_slot_id
            FROM paths p JOIN grammar_slot_order_constraints c
                ON c.pattern_id = p.pattern_id AND c.realization_id = p.realization_id
                AND c.before_slot_id = p.last_slot
        )
        SELECT count(*) FROM paths WHERE first_slot = last_slot
    "#)? != 0 {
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
        crate::reference_data::import_catalogue(
            db.connection(),
            &crate::reference_data::read_category_fixture().unwrap(),
        )
        .unwrap();
        let summary = import_files(db.connection(), &bytes).unwrap();
        assert_eq!(
            summary,
            GrammarImportSummary {
                patterns: 543,
                categories: 100,
                relations: 0
            }
        );
        let catalogue_query = format!("SELECT count(*) FROM ({})", zipeek_db::dictionary::grammar_sql::CATALOGUE);
        assert_eq!(count(db.connection(), &catalogue_query).unwrap(), summary.patterns);
        assert_eq!(count(db.connection(), "SELECT count(*) FROM grammar_teaching").unwrap(), 550);
        assert_eq!(count(db.connection(), "SELECT count(*) FROM grammar_guided_questions").unwrap(), 24);
        let snapshot = artifact::read_snapshot(db.connection()).unwrap();
        assert_eq!(snapshot.grammar["grammar_pattern_categories"].len(), 543);
        assert_eq!(
            count(
                db.connection(),
                r#"SELECT count(*) FROM grammar_pattern_functions"#
            )
            .unwrap(),
            111
        );
        assert_eq!(count(db.connection(), r#"SELECT count(*) FROM grammar_patterns p JOIN grammar_pattern_functions f ON f.pattern_id = p.id WHERE p.id = 26 AND p.short_label = '不 + Adj' AND f.function_code = 'negation'"#).unwrap(), 1);
        assert_eq!(count(db.connection(), r#"SELECT count(*) FROM grammar_patterns p WHERE p.short_label IS NULL AND NOT EXISTS (SELECT 1 FROM grammar_realizations r WHERE r.pattern_id = p.id) AND NOT EXISTS (SELECT 1 FROM grammar_pattern_functions f WHERE f.pattern_id = p.id)"#).unwrap(), 432);
    }

    #[test]
    fn construction_schema_supports_sparse_ids_and_checked_agreement() {
        let db = GeneratorDatabase::open().unwrap();
        schema::create_schema(db.connection()).unwrap();
        let session = DatabaseSession::new(db.connection());
        session.execute_batch("multilingual grammar fixture", r#"
            INSERT INTO grammar_patterns (
                id,
                label,
                explanation,
                provenance
            ) VALUES
                (100000, 'German accusative agreement', 'The determiner agrees with its noun.', 'fixture'),
                (100001, 'Japanese polite request', 'Use the te-form and kudasai.', 'fixture'),
                (100002, 'Arabic root and pattern', 'Consonants in a root and vowel pattern.', 'fixture'),
                (100003, 'Turkish suffix sequence', 'Attach number, possessive and case suffixes.', 'fixture');
            INSERT INTO grammar_realizations VALUES
                (100000,1,'DET N',NULL),
                (100001,1,'V-て + ください',NULL),
                (100002,1,'C1aC2aC3a',NULL),
                (100003,1,'root + number + possessive + case',NULL);
            INSERT INTO grammatical_features VALUES ('case','Case'), ('gender','Gender');
            INSERT INTO grammatical_feature_values VALUES ('case','accusative','Accusative'), ('gender','masculine','Masculine');
            INSERT INTO grammatical_feature_roles VALUES ('determiner'), ('noun');
            INSERT INTO grammar_realization_slots VALUES
                (100000,1,1,'determiner','Determiner',1,1),
                (100000,1,2,'noun','Noun',1,1);
            INSERT INTO grammar_slot_feature_constraints VALUES (100000,1,1,'case','accusative');
            INSERT INTO grammar_slot_agreements VALUES (100000,1,1,2,'gender');
            INSERT INTO grammar_slot_order_constraints VALUES (100000,1,1,2);
        "#).unwrap();
        assert!(session.execute("INSERT INTO grammar_slot_feature_constraints VALUES (100000,1,1,'case','masculine')").is_err());
        assert!(session.execute("INSERT INTO grammar_slot_agreements VALUES (100000,1,1,1,'gender')").is_err());
        assert!(session.execute("INSERT INTO grammar_slot_order_constraints VALUES (100000,1,1,99)").is_err());
        let query = format!("SELECT count(*) FROM ({})", zipeek_db::dictionary::grammar_sql::CATALOGUE);
        assert_eq!(count(db.connection(), &query).unwrap(), 4);
    }

    #[test]
    fn rejects_incorrect_headers() {
        assert!(validate_header(&SOURCES[0], b"id,title,description\n1,x,y\n").is_err());
        assert_eq!(
            validate_header(SOURCES.iter().find(|source| source.table == "grammar_pattern_relations").unwrap(), b"pattern_id,related_pattern_id,relation\n").unwrap(),
            false
        );
    }
}
