use std::error::Error;
use zipeek_db::{dictionary::SCHEMA_SQL, native::{Connection, GeneratorDatabase, Parameters}};

const REGISTRY_TABLES: &[&str] = &[
    "dictionary_language",
    "language_varieties",
    "language_variety_parents",
    "scripts",
    "writing_system_types",
    "writing_systems",
    "writing_system_type_assignments",
    "writing_system_scripts",
    "orthographies",
    "orthography_scripts",
    "transcription_systems",
    "transcription_system_scripts",
    "definition_languages",
    "data_sources",
];

const DOMAINS: &str = include_str!("fixtures/linguistic-blueprint/domains.sql");
const COMMON: &str = include_str!("fixtures/linguistic-blueprint/common.sql");

fn execute_sql(connection: &Connection, sql: &str) -> Result<(), Box<dyn Error>> {
    for statement in sql.split(';').map(str::trim).filter(|statement| !statement.is_empty()) {
        connection.execute(statement, Parameters::None)?;
    }
    Ok(())
}

fn scalar(connection: &Connection, query: &str) -> Result<String, Box<dyn Error>> {
    let mut result = connection.query(query, Parameters::None)?;
    let chunk = result.next_chunk()?.ok_or("Missing scalar result")?;
    let vector = chunk.get_vector_at::<String>(0)?;
    let reader = vector.reader()?;
    Ok(reader.iter().next().flatten().ok_or("Missing scalar value")?.to_owned())
}

fn count(connection: &Connection, relation: &str) -> Result<u64, Box<dyn Error>> {
    Ok(scalar(connection, &format!("SELECT CAST(count(*) AS VARCHAR) FROM {relation}"))?.parse()?)
}

fn reject(connection: &Connection, statement: &str) {
    assert!(connection.execute(statement, Parameters::None).is_err(), "Accepted {statement}");
}

fn fixture(source: &str, language: &str) -> Result<GeneratorDatabase, Box<dyn Error>> {
    let database = GeneratorDatabase::open()?;
    let connection = database.connection();
    let mut registered = 0;
    for statement in SCHEMA_SQL.split(';').map(str::trim) {
        let name = statement.strip_prefix("CREATE TABLE ")
            .and_then(|definition| definition.split_once('('))
            .map(|(name, _)| name.trim());
        if name.is_some_and(|name| REGISTRY_TABLES.contains(&name)) {
            connection.execute(statement, Parameters::None)?;
            registered += 1;
        }
    }
    assert_eq!(registered, REGISTRY_TABLES.len());
    execute_sql(connection, DOMAINS)?;
    execute_sql(connection, COMMON)?;
    execute_sql(connection, source)?;
    assert_eq!(count(connection, "dictionary_language")?, 1);
    assert_eq!(scalar(connection, "SELECT language_code FROM dictionary_language")?, language);
    assert_eq!(count(connection, "unresolved_learning_targets")?, 0);
    assert_eq!(count(connection, "unresolved_lexical_classifications")?, 0);
    assert_eq!(count(connection, "incomplete_lexical_slot_overrides")?, 0);
    assert_eq!(count(connection, "incomplete_morphological_rules")?, 0);
    reject(connection, "INSERT INTO dictionary_language VALUES (2, 'eng', 'en', 'English', 'English')");
    Ok(database)
}

#[test]
fn mandarin_distinguishes_index_categories_components_and_lexemes() -> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/mandarin.sql"), "cmn")?;
    let connection = database.connection();
    assert_eq!(count(connection, "graphic_index_category_units WHERE category_id = 1")?, 2);
    assert_eq!(count(connection, "graphic_decomposition_nodes WHERE role_code = 'semantic' AND unit_id = 2")?, 1);
    assert_eq!(count(connection, "graphic_decomposition_edges WHERE decomposition_id = 1")?, 2);
    assert_eq!(count(connection, "lexical_form_representations WHERE entry_id = 3 AND form_id = 1")?, 2);
    assert_eq!(count(connection, "material_members WHERE target_type = 'graphic_index_category' AND item_id = '85'")?, 2);
    assert_eq!(count(connection, "morphological_paradigms")?, 0);
    assert_eq!(count(connection, "pronunciation_lesson_units WHERE lesson_id = 'tone-lesson'")?, 2);
    reject(connection, "INSERT INTO graphic_index_category_targets VALUES ('graphic_unit','水',1)");
    reject(connection, "INSERT INTO lexical_sense_form_restrictions VALUES (1,2,1)");
    reject(connection, "INSERT INTO material_members VALUES ('radical-fixture','radicals',2,'graphic_unit','水')");
    connection.execute("INSERT INTO learning_targets VALUES ('graphic_index_category','unresolved')", Parameters::None)?;
    assert_eq!(count(connection, "unresolved_learning_targets WHERE item_id = 'unresolved'")?, 1);
    reject(connection, "INSERT INTO graphic_index_category_targets VALUES ('graphic_index_category','unresolved',999)");
    Ok(())
}

