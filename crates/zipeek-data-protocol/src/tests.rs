use prost::Message;

use crate::*;

fn fixture() -> Dictionary {
    let source = SourceReference {
        snapshot_id: SourceSnapshotId::new(1).unwrap(),
        record_id: SourceRecordId::new(1).unwrap(),
        original_text: None,
    };
    Dictionary {
        schema_version: SCHEMA_VERSION,
        taxonomy_version: 4,
        categories: vec![CategoryDefinition {
            id: CategoryId::new(1).unwrap(),
            slug: "fixture".into(),
            label: "Fixture".into(),
            parent_id: None,
            description: "Test category".into(),
            retired: false,
        }],
        entries: vec![LexicalEntry {
            id: LexicalEntryId::new(1).unwrap(),
            simplified: "在".into(),
            traditional: "在".into(),
            pinyin: "zai4".into(),
            kind: EntryKind::Word,
            expression_subtype: None,
            forms: vec![],
            hsk: Some(HskMembership {
                hsk2: Some(Hsk2Band::One),
                hsk3: Some(Hsk3Band::One),
            }),
            senses: vec![LexicalSense {
                id: SenseId::new(1).unwrap(),
                glosses: vec!["at".into()],
                definition: None,
                definition_zh: None,
                parts_of_speech: vec![GrammaticalClass::Preposition],
                category_ids: vec![],
                qualifiers: vec![],
                regions: vec![],
                classifiers: vec![],
                grammar: vec![GrammarLink {
                    pattern_id: GrammarPatternId::new(9),
                    role: GrammarRole::Preposition,
                    note: None,
                }],
                relations: vec![],
                examples: vec![],
                sources: vec![],
                usage_note: None,
            }],
            literal_gloss: None,
            origin: None,
            story: None,
            sources: vec![source],
            review_status: ReviewStatus::Pending,
            relations: vec![],
            frequency_rank: None,
        }],
        retired_entry_ids: vec![],
        retired_sense_ids: vec![],
        grammar_catalogue_sha256: "b".repeat(64),
        grammar_pattern_ids: vec![GrammarPatternId::new(0), GrammarPatternId::new(9)],
        category_catalogue_sha256: "c".repeat(64),
        entry_id_high_water: 1,
        sense_id_high_water: 1,
        omissions: vec![],
        source_snapshots: vec![SourceSnapshot {
            id: SourceSnapshotId::new(1).unwrap(),
            kind: SourceKind::CcCedict,
            filename: "fixture.u8".into(),
            sha256: "a".repeat(64),
            attribution: "Test fixture".into(),
            license: "Test fixture".into(),
            upstream_reference: None,
            record_count: 2,
            license_status: SourceLicenseStatus::Approved,
        }],
    }
}

#[test]
fn validated_grammar_link_and_zero_pattern_identity() {
    let mut dictionary = fixture();
    assert_eq!(validate_dictionary(&dictionary), Ok(()));
    dictionary.entries[0].senses[0].grammar[0].pattern_id = GrammarPatternId::new(0);
    assert_eq!(validate_dictionary(&dictionary), Ok(()));
    assert!(LexicalEntryId::new(0).is_err());
}

#[test]
fn missing_grammar_pattern_is_rejected() {
    let mut dictionary = fixture();
    dictionary.grammar_pattern_ids.retain(|id| id.get() == 0);
    assert_eq!(
        validate_dictionary(&dictionary),
        Err(ValidationError::UnknownGrammarPattern(
            GrammarPatternId::new(9)
        ))
    );
}

#[test]
fn retired_identity_cannot_be_reused() {
    let mut dictionary = fixture();
    dictionary.retired_sense_ids.push(SenseId::new(1).unwrap());
    assert_eq!(
        validate_dictionary(&dictionary),
        Err(ValidationError::DuplicateId("sense", 1))
    );
}

