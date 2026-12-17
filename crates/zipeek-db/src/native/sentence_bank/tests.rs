use crate::SqlStatement;
use zipeek_core::SenseId;
use super::*;
use crate::dictionary::*;
use crate::native::*;
use crate::native::{Environment, Parameters, StorageLocation, learning::NativeLearningRepository};
use crate::sentence_bank::*;
use zipeek_core::material::*;

const MISSING: &str = "9223372036854775807";

fn sentence(id: &str) -> SentenceRecord {
    let mut record: SentenceRecord = serde_json::from_str(r#"{"id":"1","revision":"1","origin":"manual","draft":{"forms":[{"language_code":"cmn","orthography_code":"simplified","text":"\u6211\u53bb\u5b66\u6821\u3002"}],"intended_meaning":"I go to school."},"assessment":{"sentence_revision":"1","acceptability":"natural","explanation":{"language_code":"eng","text":"Natural statement."},"provenance":null,"analysis":{"pronunciations":[{"form_position":0,"transcription":{"notation_code":"pinyin","variety_code":null,"text":"W\u01d2 q\u00f9 xu\u00e9xi\u00e0o."}}],"translations":[{"language_code":"eng","kind":"natural","text":"I go to school."}],"proficiency":[{"framework_code":"hsk3","level_code":"1"}],"alternatives":["I am going to school."],"features":["Subject verb object"],"nuance":["Tense depends on context."],"rationale":"Basic verb phrase.","vocabulary":[{"form_position":0,"surface_text":"\u6211","span":{"start":0,"end":1},"meaning":{"language_code":"eng","text":"I"},"pronunciation":{"notation_code":"pinyin","variety_code":null,"text":"w\u01d2"},"lexical_reference":null},{"form_position":0,"surface_text":"\u53bb","span":{"start":1,"end":2},"meaning":{"language_code":"eng","text":"go"},"pronunciation":{"notation_code":"pinyin","variety_code":null,"text":"q\u00f9"},"lexical_reference":null},{"form_position":0,"surface_text":"\u5b66\u6821","span":{"start":2,"end":4},"meaning":{"language_code":"eng","text":"school"},"pronunciation":{"notation_code":"pinyin","variety_code":null,"text":"xu\u00e9xi\u00e0o"},"lexical_reference":null}],"grammar":[{"form_position":0,"pattern":"destination","explanation":{"language_code":"eng","text":"The verb precedes the destination."},"example_fragment":"\u53bb\u5b66\u6821","span":{"start":1,"end":4}}],"notes":["Use context to determine tense."]}}}"#).unwrap();
    record.id = id.to_owned();
    record
}

fn replace_text(record: &mut SentenceRecord, text: String) {
    let primary = record.draft.primary_form();
    let form = WrittenForm::new(
        primary.language_code().clone(),
        primary.orthography_code().clone(),
        text,
    )
    .unwrap();
    record.draft = SentenceDraft::new(vec![form], record.draft.intended_meaning()).unwrap();
}

fn other_sentence() -> SentenceRecord {
    let mut record = sentence("2");
    replace_text(&mut record, "\u{6211}\u{4e0a}\u{5b66}\u{3002}".into());
    let analysis = &mut record.assessment.as_mut().unwrap().analysis;
    analysis.pronunciations[0].transcription.text = "W\u{1d2} sh\u{e0}ngxu\u{e9}.".into();
    analysis.vocabulary.truncate(1);
    let mut word = analysis.vocabulary[0].clone();
    word.surface_text = "\u{4e0a}\u{5b66}".into();
    word.span = TextSpan::new(1, 3).unwrap();
    word.pronunciation.as_mut().unwrap().text = "sh\u{e0}ngxu\u{e9}".into();
    word.meaning.as_mut().unwrap().text = "go to school".into();
    analysis.vocabulary.push(word);
    analysis.grammar.clear();
    record
}

fn get_sentence(repository: &NativeSentenceBank<'_>, id: &str) -> Vec<SentenceRecord> {
    let SentenceBankResponse::Sentences(records) = repository
        .query(SentenceBankQuery::GetSentence { id: id.into() })
        .unwrap()
    else {
        panic!("expected sentences");
    };
    records
}

fn get_set(repository: &NativeSentenceBank<'_>, id: &str) -> Vec<SentenceSetRecord> {
    let SentenceBankResponse::Sets(records) = repository
        .query(SentenceBankQuery::GetSet { id: id.into() })
        .unwrap()
    else {
        panic!("expected Sentence Sets");
    };
    records
}

fn create_sentence(
    repository: &NativeSentenceBank<'_>,
    record: &SentenceRecord,
    add_to: Option<SetTarget>,
) -> SentenceRecord {
    let response = repository.mutate(insert(record, add_to)).unwrap();
    let SentenceBankResponse::Sentences(mut records) = response else {
        panic!("expected sentence")
    };
    assert_eq!(records.len(), 1);
    records.remove(0)
}

fn insert(record: &SentenceRecord, add_to: Option<SetTarget>) -> SentenceBankMutation {
    SentenceBankMutation::InsertSentence {
        sentence: Box::new(NewSentence::new(
            record.origin,
            record.material().unwrap().content(),
        )),
        add_to,
    }
}

fn create_set(
    repository: &NativeSentenceBank<'_>,
    name: &str,
    members: Vec<String>,
) -> SentenceSetRecord {
    let response = repository
        .mutate(SentenceBankMutation::CreateSet {
            set: NewSentenceSet {
                name: name.into(),
                members,
            },
        })
        .unwrap();
    let SentenceBankResponse::Sets(mut records) = response else {
        panic!("expected set")
    };
    assert_eq!(records.len(), 1);
    records.remove(0)
}

fn target(set: &SentenceSetRecord) -> SetTarget {
    SetTarget {
        id: set.id.clone(),
        expected_revision: set.revision.clone(),
    }
}

#[test]
fn sentence_bank_round_trip_membership_revisions_and_history_independence() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let history = NativeLearningRepository::new(&connection);
    history.initialize().unwrap();
    history.initialize().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    let mut travel = create_set(&repository, "Travel", Vec::new());
    let original = create_sentence(&repository, &sentence("1"), Some(target(&travel)));
    assert_eq!(
        get_sentence(&repository, &original.id),
        vec![original.clone()]
    );
    assert!(
        repository
            .mutate(insert(&other_sentence(), Some(target(&travel))))
            .is_err()
    );
    travel.members.push(original.id.clone());
    travel.revision = "2".into();
    assert_eq!(get_set(&repository, &travel.id), vec![travel.clone()]);
    let second = create_sentence(&repository, &other_sentence(), Some(target(&travel)));
    assert_ne!(second.id, original.id);
    travel.members.push(second.id.clone());
    travel.revision = "3".into();
    assert_eq!(get_set(&repository, &travel.id), vec![travel.clone()]);
    let daily = create_set(
        &repository,
        "Daily",
        vec![second.id.clone(), original.id.clone()],
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::ListSetSentences {
                id: daily.id.clone(),
                offset: 0,
                limit: 100,
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![second.clone(), original.clone()])
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::PracticeSentences {
                set_id: Some(daily.id.clone()),
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![second.clone(), original.clone()])
    );
    let SentenceBankResponse::Sentences(snapshot) = repository
        .query(SentenceBankQuery::PracticeSentences { set_id: None })
        .unwrap()
    else {
        panic!("expected sentences")
    };
    assert_eq!(snapshot.len(), 2);
    assert!(snapshot.contains(&original));
    assert!(snapshot.contains(&second));
    let mut duplicate = original.clone();
    let text = duplicate.draft.text().replace('\u{3002}', ".");
    replace_text(&mut duplicate, text);
    assert!(repository.mutate(insert(&duplicate, None)).is_err());
    assert_eq!(
        repository
            .query(SentenceBankQuery::FindSentence {
                form: duplicate.draft.primary_form().clone()
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![original.clone()])
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::ListSentences {
                search: "xu\u{e9}xi\u{e0}o".into(),
                offset: 0,
                limit: 5
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![original.clone()])
    );
    let mut changed = travel.clone();
    changed.revision = "4".into();
    changed.name = "Transport".into();
    changed.members.reverse();
    let mut invalid = changed.clone();
    invalid.members.push(MISSING.into());
    assert!(
        repository
            .mutate(SentenceBankMutation::ReplaceSet {
                set: invalid,
                expected_revision: "3".into()
            })
            .is_err()
    );
    assert_eq!(get_set(&repository, &travel.id), vec![travel.clone()]);
    repository
        .mutate(SentenceBankMutation::ReplaceSet {
            set: changed.clone(),
            expected_revision: "3".into(),
        })
        .unwrap();
    assert_eq!(get_set(&repository, &travel.id), vec![changed]);
    let mut revised = original.clone();
    revised.revision = "2".into();
    revised.assessment.as_mut().unwrap().sentence_revision = Revision::new(2).unwrap();
    let text = revised.draft.text().replace('\u{3002}', "\u{ff01}");
    replace_text(&mut revised, text);
    revised.assessment.as_mut().unwrap().analysis.pronunciations[0].transcription.text =
        "W\u{1d2} q\u{f9} xu\u{e9}xi\u{e0}o!".into();
    let replace = SentenceBankMutation::ReplaceSentence {
        sentence: Box::new(revised.clone()),
        expected_revision: "1".into(),
    };
    repository.mutate(replace.clone()).unwrap();
    assert!(repository.mutate(replace).is_err());
    history.erase_progress().unwrap();
    history.erase().unwrap();
    assert_eq!(get_sentence(&repository, &original.id), vec![revised]);
    assert_eq!(get_set(&repository, &daily.id), vec![daily.clone()]);
    repository
        .mutate(SentenceBankMutation::DeleteSet {
            id: travel.id.clone(),
            expected_revision: "4".into(),
        })
        .unwrap();
    assert!(get_set(&repository, &travel.id).is_empty());
    assert_eq!(get_sentence(&repository, &second.id), vec![second]);
    repository
        .mutate(SentenceBankMutation::DeleteSentence {
            id: original.id.clone(),
            expected_revision: "2".into(),
        })
        .unwrap();
    assert!(get_sentence(&repository, &original.id).is_empty());
    let mut daily = daily;
    daily.revision = "2".into();
    daily.members.retain(|id| id != &original.id);
    assert_eq!(get_set(&repository, &daily.id), vec![daily]);
}

#[test]
fn failure_after_sentence_insert_rolls_back_the_entire_mutation() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    repository.initialize().unwrap();
    let original = create_sentence(&repository, &sentence("1"), None);
    connection.execute("CREATE UNIQUE INDEX test_unique_translation ON sentence_translations(language_code, kind, text)", Parameters::None).unwrap();
    assert!(repository.mutate(insert(&other_sentence(), None)).is_err());
    let SentenceBankResponse::Sentences(records) = repository
        .query(SentenceBankQuery::PracticeSentences { set_id: None })
        .unwrap()
    else {
        panic!("expected sentences")
    };
    assert_eq!(records, vec![original]);
}

