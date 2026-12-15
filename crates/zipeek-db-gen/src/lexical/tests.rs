use super::*;
use crate::{
    database::GeneratorDatabase, reference_data::import_catalogue, schema::create_schema, search,
};
use std::error::Error as StdError;
use std::path::Path;
use zipeek_assets::{inputs::verify, sha256_hex};
use zipeek_core::cedict::normalize_pronunciation;
use zipeek_data_protocol::visual::*;
use zipeek_data_protocol::{
    Dictionary, EntryExampleSentence, ExampleSentence, ExampleSentenceId, ModelProvenance,
    ReviewStatus, SentenceSourceKind, UsageExample, decode_dictionary, encode_dictionary,
    validate_dictionary,
};
use zipeek_db::dictionary::{ENTRY_EXAMPLES, VisualFamilySearch};
use zipeek_db::native::{Connection, DatabaseSession, Parameters};

fn fixture() -> Result<Dictionary, Box<dyn StdError>> {
    let mut dictionary: Dictionary = serde_json::from_str(include_str!(
        "../../../zipeek-data-compiler/data/metadata.json"
    ))?;
    dictionary.entries = include_str!("../../tests/fixtures/canonical-regression.jsonl")
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    dictionary.entry_id_high_water = 2854;
    dictionary.sense_id_high_water = 3808;
    Ok(decode_dictionary(&encode_dictionary(dictionary)?)?)
}

fn count(connection: &Connection, query: &'static str) -> Result<i64, Box<dyn StdError>> {
    Ok(search::count(connection, query)?)
}

#[test]
fn curated_dictionary_preserves_identity_forms_classifiers_and_grammar()
-> Result<(), Box<dyn StdError>> {
    let dictionary = fixture()?;
    let db = GeneratorDatabase::open()?;
    let connection = db.connection();
    create_schema(connection)?;
    import_catalogue(connection, include_bytes!("../../data/categories.csv"))?;
    for pattern in &dictionary.grammar_pattern_ids {
        connection.execute(
            "INSERT INTO grammar_patterns (id,label,pinyin,explanation,provenance) VALUES ($1,'Fixture',NULL,'Fixture','Fixture')",
            Parameters::Positional(&[&(pattern.get() as i32)]),
        )?;
    }
    repository::LexicalRepository::new(connection).insert(&dictionary, &"a".repeat(64))?;
    search::populate(connection)?;
    let expected_entries = dictionary
        .entries
        .iter()
        .map(|entry| {
            entry.hsk.as_ref().map_or(0, |hsk| {
                hsk.hsk2.is_some() as usize + hsk.hsk3.is_some() as usize
            })
        })
        .sum::<usize>();
    let expected_forms = dictionary
        .entries
        .iter()
        .flat_map(|entry| &entry.forms)
        .map(|form| {
            form.hsk.as_ref().map_or(0, |hsk| {
                hsk.hsk2.is_some() as usize + hsk.hsk3.is_some() as usize
            })
        })
        .sum::<usize>();
    assert_eq!(
        count(connection, "SELECT count(*) FROM lexical_proficiency_assignments")?,
        expected_entries as i64
    );
    assert_eq!(
        count(connection, "SELECT count(*) FROM lexical_form_proficiency_assignments")?,
        expected_forms as i64
    );
    assert_eq!(
        count(connection, "SELECT count(*) FROM lexical_entries")?,
        dictionary.entries.len() as i64
    );
    assert_eq!(
        count(connection, "SELECT count(*) FROM lexical_senses")?,
        dictionary
            .entries
            .iter()
            .map(|entry| entry.senses.len() as i64)
            .sum::<i64>()
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM word_search_keys k JOIN lexical_entries w ON w.id=k.word_id WHERE k.simplified='B超' AND w.simplified='B型超声'"
        )?,
        1
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM lexical_classifiers c JOIN lexical_senses s ON s.id=c.sense_id JOIN lexical_entries w ON w.id=s.entry_id WHERE w.simplified='菜'"
        )?,
        4
    );
    assert!(
        count(
            connection,
            "SELECT count(*) FROM lexical_grammar_links g JOIN lexical_senses s ON s.id=g.sense_id JOIN lexical_entries w ON w.id=s.entry_id WHERE w.simplified='在' AND g.pattern_id=9"
        )? > 0
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM lexical_sense_categories c JOIN lexical_senses s ON s.id=c.sense_id JOIN lexical_entries w ON w.id=s.entry_id WHERE w.simplified='爱因斯坦' AND c.category_id=213"
        )?,
        1
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM lexical_entries WHERE id=1 AND kind='term' AND review_status='reviewed' AND hanzi_count=0 AND character_count=3"
        )?,
        1
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM lexical_entries WHERE simplified='B型超声' AND hanzi_count=3 AND character_count=4"
        )?,
        1
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM word_characters wc JOIN lexical_entries e ON e.id=wc.word_id WHERE e.simplified='110'"
        )?,
        0
    );
    assert_eq!(
        count(
            connection,
            "SELECT count(*) FROM word_characters wc JOIN lexical_entries e ON e.id=wc.word_id WHERE e.simplified='B型超声'"
        )?,
        3
    );
    Ok(())
}