#[test]
fn reference_must_resolve_to_the_correct_entry_and_sense() {
    let mut dictionary = fixture();
    dictionary.entries[0].senses[0]
        .classifiers
        .push(LexicalReference {
            entry_id: LexicalEntryId::new(1).unwrap(),
            sense_id: Some(SenseId::new(2).unwrap()),
        });
    assert_eq!(
        validate_dictionary(&dictionary),
        Err(ValidationError::UnknownSense {
            entry: LexicalEntryId::new(1).unwrap(),
            sense: SenseId::new(2).unwrap(),
        })
    );
}

#[test]
fn retired_categories_and_cycles_are_rejected() {
    let mut dictionary = fixture();
    let id = CategoryId::new(1).unwrap();
    dictionary.categories[0].retired = true;
    dictionary.entries[0].senses[0].category_ids.push(id);
    assert_eq!(
        validate_dictionary(&dictionary),
        Err(ValidationError::RetiredCategory(id))
    );
    dictionary.categories[0].retired = false;
    dictionary.categories[0].parent_id = Some(id);
    assert_eq!(
        validate_dictionary(&dictionary),
        Err(ValidationError::CategoryCycle(id))
    );
}

#[test]
fn unknown_source_is_rejected() {
    let mut dictionary = fixture();
    dictionary.source_snapshots.clear();
    assert_eq!(
        validate_dictionary(&dictionary),
        Err(ValidationError::UnknownSource(
            SourceSnapshotId::new(1).unwrap()
        ))
    );
}

#[test]
fn canonical_wire_round_trip_preserves_optional_and_repeated_fields() {
    let mut dictionary = fixture();
    let entry = &mut dictionary.entries[0];
    entry.kind = EntryKind::Idiom;
    entry.expression_subtype = Some(ExpressionSubtype::Guanyongyu);
    entry.origin = Some("Synthetic test origin".into());
    entry.story = Some("Synthetic test story".into());
    entry.literal_gloss = Some("Synthetic test literal".into());
    entry.frequency_rank = Some(1);
    entry.review_status = ReviewStatus::Reviewed;
    entry.forms.push(LexicalForm {
        kind: FormKind::AlternativeReading,
        simplified: "在".into(),
        traditional: "在".into(),
        pinyin: "zai4".into(),
        sense_ids: vec![SenseId::new(1).unwrap()],
        sources: entry.sources.clone(),
        hsk: Some(HskMembership {
            hsk2: None,
            hsk3: Some(Hsk3Band::SevenToNine),
        }),
    });
    let target = LexicalReference {
        entry_id: entry.id,
        sense_id: Some(entry.senses[0].id),
    };
    entry.relations.push(LexicalRelation {
        kind: RelationKind::SeeAlso,
        target: target.clone(),
    });
    let sense = &mut entry.senses[0];
    sense.definition = Some("Synthetic test definition".into());
    sense.definition_zh = Some("测试释义".into());
    sense.category_ids.push(CategoryId::new(1).unwrap());
    sense.qualifiers.push(UsageQualifier::Figurative);
    sense.regions.push("Taiwan".into());
    sense.classifiers.push(target.clone());
    sense.relations.push(LexicalRelation {
        kind: RelationKind::RelatedTerm,
        target,
    });
    sense.grammar[0].pattern_id = GrammarPatternId::new(0);
    sense.grammar[0].note = Some("Synthetic note".into());
    sense.examples.push(UsageExample {
        chinese: "测试".into(),
        english: Some("test".into()),
        pinyin: Some("ce4 shi4".into()),
        sources: entry.sources.clone(),
    });
    sense.sources.push(SourceReference {
        snapshot_id: SourceSnapshotId::new(1).unwrap(),
        record_id: SourceRecordId::new(1).unwrap(),
        original_text: Some("Synthetic original text".into()),
    });
    sense.usage_note = Some("Synthetic usage note".into());
    dictionary.omissions.push(SourceOmission {
        snapshot_id: SourceSnapshotId::new(1).unwrap(),
        record_id: SourceRecordId::new(2).unwrap(),
        reason: "Synthetic omitted record".into(),
    });
    dictionary
        .retired_entry_ids
        .push(LexicalEntryId::new(2).unwrap());
    dictionary.retired_sense_ids.push(SenseId::new(2).unwrap());
    dictionary.entry_id_high_water = 2;
    dictionary.sense_id_high_water = 2;
    let bytes = encode_dictionary(dictionary.clone()).unwrap();
    let decoded = decode_dictionary(&bytes).unwrap();
    assert_eq!(decoded, dictionary);
    assert_eq!(encode_dictionary(decoded).unwrap(), bytes);
}