#[test]
fn malformed_analysis_never_produces_a_write_plan() {
    let record = sentence("1");
    let mut input = NewSentence::new(record.origin, record.material().unwrap().content());
    input
        .assessment
        .as_mut()
        .unwrap()
        .analysis
        .vocabulary[0]
        .surface_text = "\u{82f9}\u{679c}".into();
    assert!(
        SentenceBankMutation::InsertSentence {
            sentence: Box::new(input),
            add_to: None
        }
        .plan(Some("1"))
        .is_err()
    );
    assert!(
        SentenceBankMutation::CreateSet {
            set: NewSentenceSet {
                name: "Travel".into(),
                members: vec!["1".into(), "1".into()]
            }
        }
        .plan(Some("1"))
        .is_err()
    );
    assert!(
        SentenceBankQuery::ListSentences {
            search: String::new(),
            offset: 0,
            limit: 101
        }
        .plan()
        .is_err()
    );
}

#[test]
fn attaching_an_assessed_sentence_checks_both_revisions_without_copying_content() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    NativeLearningRepository::new(&connection)
        .initialize()
        .unwrap();
    let repository = NativeSentenceBank::new(&connection);
    let original = create_sentence(&repository, &sentence("1"), None);
    let travel = create_set(&repository, "Travel", Vec::new());
    let mut stale = original.clone();
    stale.revision = "2".into();
    assert!(
        repository
            .mutate(SentenceBankMutation::AttachSentence {
                sentence: Box::new(stale),
                target: target(&travel)
            })
            .is_err()
    );
    let attach = SentenceBankMutation::AttachSentence {
        sentence: Box::new(original.clone()),
        target: target(&travel),
    };
    repository.mutate(attach.clone()).unwrap();
    assert!(repository.mutate(attach).is_err());
    assert_eq!(
        get_sentence(&repository, &original.id),
        vec![original.clone()]
    );
    let saved = get_set(&repository, &travel.id);
    assert_eq!(saved[0].members, vec![original.id.clone()]);
    assert_eq!(saved[0].revision, "2");
    assert!(
        repository
            .mutate(SentenceBankMutation::AttachSentence {
                sentence: Box::new(original),
                target: target(&saved[0])
            })
            .is_err()
    );
    assert_eq!(get_set(&repository, &travel.id), saved);
}