#[test]
fn polish_separates_inherent_properties_inflection_and_syncretism() -> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/polish.sql"), "pol")?;
    let connection = database.connection();
    assert_eq!(count(connection, "lexical_inflections WHERE entry_id = 2 AND form_id = 2")?, 2);
    assert_eq!(count(connection, "lexical_inflections WHERE entry_id = 3 AND paradigm_id = 2 AND slot_id = 4")?, 2);
    assert_eq!(count(connection, "lexical_slot_overrides WHERE entry_id = 1 AND slot_id = 4 AND state = 'not_applicable'")?, 1);
    assert_eq!(count(connection, "lexical_entry_feature_bundles e JOIN grammatical_feature_bundle_members m ON m.bundle_id = e.bundle_id WHERE e.entry_id = 1 AND m.feature_code = 'aspect' AND m.value_code = 'perfective'")?, 1);
    reject(connection, "INSERT INTO lexical_inflections VALUES (1,1,4,2,'replace',1,'fixture')");
    reject(connection, "INSERT INTO lexical_inflections VALUES (2,2,1,4,'replace',2,'fixture')");
    reject(connection, "INSERT INTO grammatical_feature_bundle_members VALUES (1,'self','gender',1,'known','perfective')");
    reject(connection, "INSERT INTO grammatical_feature_bundle_members VALUES (1,'self','gender',1,'unknown','feminine')");
    Ok(())
}

#[test]
fn arabic_keeps_roots_templates_vocalization_and_contextual_glyphs_distinct() -> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/arabic.sql"), "ara")?;
    let connection = database.connection();
    assert_eq!(count(connection, "graphic_index_categories")?, 0);
    assert_eq!(count(connection, "graphic_glyphs WHERE unit_id = 3")?, 4);
    assert_eq!(count(connection, "lexical_form_representations WHERE entry_id = 1 AND form_id = 1")?, 2);
    assert_eq!(count(connection, "morphological_analysis_members WHERE morpheme_id = 1")?, 3);
    assert_eq!(count(connection, "morphological_alignment_slot_bindings")?, 9);
    for analysis in 1..=3 {
        let query = format!(r#"SELECT string_agg(substr(r.text, CAST(a.start_scalar AS BIGINT) + 1,
            CAST(a.end_scalar AS BIGINT) - CAST(a.start_scalar AS BIGINT)), '' ORDER BY a.ordinal)
            FROM morphological_alignment_spans a JOIN lexical_form_representations r ON r.id = a.representation_id
            WHERE a.analysis_id = {analysis} AND a.member_id = 1"#);
        assert_eq!(scalar(connection, &query)?, "كتب");
    }
    reject(connection, "INSERT INTO morphological_alignment_spans VALUES (1,1,1,1,5,4,0,1)");
    reject(connection, "INSERT INTO morphological_alignment_slot_bindings VALUES (1,1,1,1,2,'C1')");
    Ok(())
}

#[test]
fn thai_models_nonmatching_written_and_spoken_order_and_tone_conditions() -> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/thai.sql"), "tha")?;
    let connection = database.connection();
    assert_eq!(scalar(connection, "SELECT string_agg(CAST(graphic_segment_ordinal AS VARCHAR) || ':' || CAST(phonological_position AS VARCHAR), ',' ORDER BY ordinal) FROM lexical_pronunciation_alignment_links")?, "1:2,2:1,3:3");
    assert_eq!(count(connection, "orthographic_rule_conditions WHERE rule_id = 1")?, 2);
    assert_eq!(count(connection, "orthographic_rule_phonological_conditions WHERE rule_id = 1")?, 1);
    assert_eq!(count(connection, "grammatical_features")?, 0);
    assert_eq!(count(connection, "graphic_index_categories")?, 0);
    reject(connection, "INSERT INTO lexical_pronunciation_alignment_links VALUES (1,1,1,4,1,99)");
    reject(connection, "INSERT INTO lexical_pronunciation_alignment_links VALUES (1,1,1,4,NULL,NULL)");
    reject(connection, "INSERT INTO orthographic_rule_conditions VALUES (1,'standard','onset','consonant_class','mai_ek')");
    Ok(())
}

