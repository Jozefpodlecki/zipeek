use std::{collections::BTreeSet, path::Path};

use serde_json::json;
use zipeek_data_protocol::{Dictionary, LexicalEntryId, SenseId};

use crate::{
    error::CompilerError,
    lookup::{SourceIndex, cedict},
};

use super::{
    ClassifierError, check_sources, csv_io,
    links::{Lexicon, Selection, apply, index_rows},
    review::{Decision, Origin, REVIEW_HEADERS, ReviewIssue, ReviewRow, validate},
    source::Catalogue,
};

fn fixture() -> Dictionary {
    let mut dictionary: Dictionary =
        serde_json::from_str(include_str!("../../data/metadata.json")).unwrap();
    dictionary.entries = serde_json::from_value(json!([
        {
            "id":1,"simplified":"书","traditional":"書","pinyin":"shu1","kind":"word","review_status":"pending",
            "sources":[{"snapshot_id":1,"record_id":7}],
            "forms":[{"kind":"variant","simplified":"书册","traditional":"書冊","pinyin":"shu1 ce4","sense_ids":[1],"sources":[{"snapshot_id":1,"record_id":8}]}],
            "senses":[{"id":1,"glosses":["book"],"parts_of_speech":["noun"]},{"id":2,"glosses":["to write"],"parts_of_speech":["verb"]}]
        },
        {
            "id":2,"simplified":"本","traditional":"本","pinyin":"ben3","kind":"word","review_status":"pending",
            "senses":[{"id":3,"glosses":["classifier for bound volumes"],"parts_of_speech":["classifier"]},{"id":4,"glosses":["root"],"parts_of_speech":["noun"]}]
        }
    ])).unwrap();
    dictionary
}

fn sources() -> Catalogue {
    Catalogue::build(&[
        cedict("書 书 [shu1] /book (CL:本[ben3])/to write/", 7).unwrap(),
        cedict("書冊 书册 [shu1 ce4] /book (CL:本[ben3])/", 8).unwrap(),
    ])
    .unwrap()
}

fn selection(entry: u32, sense: u32) -> Selection {
    Selection {
        entry_id: LexicalEntryId::new(entry).unwrap(),
        sense_id: SenseId::new(sense).unwrap(),
    }
}

#[test]
fn review_requires_explicit_senses_and_does_not_accept_ambiguous_rows() {
    let mut dictionary = fixture();
    let catalogue = sources();
    let lexicon = Lexicon::new(&dictionary);
    let mut row = ReviewRow::from_source(&catalogue.associations[0], &lexicon);
    assert_eq!(row.decision, Decision::Pending);
    assert_eq!(row.noun_candidates, "1:1;1:2");
    assert_eq!(row.classifier_candidates, "2:3");
    assert_eq!(row.noun_sense_id, None);
    assert!(
        validate(&[row.clone()], &catalogue.associations, &lexicon)
            .unwrap()
            .selections
            .is_empty()
    );
    row.decision = Decision::Accepted;
    assert!(matches!(
        validate(&[row.clone()], &catalogue.associations, &lexicon),
        Err(CompilerError::Classifier(ClassifierError::ReviewRow {
            source: ReviewIssue::MissingSelection,
            ..
        }))
    ));
    row.noun_entry_id = Some(selection(1, 1).entry_id);
    row.noun_sense_id = Some(selection(1, 1).sense_id);
    row.classifier_sense_id = Some(selection(2, 4).sense_id);
    assert!(matches!(
        validate(&[row.clone()], &catalogue.associations, &lexicon),
        Err(CompilerError::Classifier(ClassifierError::ReviewRow {
            source: ReviewIssue::ClassifierSelection,
            ..
        }))
    ));
    row.classifier_sense_id = Some(selection(2, 3).sense_id);
    let reviewed = validate(&[row], &catalogue.associations, &lexicon).unwrap();
    assert_eq!(
        reviewed.selections,
        BTreeSet::from([(selection(1, 1), selection(2, 3))])
    );
    assert_eq!(apply(&mut dictionary, &reviewed.selections), 1);
    assert_eq!(apply(&mut dictionary, &reviewed.selections), 0);
    assert!(dictionary.entries[0].senses[1].classifiers.is_empty());
    assert_eq!(index_rows(&dictionary).unwrap().len(), 1);
}

#[test]
fn variants_respect_sense_scope_and_source_evidence_cannot_be_relabelled() {
    let dictionary = fixture();
    let catalogue = sources();
    let lexicon = Lexicon::new(&dictionary);
    let mut row = ReviewRow::from_source(&catalogue.associations[1], &lexicon);
    assert_eq!(row.noun_candidates, "1:1");
    row.decision = Decision::Accepted;
    assert_eq!(
        validate(&[row.clone()], &catalogue.associations, &lexicon)
            .unwrap()
            .accepted,
        1
    );
    let mut wrong_sense = row.clone();
    wrong_sense.noun_sense_id = Some(selection(1, 2).sense_id);
    assert!(matches!(
        validate(&[wrong_sense], &catalogue.associations, &lexicon),
        Err(CompilerError::Classifier(ClassifierError::ReviewRow {
            source: ReviewIssue::NounSelection,
            ..
        }))
    ));
    let mut altered = row.clone();
    altered.annotation = "件[jian4]".into();
    assert!(matches!(
        validate(&[altered], &catalogue.associations, &lexicon),
        Err(CompilerError::Classifier(ClassifierError::ReviewRow {
            source: ReviewIssue::ChangedAnnotation,
            ..
        }))
    ));
    let mut editorial = row.clone();
    editorial.origin = Origin::Editorial;
    assert!(matches!(
        validate(&[editorial], &catalogue.associations, &lexicon),
        Err(CompilerError::Classifier(ClassifierError::ReviewRow {
            source: ReviewIssue::ForeignCoordinates,
            ..
        }))
    ));
    assert!(matches!(
        validate(&[row.clone(), row], &catalogue.associations, &lexicon),
        Err(CompilerError::Classifier(ClassifierError::ReviewRow {
            source: ReviewIssue::Duplicate,
            ..
        }))
    ));
}

#[test]
fn review_csv_preserves_empty_optional_ids_and_quoted_glosses() {
    let dictionary = fixture();
    let catalogue = sources();
    let lexicon = Lexicon::new(&dictionary);
    let row = ReviewRow::from_source(&catalogue.associations[0], &lexicon);
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(Vec::new());
    writer.write_record(REVIEW_HEADERS).unwrap();
    writer.serialize(&row).unwrap();
    let bytes = writer.into_inner().unwrap();
    let decoded: Vec<ReviewRow> =
        csv_io::read(Path::new("review.csv"), REVIEW_HEADERS, &bytes).unwrap();
    assert_eq!(decoded, [row]);
}

#[test]
fn tracked_catalogue_rejects_the_replaced_source_snapshot() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = SourceIndex::load(&root.join("data"), &root.join("../zipeek-db-gen/data")).unwrap();
    assert!(check_sources(&index, &root.join("data/classifiers")).is_err());
}