#[test]
fn sequence_ids_beyond_javascript_precision_and_repeated_occurrences_round_trip() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    connection
        .execute("DROP SEQUENCE sentence_ids", Parameters::None)
        .unwrap();
    connection
        .execute(
            "CREATE SEQUENCE sentence_ids START 9007199254740993",
            Parameters::None,
        )
        .unwrap();
    connection
        .execute("DROP SEQUENCE sentence_set_ids", Parameters::None)
        .unwrap();
    connection
        .execute(
            "CREATE SEQUENCE sentence_set_ids START 9223372036854775806",
            Parameters::None,
        )
        .unwrap();
    let travel = create_set(&repository, "Exact identities", Vec::new());
    assert_eq!(travel.id, "9223372036854775806");
    let mut input = sentence("1");
    replace_text(
        &mut input,
        "\u{6211}\u{53bb}\u{5b66}\u{6821}\u{ff0c}\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}"
            .to_owned(),
    );
    input.assessment.as_mut().unwrap().analysis.pronunciations[0].transcription.text =
        "W\u{1d2} q\u{f9} xu\u{e9}xi\u{e0}o, w\u{1d2} q\u{f9} xu\u{e9}xi\u{e0}o.".into();
    let mut repeated = input
        .assessment
        .as_mut()
        .unwrap()
        .analysis
        .vocabulary[0]
        .clone();
    repeated.span = TextSpan::new(5, 6).unwrap();
    input
        .assessment
        .as_mut()
        .unwrap()
        .analysis
        .vocabulary
        .push(repeated);
    let saved = create_sentence(&repository, &input, Some(target(&travel)));
    assert_eq!(saved.id, "9007199254740993");
    assert_eq!(
        saved
            .assessment
            .as_ref()
            .unwrap()
            .analysis
            .vocabulary
            .len(),
        4
    );
    assert_eq!(get_sentence(&repository, &saved.id), vec![saved.clone()]);
    assert_eq!(
        get_set(&repository, &travel.id)[0].members,
        vec![saved.id.clone()]
    );
    let mut stale = saved.clone();
    stale.revision = "2".into();
    replace_text(
        &mut stale,
        "\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}".to_owned(),
    );
    assert!(
        repository
            .mutate(SentenceBankMutation::ReplaceSentence {
                sentence: Box::new(stale),
                expected_revision: "1".into()
            })
            .is_err()
    );
    assert_eq!(get_sentence(&repository, &saved.id), vec![saved]);
}