#[test]
fn japanese_supports_mixed_scripts_and_register_specific_inflections() -> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/japanese.sql"), "jpn")?;
    let connection = database.connection();
    assert_eq!(count(connection, "writing_system_scripts WHERE writing_system_code = 'japanese-mixed'")?, 4);
    assert_eq!(count(connection, "writing_system_type_assignments WHERE writing_system_code = 'japanese-mixed'")?, 3);
    assert_eq!(count(connection, "lexical_form_representations WHERE entry_id = 1 AND form_id = 1")?, 2);
    assert_eq!(count(connection, "lexical_inflections WHERE entry_id = 1 AND form_id = 4")?, 2);
    assert_eq!(count(connection, "lexical_inflections WHERE entry_id = 1 AND slot_id = 3")?, 2);
    assert_eq!(count(connection, "lexical_form_usage_labels WHERE form_id = 5 AND label_code = 'colloquial'")?, 1);
    reject(connection, "INSERT INTO orthography_scripts VALUES ('standard','japanese-mixed','Arab')");
    Ok(())
}

#[test]
fn swahili_supports_noun_classes_and_independent_agreement_roles() -> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/swahili.sql"), "swa")?;
    let connection = database.connection();
    assert_eq!(scalar(connection, "SELECT string_agg(role_code || ':' || value_code, ',' ORDER BY role_code) FROM grammatical_feature_bundle_members WHERE bundle_id = 1 AND feature_code = 'person'")?, "object:second,subject:first");
    assert_eq!(scalar(connection, "SELECT string_agg(role_code || ':' || value_code, ',' ORDER BY role_code) FROM grammatical_feature_bundle_members WHERE bundle_id = 2 AND feature_code = 'noun_class'")?, "object:2,subject:1");
    assert_eq!(count(connection, "morphological_alignment_spans WHERE analysis_id = 1")?, 5);
    reject(connection, "INSERT INTO grammatical_feature_bundle_members VALUES (1,'subject','person',1,'known','third')");
    Ok(())
}

#[test]
fn lexical_sources_and_expression_patterns_are_independent_of_entry_identity()
-> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/mandarin.sql"), "cmn")?;
    let connection = database.connection();
    assert_eq!(count(connection, "lexical_entry_type_assignments WHERE entry_id = 4")?, 2);
    assert_eq!(count(connection, "source_lexical_entry_links WHERE record_key = 'synthetic-group'")?, 2);
    assert_eq!(count(connection, "source_lexical_entry_links WHERE entry_id = 1")?, 2);
    assert_eq!(count(connection, "expression_pattern_parts WHERE pattern_id = 1")?, 4);
    assert_eq!(count(connection, "grammatical_construction_expression_patterns WHERE pattern_id = 1")?, 1);
    reject(connection, "INSERT INTO source_lexical_sense_links VALUES ('fixture','synthetic-idiom',4,5)");
    reject(connection, "INSERT INTO expression_pattern_parts VALUES (1,5,NULL,'missing')");
    reject(connection, "INSERT INTO expression_pattern_parts VALUES (1,5,'越','condition')");
    Ok(())
}