#[test]
fn corrupt_protobuf_is_rejected_before_database_insertion() {
    assert!(decode_dictionary(&[255, 255, 255]).is_err());
}

#[test]
fn shared_sentences_import_once_enforce_association_keys_and_project_three_reviewed_examples()
-> Result<(), Box<dyn StdError>> {
    let mut dictionary = fixture()?;
    let entry = dictionary
        .entries
        .iter()
        .find(|entry| entry.id.get() == 24)
        .ok_or("Missing entry fixture")?;
    let first = entry.id;
    let senses = [entry.senses[0].id, entry.senses[1].id];
    let second = dictionary
        .entries
        .iter()
        .find(|entry| entry.id.get() == 26)
        .ok_or("Missing second entry fixture")?
        .id;
    for id in 1..=5 {
        dictionary.example_sentences.push(ExampleSentence {
            id: ExampleSentenceId::new(id)?,
            content: UsageExample {
                chinese: "他在这里。".into(),
                english: Some(format!("Synthetic interpretation {id}")),
                pinyin: Some("ta1 zai4 zhe4 li3".into()),
                sources: vec![],
            },
            traditional: Some("他在這裡。".into()),
            source_kind: SentenceSourceKind::AiGenerated,
            model_provenance: Some(ModelProvenance {
                provider: "test fixture".into(),
                model: "no inference performed".into(),
            }),
            review_status: if id == 2 {
                ReviewStatus::Pending
            } else {
                ReviewStatus::Reviewed
            },
        });
        dictionary
            .entry_example_sentences
            .push(EntryExampleSentence {
                entry_id: first,
                sentence_id: ExampleSentenceId::new(id)?,
                sense_id: None,
                display_order: id + 2,
            });
    }
    dictionary.entry_example_sentences[0].sense_id = Some(senses[0]);
    dictionary
        .entry_example_sentences
        .push(EntryExampleSentence {
            entry_id: first,
            sentence_id: ExampleSentenceId::new(1)?,
            sense_id: Some(senses[1]),
            display_order: 2,
        });
    dictionary
        .entry_example_sentences
        .push(EntryExampleSentence {
            entry_id: second,
            sentence_id: ExampleSentenceId::new(1)?,
            sense_id: None,
            display_order: 1,
        });
    dictionary.sentence_id_high_water = 5;
    validate_dictionary(&dictionary)?;
    let db = GeneratorDatabase::open()?;
    let connection = db.connection();
    create_schema(connection)?;
    import_catalogue(connection, include_bytes!("../../data/categories.csv"))?;
    for pattern in &dictionary.grammar_pattern_ids {
        connection.execute("INSERT INTO grammar_patterns (id,label,explanation,provenance) VALUES ($1,'Fixture','Fixture','Fixture')", Parameters::Positional(&[&(pattern.get() as i32)]))?;
    }
    repository::LexicalRepository::new(connection).insert(&dictionary, &"a".repeat(64))?;
    assert_eq!(
        count(connection, "SELECT count(*) FROM example_sentences")?,
        5
    );
    assert_eq!(
        count(connection, "SELECT count(*) FROM entry_example_sentences")?,
        7
    );
    let sql = format!("SELECT to_json(result)::VARCHAR FROM ({ENTRY_EXAMPLES}) AS result");
    let mut result = connection.query(&sql, Parameters::Positional(&[&24_i32]))?;
    let mut examples = Vec::<serde_json::Value>::new();
    while let Some(chunk) = result.next_chunk()? {
        let vector = chunk.get_vector_at::<String>(0)?;
        let reader = vector.reader()?;
        for value in reader.iter() {
            examples.push(serde_json::from_str(
                value.ok_or("Missing projected example")?,
            )?);
        }
    }
    assert_eq!(
        examples
            .iter()
            .map(|row| row["sentence_id"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [1, 3, 4]
    );
    assert_eq!(examples[0]["sense_context"], "1, 2");
    assert_eq!(examples[0]["traditional"], "他在這裡。");
    for invalid in [
        "INSERT INTO entry_example_sentences VALUES (24,3,NULL,0,9)",
        "INSERT INTO entry_example_sentences VALUES (24,3,NULL,1,9)",
        "INSERT INTO entry_example_sentences VALUES (24,99,NULL,0,9)",
        "INSERT INTO entry_example_sentences SELECT 24,3,id,id,9 FROM lexical_senses WHERE entry_id=26 LIMIT 1",
        "INSERT INTO entry_example_sentences VALUES (24,3,NULL,0,0)",
    ] {
        assert!(
            connection.execute(invalid, Parameters::None).is_err(),
            "Invalid association was inserted: {invalid}"
        );
    }
    Ok(())
}

#[test]
fn grammar_fingerprint_is_informational_during_wip() -> Result<(), Box<dyn StdError>> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/MANIFEST.toml");
    let inputs = verify(&manifest)?;
    let mut dictionary: Dictionary = serde_json::from_str(include_str!(
        "../../../zipeek-data-compiler/data/metadata.json"
    ))?;
    dictionary.grammar_catalogue_sha256 = "0".repeat(64);
    let mut compiled = CompiledDictionary {
        dictionary,
        sha256: String::new(),
        size_bytes: 0,
    };
    compiled.verify_catalogues(&inputs)?;
    compiled.dictionary.category_catalogue_sha256 = "0".repeat(64);
    assert!(matches!(
        compiled.verify_catalogues(&inputs),
        Err(LexicalImportError::Catalogue("vocabulary-categories"))
    ));
    Ok(())
}

#[test]
fn visual_dataset_import_preserves_reuse_families_and_current_inputs()
-> Result<(), Box<dyn StdError>> {
    let mut dictionary = fixture()?;
    let methodology: VisualMethodology = serde_json::from_str(include_str!(
        "../../../zipeek-data-compiler/data/visual/methodology.json"
    ))?;
    let mut dataset = VisualDataset {
        methodology,
        families: Vec::new(),
        representations: Vec::new(),
        assessments: Vec::new(),
    };
    let family = VisualFamilyDraft {
        label: "Emergency call".into(),
        definition: "Visually similar scenes of people making emergency calls.".into(),
    };
    let draft = VisualAssessmentDraft {
        outcome: VisualAssessmentOutcome::Representable,
        rationale: "The meaning is illustrated by an emergency call in context.".into(),
        representations: vec![
            VisualDraft {
                representation_kind: RepresentationKind::Scene,
                interpretation: VisualInterpretation::Contextual,
                visual_subject: "A person making an emergency phone call".into(),
                existing_family_ids: Vec::new(),
                proposed_families: vec![family.clone(), VisualFamilyDraft {
                    label: "Telephone use".into(),
                    definition: "Depictions of a person using a telephone.".into(),
                }],
                rationale: "Illustrates contacting an emergency service.".into(),
            },
            VisualDraft {
                representation_kind: RepresentationKind::Scene,
                interpretation: VisualInterpretation::Contextual,
                visual_subject: "A dispatcher answering an urgent telephone call".into(),
                existing_family_ids: Vec::new(),
                proposed_families: vec![family],
                rationale: "Illustrates the receiving end of an emergency call.".into(),
            },
        ],
    };
    for entry in dictionary.entries.iter().take(2) {
        let sense_id = entry.senses[0].id;
        let input = VisualInput::from_entry(entry, sense_id, &dataset.methodology, normalize_pronunciation)?;
        let mut bytes = serde_json::to_vec_pretty(&draft)?;
        bytes.push(b'\n');
        let proposal = VisualProposal {
            entry_id: entry.id,
            sense_id,
            input_sha256: sha256_hex(&input.fingerprint_bytes()),
            proposal_sha256: sha256_hex(&bytes),
            model_provenance: ModelProvenance { provider: "fixture".into(), model: "fixture".into() },
            draft: draft.clone(),
        };
        dataset.apply_proposal(entry, &proposal, sha256_hex, normalize_pronunciation)?;
    }
    dataset.families.iter_mut().find(|family| family.label == "Emergency call")
        .ok_or("Missing visual family")?.aliases.push("Urgent call".into());
    dataset.canonicalize();
    dataset.verify_fingerprints(&dictionary.entries, sha256_hex, normalize_pronunciation)?;
    dictionary.visual = Some(dataset);
    let mut dictionary = decode_dictionary(&encode_dictionary(dictionary)?)?;
    let changed_entry = dictionary.entries[0].id;
    let changed_sense = dictionary.entries[0].senses[0].id;
    let unchanged_entry = dictionary.entries[1].id;
    dictionary.entries[0].senses[0].definition = Some("Changed after compilation".into());
    let db = GeneratorDatabase::open()?;
    let connection = db.connection();
    create_schema(connection)?;
    import_catalogue(connection, include_bytes!("../../data/categories.csv"))?;
    for pattern in &dictionary.grammar_pattern_ids {
        connection.execute("INSERT INTO grammar_patterns (id,label,pinyin,explanation,provenance) VALUES ($1,'Fixture',NULL,'Fixture','Fixture')", Parameters::Positional(&[&(pattern.get() as i32)]))?;
    }
    repository::LexicalRepository::new(connection).insert(&dictionary, &"a".repeat(64))?;
    let session = DatabaseSession::new(connection);
    let changed = session.visual_assessments(changed_entry, Some(changed_sense))?;
    let unchanged = session.visual_assessments(unchanged_entry, None)?;
    assert_eq!(changed.len(), 1);
    assert_eq!(unchanged.len(), 1);
    assert!(!changed[0].input_current);
    assert!(unchanged[0].input_current);
    assert_eq!(changed[0].representations.len(), 2);
    assert_eq!(unchanged[0].representations.len(), 2);
    assert_eq!(changed[0].representations[0].representation.representation_id, unchanged[0].representations[0].representation.representation_id);
    assert_eq!(changed[0].representations[0].families.len(), 2);
    assert_eq!(session.visual_families(&VisualFamilySearch::new("urgent call")?)?.len(), 1);
    let coverage = session.visual_coverage()?.ok_or("Missing visual coverage")?;
    assert_eq!((coverage.current_pending, coverage.stale, coverage.current_reviewed), (1, 1, 0));
    assert_eq!(count(connection, "SELECT count(*) FROM visual_representations")?, 2);
    assert_eq!(count(connection, "SELECT count(*) FROM visual_family_members")?, 3);
    assert_eq!(count(connection, "SELECT count(*) FROM visual_assessment_representations")?, 4);
    Ok(())
}