fn written(language: &str, orthography: &str, text: &str) -> WrittenForm {
    WrittenForm::new(
        language.parse().unwrap(),
        orthography.parse().unwrap(),
        text.to_owned(),
    )
    .unwrap()
}

fn unassessed(forms: Vec<WrittenForm>) -> SentenceRecord {
    SentenceRecord {
        id: "1".into(),
        revision: "1".into(),
        origin: SentenceOrigin::Manual,
        draft: SentenceDraft::new(forms, None).unwrap(),
        assessment: None,
    }
}

#[test]
fn multilingual_forms_round_trip_search_and_replacement_preserve_primary_semantics() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    for (language, text) in [
        ("eng", "  Hello world!  "),
        ("jpn", "\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}"),
        ("kor", "\u{c548}\u{b155}"),
        ("ara", "\u{645}\u{631}\u{62d}\u{628}\u{627}"),
    ] {
        let input = unassessed(vec![written(language, "standard", text)]);
        let transported: SentenceRecord =
            serde_json::from_slice(&serde_json::to_vec(&input).unwrap()).unwrap();
        assert_eq!(transported, input);
        let saved = create_sentence(&repository, &input, None);
        assert_eq!(saved.draft, input.draft);
        assert!(saved.assessment.is_none());
        assert_eq!(get_sentence(&repository, &saved.id), vec![saved]);
    }
    let mut input = unassessed(vec![
        written(
            "cmn",
            "simplified",
            "\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}",
        ),
        written(
            "cmn",
            "traditional",
            "\u{6211}\u{53bb}\u{5b78}\u{6821}\u{3002}",
        ),
    ]);
    input.draft = SentenceDraft::new(input.draft.forms().to_vec(), Some("School context")).unwrap();
    let mut saved = create_sentence(&repository, &input, None);
    assert_eq!(saved.draft, input.draft);
    assert_eq!(
        repository
            .query(SentenceBankQuery::FindSentence {
                form: saved.draft.forms()[1].clone()
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![saved.clone()])
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::ListSentences {
                search: "\u{5b78}".into(),
                offset: 0,
                limit: 10
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![saved.clone()])
    );
    let mut forms = saved.draft.forms().to_vec();
    forms.reverse();
    saved.draft = SentenceDraft::new(forms, saved.draft.intended_meaning()).unwrap();
    saved.revision = "2".into();
    repository
        .mutate(SentenceBankMutation::ReplaceSentence {
            sentence: Box::new(saved.clone()),
            expected_revision: "1".into(),
        })
        .unwrap();
    assert_eq!(get_sentence(&repository, &saved.id), vec![saved.clone()]);
    repository
        .mutate(SentenceBankMutation::DeleteSentence {
            id: saved.id.clone(),
            expected_revision: "2".into(),
        })
        .unwrap();
    assert!(get_sentence(&repository, &saved.id).is_empty());
}