#[test]
fn regular_declension_and_conjugation_share_rules_without_materialized_forms()
-> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/polish.sql"), "pol")?;
    let connection = database.connection();
    assert_eq!(count(connection, "lexical_slot_overrides WHERE entry_id IN (4,5)")?, 0);
    assert_eq!(count(connection, "lexical_inflections WHERE entry_id IN (4,5)")?, 0);
    assert_eq!(count(connection, "morphological_slot_rules WHERE paradigm_id = 3")?, 3);
    assert_eq!(count(connection, "morphological_slot_targets WHERE entry_id = 4")?, 1);
    let query = "SELECT string_agg(s.text || o.output_text, ',' ORDER BY s.entry_id) \
        FROM lexical_entry_paradigms a \
        JOIN morphological_slot_rules b ON b.paradigm_id = a.paradigm_id \
        JOIN morphological_rules r ON r.id = b.rule_id \
        JOIN lexical_stems s ON s.entry_id = a.entry_id AND s.role_code = r.stem_role \
            AND s.orthography_code = r.orthography_code \
        JOIN morphological_rule_operations o ON o.rule_id = r.id \
        WHERE a.paradigm_id = 3 AND b.slot_id = 1 AND o.operation = 'append'";
    assert_eq!(scalar(connection, query)?, "kobietę,gazetę");
    assert_eq!(count(connection, "lexical_form_parts WHERE composition_id = 1")?, 2);
    reject(connection, "INSERT INTO morphological_rule_operations VALUES (1,2,'replace_suffix',NULL,'e')");
    reject(connection, "INSERT INTO lexical_slot_overrides VALUES (4,1,1,'defective','fixture','reviewed')");
    reject(connection, "INSERT INTO lexical_inflections VALUES (4,3,1,1,'replace',1,'fixture')");
    let database = fixture(include_str!("fixtures/linguistic-blueprint/japanese.sql"), "jpn")?;
    let connection = database.connection();
    assert_eq!(count(connection, "lexical_slot_overrides WHERE entry_id = 4 AND slot_id IN (1,2)")?, 0);
    assert_eq!(count(connection, "lexical_slot_overrides WHERE entry_id = 4 AND slot_id = 3 AND state = 'supplement'")?, 1);
    assert_eq!(count(connection, "lexical_sense_relation_contexts WHERE sense_id = 1")?, 2);
    assert_eq!(count(connection, "lexical_form_contexts WHERE entry_id = 1 AND form_id = 2")?, 1);
    assert_eq!(count(connection, "grammatical_construction_contexts WHERE construction_id = 1")?, 1);
    reject(connection, "INSERT INTO lexical_sense_relation_contexts VALUES (1,2,'humble_alternative','fixture',2)");
    Ok(())
}

#[test]
fn source_classification_tracks_coverage_without_mutating_canonical_entries() -> Result<(), Box<dyn Error>> {
    let database = fixture(include_str!("fixtures/linguistic-blueprint/mandarin.sql"), "cmn")?;
    let connection = database.connection();
    let entries = count(connection, "lexical_entries")?;
    execute_sql(connection, include_str!("fixtures/linguistic-blueprint/classification.sql"))?;
    assert_eq!(count(connection, "source_classification_coverage")?, 5);
    assert_eq!(count(connection, "source_classification_coverage WHERE disposition = 'accepted'")?, 2);
    assert_eq!(count(connection, "source_classification_coverage WHERE disposition = 'pending'")?, 2);
    assert_eq!(count(connection, "source_classification_coverage WHERE disposition = 'proposed'")?, 1);
    assert_eq!(count(connection, "incomplete_source_classification_assessments")?, 0);
    assert_eq!(count(connection, "lexical_reconciliation_members WHERE proposal_id = 1")?, 2);
    assert_eq!(count(connection, "lexical_entries")?, entries);
    reject(connection, "INSERT INTO source_classification_assignments VALUES (1,99,'lexeme')");
    reject(connection, "INSERT INTO source_classification_sense_categories VALUES (1,1,99,'verb')");
    reject(connection, "INSERT INTO lexical_reconciliation_candidates VALUES (1,999)");
    reject(connection, "INSERT INTO source_classification_assessments SELECT 4,source_id,record_key,methodology_code,input_sha256,'reuse','accepted',NULL,1,'Different input' FROM source_classification_inputs WHERE record_key = 'synthetic-idiom'");
    reject(connection, "UPDATE source_classification_current SET assessment_id = 1 WHERE record_key = 'synthetic-idiom'");
    connection.execute("INSERT INTO source_classification_assessments SELECT 4,source_id,record_key,methodology_code,input_sha256,'editorial','accepted',NULL,NULL,'Incomplete decision' FROM source_classification_inputs WHERE record_key = 'synthetic-idiom'", Parameters::None)?;
    assert_eq!(count(connection, "incomplete_source_classification_assessments WHERE id = 4")?, 1);
    Ok(())
}
