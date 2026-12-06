use super::*;
use crate::native::{Environment, Parameters, StorageLocation, learning::NativeLearningRepository};
use crate::sentence_bank::{
    SentenceBankMutation, SentenceBankQuery, SentenceBankResponse, SentenceRecord,
    SentenceSetRecord, SetTarget,
};
use zipeek_core::material::{
    Acceptability, GrammarObservation, SentenceAnalysis, SentenceOrigin, VocabularyObservation,
};

const FIRST: &str = "00000000000000000000000000000001";
const SECOND: &str = "00000000000000000000000000000002";
const TRAVEL: &str = "00000000000000000000000000000003";
const DAILY: &str = "00000000000000000000000000000004";
const MISSING: &str = "00000000000000000000000000000005";

fn sentence(id: &str) -> SentenceRecord {
    SentenceRecord {
        id: id.into(),
        revision: "1".into(),
        origin: SentenceOrigin::Manual,
        hanzi: "我去学校。".into(),
        intended_meaning: Some("I go to school.".into()),
        acceptability: Acceptability::Natural,
        explanation: "Natural statement.".into(),
        pinyin: "Wǒ qù xuéxiào.".into(),
        analysis: SentenceAnalysis {
            translation: "I go to school.".into(),
            alternatives: vec!["I am going to school.".into()],
            features: vec!["Subject–verb–object".into()],
            nuance: vec!["The tense is determined by context.".into()],
            difficulty: "beginner".into(),
            estimated_hsk: Some(1),
            rationale: "Basic verb phrase.".into(),
            vocabulary: vec![
                VocabularyObservation {
                    hanzi: "我".into(),
                    pinyin: "wǒ".into(),
                    meaning: "I".into(),
                },
                VocabularyObservation {
                    hanzi: "去".into(),
                    pinyin: "qù".into(),
                    meaning: "go".into(),
                },
                VocabularyObservation {
                    hanzi: "学校".into(),
                    pinyin: "xuéxiào".into(),
                    meaning: "school".into(),
                },
            ],
            grammar: vec![GrammarObservation {
                pattern: "去 + destination".into(),
                explanation: "The verb precedes the destination.".into(),
                example_fragment: "去学校".into(),
            }],
            notes: vec!["Use context to determine the intended tense.".into()],
        },
    }
}

fn other_sentence() -> SentenceRecord {
    let mut record = sentence(SECOND);
    record.hanzi = "我上学。".into();
    record.pinyin = "Wǒ shàngxué.".into();
    record.analysis.vocabulary.truncate(1);
    record.analysis.vocabulary.push(VocabularyObservation {
        hanzi: "上学".into(),
        pinyin: "shàngxué".into(),
        meaning: "go to school".into(),
    });
    record.analysis.grammar.clear();
    record
}