#[test]
fn duplicate_detection_scopes_language_and_orthography_and_rejects_secondary_collisions() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    let english = create_sentence(
        &repository,
        &unassessed(vec![written("eng", "standard", "same")]),
        None,
    );
    let japanese = create_sentence(
        &repository,
        &unassessed(vec![written("jpn", "standard", "same")]),
        None,
    );
    assert_ne!(english.id, japanese.id);
    assert!(
        repository
            .mutate(insert(
                &unassessed(vec![
                    written("eng", "standard", "other"),
                    written("eng", "standard", "same")
                ]),
                None
            ))
            .is_err()
    );
    let simple = create_sentence(
        &repository,
        &unassessed(vec![written("cmn", "simplified", "\u{6211}.")]),
        None,
    );
    let traditional = create_sentence(
        &repository,
        &unassessed(vec![written("cmn", "traditional", "\u{6211}.")]),
        None,
    );
    assert_ne!(simple.id, traditional.id);
    assert!(
        repository
            .mutate(insert(
                &unassessed(vec![written("cmn", "simplified", "\u{6211}\u{3002}")]),
                None
            ))
            .is_err()
    );
    let draft = SentenceDraft::new(vec![written("eng", "standard", "English")], None).unwrap();
    let assessment = sentence("1").assessment.unwrap();
    assert!(ValidatedSentence::new(draft, Some(assessment)).is_err());
}