#[test]
fn missing_required_grammar_id_and_unknown_enum_are_rejected() {
    let bytes = encode_dictionary(fixture()).unwrap();
    let mut wire = crate::wire::Dictionary::decode(bytes.as_slice()).unwrap();
    wire.entries[0].senses[0].grammar[0].pattern_id = None;
    assert!(matches!(
        decode_dictionary(&wire.encode_to_vec()),
        Err(CodecError::MissingField("GrammarLink.pattern_id"))
    ));
    wire.entries[0].senses[0].grammar[0].pattern_id = Some(0);
    wire.entries[0].kind = 0;
    assert!(matches!(
        decode_dictionary(&wire.encode_to_vec()),
        Err(CodecError::EnumValue {
            kind: "EntryKind",
            value: 0
        })
    ));
}

#[test]
fn unknown_wire_fields_are_not_silently_discarded() {
    let mut bytes = encode_dictionary(fixture()).unwrap();
    bytes.extend_from_slice(&[0xa0, 0x06, 0x01]);
    assert!(matches!(
        decode_dictionary(&bytes),
        Err(CodecError::Noncanonical)
    ));
}

#[test]
fn coverage_counts_reviewed_pending_and_explicit_omissions() {
    let mut dictionary = fixture();
    let source = SourceSnapshotId::new(1).unwrap();
    let record = SourceRecordId::new(2).unwrap();
    let audit = audit_coverage(&dictionary).unwrap();
    assert_eq!(audit.sources[0].pending, 1);
    assert_eq!(audit.sources[0].remaining, 1);
    assert_eq!(
        audit.sources[0].first_pending_record_id,
        Some(SourceRecordId::new(1).unwrap())
    );
    assert_eq!(audit.sources[0].first_unaccounted_record_id, Some(record));
    assert!(!audit.is_publishable());
    dictionary.entries[0].review_status = ReviewStatus::Reviewed;
    dictionary.omissions.push(SourceOmission {
        snapshot_id: source,
        record_id: record,
        reason: "Reviewed omission".into(),
    });
    assert!(audit_coverage(&dictionary).unwrap().is_publishable());
    dictionary.source_snapshots[0].license_status = SourceLicenseStatus::Unverified;
    let audit = audit_coverage(&dictionary).unwrap();
    assert!(audit.is_complete());
    assert!(!audit.is_publishable());
    dictionary.omissions[0].record_id = SourceRecordId::new(1).unwrap();
    assert!(matches!(
        validate_dictionary(&dictionary),
        Err(ValidationError::OmittedSourceReferenced { .. })
    ));
}

#[test]
fn source_record_bounds_and_allocated_id_gaps_are_rejected() {
    let mut dictionary = fixture();
    dictionary.entries[0].sources[0].record_id = SourceRecordId::new(3).unwrap();
    assert!(matches!(
        validate_dictionary(&dictionary),
        Err(ValidationError::InvalidSourceRecord { .. })
    ));
    dictionary.entries[0].sources[0].record_id = SourceRecordId::new(1).unwrap();
    dictionary.entry_id_high_water = 2;
    assert!(matches!(
        validate_dictionary(&dictionary),
        Err(ValidationError::IdentityLedger { kind: "entry", .. })
    ));
}