fn set(id: &str, name: &str, members: Vec<String>) -> SentenceSetRecord {
    SentenceSetRecord {
        id: id.into(),
        revision: "1".into(),
        name: name.into(),
        members,
    }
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

#[test]
fn sentence_bank_round_trip_membership_revisions_and_history_independence() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let history = NativeLearningRepository::new(&connection);
    history.initialize().unwrap();
    history.initialize().unwrap();
    let repository = NativeSentenceBank::new(&connection);

    let travel = set(TRAVEL, "Travel", Vec::new());
    repository
        .mutate(SentenceBankMutation::CreateSet {
            set: travel.clone(),
        })
        .unwrap();
    let original = sentence(FIRST);
    repository
        .mutate(SentenceBankMutation::InsertSentence {
            sentence: Box::new(original.clone()),
            add_to: Some(SetTarget {
                id: TRAVEL.into(),
                expected_revision: "1".into(),
            }),
        })
        .unwrap();
    assert_eq!(get_sentence(&repository, FIRST), vec![original.clone()]);
    let mut travel = travel;
    travel.members.push(FIRST.into());
    travel.revision = "2".into();
    assert_eq!(get_set(&repository, TRAVEL), vec![travel.clone()]);

    let second = other_sentence();
    assert!(
        repository
            .mutate(SentenceBankMutation::InsertSentence {
                sentence: Box::new(second.clone()),
                add_to: Some(SetTarget {
                    id: TRAVEL.into(),
                    expected_revision: "1".into()
                }),
            })
            .is_err()
    );
    assert!(get_sentence(&repository, SECOND).is_empty());
    repository
        .mutate(SentenceBankMutation::InsertSentence {
            sentence: Box::new(second.clone()),
            add_to: Some(SetTarget {
                id: TRAVEL.into(),
                expected_revision: "2".into(),
            }),
        })
        .unwrap();
    travel.members.push(SECOND.into());
    travel.revision = "3".into();
    assert_eq!(get_set(&repository, TRAVEL), vec![travel.clone()]);

    let daily = set(DAILY, "Daily", vec![SECOND.into(), FIRST.into()]);
    repository
        .mutate(SentenceBankMutation::CreateSet { set: daily.clone() })
        .unwrap();
    assert_eq!(
        repository
            .query(SentenceBankQuery::ListSetSentences {
                id: DAILY.into(),
                offset: 0,
                limit: 100
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![second.clone(), original.clone()])
    );

    assert_eq!(
        repository
            .query(SentenceBankQuery::PracticeSentences {
                set_id: Some(DAILY.into()),
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![second.clone(), original.clone()])
    );
    let SentenceBankResponse::Sentences(snapshot) = repository
        .query(SentenceBankQuery::PracticeSentences { set_id: None })
        .unwrap()
    else {
        panic!("expected sentence snapshot");
    };
    assert_eq!(snapshot.len(), 2);
    assert!(snapshot.contains(&original));
    assert!(snapshot.contains(&second));

    let mut duplicate = original.clone();
    duplicate.id = MISSING.into();
    duplicate.hanzi = "我去学校.".into();
    assert!(
        repository
            .mutate(SentenceBankMutation::InsertSentence {
                sentence: Box::new(duplicate),
                add_to: None
            })
            .is_err()
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::FindSentence {
                hanzi: "我去学校.".into()
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![original.clone()])
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::ListSentences {
                search: "xuéxiào".into(),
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
    assert_eq!(get_set(&repository, TRAVEL), vec![travel]);
    repository
        .mutate(SentenceBankMutation::ReplaceSet {
            set: changed.clone(),
            expected_revision: "3".into(),
        })
        .unwrap();
    assert_eq!(get_set(&repository, TRAVEL), vec![changed]);

    let mut revised = original.clone();
    revised.revision = "2".into();
    revised.hanzi = "我去学校！".into();
    revised.pinyin = "Wǒ qù xuéxiào!".into();
    repository
        .mutate(SentenceBankMutation::ReplaceSentence {
            sentence: Box::new(revised.clone()),
            expected_revision: "1".into(),
        })
        .unwrap();
    assert_eq!(get_sentence(&repository, FIRST), vec![revised.clone()]);
    assert!(
        repository
            .mutate(SentenceBankMutation::ReplaceSentence {
                sentence: Box::new(revised.clone()),
                expected_revision: "1".into()
            })
            .is_err()
    );

    history.erase_progress().unwrap();
    history.erase().unwrap();
    assert_eq!(get_sentence(&repository, FIRST), vec![revised.clone()]);
    assert_eq!(get_set(&repository, DAILY), vec![daily.clone()]);

    repository
        .mutate(SentenceBankMutation::DeleteSet {
            id: TRAVEL.into(),
            expected_revision: "4".into(),
        })
        .unwrap();
    assert!(get_set(&repository, TRAVEL).is_empty());
    assert_eq!(get_sentence(&repository, SECOND), vec![second]);
    repository
        .mutate(SentenceBankMutation::DeleteSentence {
            id: FIRST.into(),
            expected_revision: "2".into(),
        })
        .unwrap();
    assert!(get_sentence(&repository, FIRST).is_empty());
    let mut daily = daily;
    daily.revision = "2".into();
    daily.members.retain(|id| id != FIRST);
    assert_eq!(get_set(&repository, DAILY), vec![daily]);
}

#[test]
fn failure_after_sentence_insert_rolls_back_the_entire_mutation() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    repository.initialize().unwrap();
    let original = sentence(FIRST);
    repository
        .mutate(SentenceBankMutation::InsertSentence {
            sentence: Box::new(original.clone()),
            add_to: None,
        })
        .unwrap();
    connection
        .execute(
            "CREATE UNIQUE INDEX test_unique_translation ON sentence_analyses(translation)",
            Parameters::None,
        )
        .unwrap();
    assert!(
        repository
            .mutate(SentenceBankMutation::InsertSentence {
                sentence: Box::new(other_sentence()),
                add_to: None
            })
            .is_err()
    );
    assert!(get_sentence(&repository, SECOND).is_empty());
    assert_eq!(get_sentence(&repository, FIRST), vec![original]);
}

#[test]
fn malformed_analysis_never_produces_a_write_plan() {
    let mut record = sentence(FIRST);
    record.analysis.vocabulary[0].hanzi = "苹果".into();
    assert!(
        SentenceBankMutation::InsertSentence {
            sentence: Box::new(record),
            add_to: None
        }
        .plan()
        .is_err()
    );
    let duplicate_members = set(TRAVEL, "Travel", vec![FIRST.into(), FIRST.into()]);
    assert!(
        SentenceBankMutation::CreateSet {
            set: duplicate_members
        }
        .plan()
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
    let original = sentence(FIRST);
    repository
        .mutate(SentenceBankMutation::InsertSentence {
            sentence: Box::new(original.clone()),
            add_to: None,
        })
        .unwrap();
    repository
        .mutate(SentenceBankMutation::CreateSet {
            set: set(TRAVEL, "Travel", Vec::new()),
        })
        .unwrap();
    let mut stale = original.clone();
    stale.revision = "2".into();
    let target = SetTarget {
        id: TRAVEL.into(),
        expected_revision: "1".into(),
    };
    assert!(
        repository
            .mutate(SentenceBankMutation::AttachSentence {
                sentence: Box::new(stale),
                target: target.clone(),
            })
            .is_err()
    );
    let attach = SentenceBankMutation::AttachSentence {
        sentence: Box::new(original.clone()),
        target,
    };
    repository.mutate(attach.clone()).unwrap();
    assert!(repository.mutate(attach).is_err());
    assert_eq!(get_sentence(&repository, FIRST), vec![original.clone()]);
    let saved = get_set(&repository, TRAVEL);
    assert_eq!(saved[0].members, vec![FIRST.to_owned()]);
    assert_eq!(saved[0].revision, "2");
    assert!(
        repository
            .mutate(SentenceBankMutation::AttachSentence {
                sentence: Box::new(original),
                target: SetTarget {
                    id: TRAVEL.into(),
                    expected_revision: "2".into()
                },
            })
            .is_err()
    );
    assert_eq!(get_set(&repository, TRAVEL), saved);
}