#[test]
fn dictionary_writing_profile_projects_canonical_registry_and_rejects_unknown_admission() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let session = DatabaseSession::new(&connection);
    let registry_schema = include_str!("../../dictionary/schema.sql")
        .split("CREATE TABLE lexical_entries")
        .next()
        .unwrap();
    session
        .execute_batch("dictionary registries", registry_schema)
        .unwrap();
    session.execute("INSERT INTO dictionary_language VALUES (1, 'cmn', 'cmn', 'Mandarin Chinese', 'Mandarin')").unwrap();
    session
        .execute("INSERT INTO writing_systems VALUES ('han', 'Chinese writing')")
        .unwrap();
    session.execute("INSERT INTO orthographies VALUES ('simplified', 'Simplified Chinese', 'han', NULL), ('traditional', 'Traditional Chinese', 'han', NULL)").unwrap();
    for statement in include_str!("../../dictionary/schema.sql").split(';') {
        if statement.trim_start().starts_with("CREATE TABLE proficiency_frameworks") || statement.trim_start().starts_with("CREATE TABLE proficiency_levels") { session.execute(statement).unwrap(); }
    }
    let mut rows: Vec<DictionaryWritingProfileRow> = session
        .read_rows(DICTIONARY_WRITING_PROFILE, QueryParameters::EMPTY, None)
        .unwrap();
    let profile = rows.remove(0).profile().unwrap();
    assert_eq!(profile.language_code.as_str(), "cmn");
    assert_eq!(
        profile
            .orthographies
            .iter()
            .map(|item| item.code.as_str())
            .collect::<Vec<_>>(),
        vec!["simplified", "traditional"]
    );
    assert!(profile.admits(&written("cmn", "traditional", "\u{5b78}\u{6821}")));
    assert!(!profile.admits(&written("cmn", "unknown", "\u{5b78}\u{6821}")));
    assert!(!profile.admits(&written("jpn", "standard", "\u{5b66}\u{6821}")));
}

#[test]
fn malformed_form_order_or_normalized_key_fails_read_back() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    let saved = create_sentence(
        &repository,
        &unassessed(vec![written("eng", "standard", "Exact")]),
        None,
    );
    assert_eq!(saved.id, "1");
    connection
        .execute(
            "UPDATE sentence_forms SET normalized_text = 'wrong' WHERE sentence_id = 1",
            Parameters::None,
        )
        .unwrap();
    assert!(
        repository
            .query(SentenceBankQuery::GetSentence {
                id: saved.id.clone()
            })
            .is_err()
    );
    connection
        .execute(
            "UPDATE sentence_forms SET normalized_text = text, position = 9 WHERE sentence_id = 1",
            Parameters::None,
        )
        .unwrap();
    assert!(
        repository
            .query(SentenceBankQuery::GetSentence { id: saved.id })
            .is_err()
    );
}

#[test]
fn generic_assessment_preserves_alternate_occurrences_notations_translations_and_provenance() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    let mut input = unassessed(vec![written("eng", "standard", "Hi \u{20000} Hi"), written("eng", "standard", "Hi Hi")]);
    let mut value = serde_json::to_value(sentence("1").assessment.unwrap()).unwrap();
    value["explanation"] = serde_json::json!({"language_code":"fra","text":"Salutation"});
    value["acceptability"] = serde_json::Value::Null;
    value["provenance"] = serde_json::json!({"provider":"http://fixture-provider/v1","model":"fixture-model"});
    value["analysis"]["pronunciations"] = serde_json::json!([
        {"form_position":1,"transcription":{"notation_code":"ipa","variety_code":null,"text":"ha\u{26a}"}},
        {"form_position":0,"transcription":{"notation_code":"ipa","variety_code":"standard","text":"ha\u{26a}"}}
    ]);
    value["analysis"]["translations"] = serde_json::json!([
        {"language_code":"fra","kind":"natural","text":"Bonjour"},
        {"language_code":"jpn","kind":"literal","text":"\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}"}
    ]);
    value["analysis"]["proficiency"] = serde_json::json!([]);
    value["analysis"]["vocabulary"] = serde_json::json!([
        {"form_position":1,"surface_text":"Hi","span":{"start":0,"end":2},"meaning":null,"pronunciation":null,"lexical_reference":null},
        {"form_position":1,"surface_text":"Hi","span":{"start":3,"end":5},"meaning":null,"pronunciation":null,"lexical_reference":{"target":{"entry_id":17,"sense_id":18},"dictionary_sha256":"a".repeat(64)}},
        {"form_position":0,"surface_text":"\u{20000}","span":{"start":3,"end":4},"meaning":{"language_code":"fra","text":"Exemple"},"pronunciation":null,"lexical_reference":null}
    ]);
    value["analysis"]["grammar"] = serde_json::json!([
        {"form_position":1,"pattern":"repetition","explanation":{"language_code":"fra","text":"Deux occurrences"},"example_fragment":"Hi Hi","span":{"start":0,"end":5}},
        {"form_position":1,"pattern":"greeting","explanation":{"language_code":"fra","text":"Salutation"},"example_fragment":"Hi","span":{"start":3,"end":5}}
    ]);
    input.assessment = Some(serde_json::from_value(value).unwrap());
    let saved = create_sentence(&repository, &input, None);
    assert_eq!(saved.assessment, input.assessment);
    assert_eq!(get_sentence(&repository, &saved.id), vec![saved.clone()]);
    let mut stale = saved.clone(); stale.revision = "2".into();
    assert!(repository.mutate(SentenceBankMutation::ReplaceSentence { sentence: Box::new(stale), expected_revision: "1".into() }).is_err());
    repository.mutate(SentenceBankMutation::DeleteSentence { id: saved.id.clone(), expected_revision: "1".into() }).unwrap();
    assert!(get_sentence(&repository, &saved.id).is_empty());
}

#[test]
fn proficiency_supports_multiple_canonical_frameworks_without_independent_difficulty_labels() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    let mut input = sentence("1");
    input.assessment.as_mut().unwrap().analysis.proficiency.push(ProficiencyAssessment { framework_code: "hsk2".parse().unwrap(), level_code: "2".parse().unwrap() });
    let saved = create_sentence(&repository, &input, None);
    assert_eq!(saved.assessment, input.assessment);
}

#[test]
fn canonical_occurrence_resolution_is_batched_scope_checked_and_never_picks_an_ambiguous_entry() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let session = DatabaseSession::new(&connection);
    session.execute_batch("dictionary", SCHEMA_SQL).unwrap();
    for sql in [
        "INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (17,'school','school','school','school','word','pending',0,6),(21,'ambiguous','ambiguous','a','a','word','pending',0,9),(22,'ambiguous','ambiguous','b','b','word','pending',0,9)",
        "INSERT INTO lexical_senses (id,entry_id,sense_order) VALUES (18,17,1),(31,21,1),(32,22,1)",
        "INSERT INTO lexical_metadata VALUES (2,4,repeat('a',64),repeat('b',64),22,32,0,repeat('c',64))",
        "INSERT INTO word_search_keys VALUES (17,0,'school','school','school','school','school'),(17,1,'variant','variant','school','school','school'),(21,0,'ambiguous','ambiguous','a','a','a'),(22,0,'ambiguous','ambiguous','b','b','b')",
    ] { session.execute(sql).unwrap(); }
    let mut analysis = sentence("1").assessment.unwrap().analysis;
    analysis.vocabulary[0].surface_text = "variant".into();
    analysis.vocabulary[1].surface_text = "ambiguous".into();
    analysis.vocabulary[2].surface_text = "school".into();
    let plan = occurrence_references(&analysis);
    let owned = owned_parameters(&plan.parameters).unwrap(); let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
    let rows: Vec<ResolvedOccurrenceReference> = session.read_rows(&plan.sql, QueryParameters::new(&borrowed), None).unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows { row.apply(&mut analysis).unwrap(); }
    assert!(analysis.vocabulary[1].lexical_reference.is_none());
    let references = analysis.vocabulary.iter().filter_map(|item| item.lexical_reference.as_ref()).collect::<Vec<_>>();
    assert!(references.iter().all(|item| item.target.entry_id.get() == 17 && item.target.sense_id.map(|id| id.get()) == Some(18)));
    let check = lexical_reference_check(&references);
    let read_check = |plan: &SqlStatement| {
        let owned = owned_parameters(&plan.parameters).unwrap(); let borrowed = owned.iter().map(|value| value.as_ref()).collect::<Vec<_>>();
        let rows: Vec<serde_json::Value> = session.read_rows(&plan.sql, QueryParameters::new(&borrowed), None).unwrap();
        rows[0]["valid"].as_bool().unwrap()
    };
    assert!(read_check(&check));
    let mut wrong = references[0].clone(); wrong.dictionary_sha256 = "f".repeat(64);
    assert!(!read_check(&lexical_reference_check(&[&wrong])));
    wrong = references[0].clone(); wrong.target.sense_id = Some(SenseId::new(31).unwrap());
    assert!(!read_check(&lexical_reference_check(&[&wrong])));
}
