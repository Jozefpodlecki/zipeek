use crate::SCHEMA_VERSION;
use crate::ValidationError;
use crate::validate_dictionary;
use prost::Message;
use thiserror::Error;

use crate::{
    EntryExampleSentence, ExampleSentence, ModelProvenance, SentenceSourceKind, identity, model,
    wire,
};

#[derive(Debug, Error)]
pub enum CodecError {
    #[error("invalid Protobuf: {0}")]
    Decode(#[from] prost::DecodeError),
    #[error("unsupported dictionary schema version {0}")]
    SchemaVersion(u32),
    #[error("invalid {kind} value {value}")]
    EnumValue { kind: &'static str, value: i32 },
    #[error("missing required Protobuf field {0}")]
    MissingField(&'static str),
    #[error("invalid positive identifier: {0}")]
    Identity(#[from] identity::IdentityError),
    #[error("invalid difficulty wire value: {0}")]
    Difficulty(&'static str),
    #[error("Protobuf contains unknown fields or noncanonical wire encoding")]
    Noncanonical,
    #[error(transparent)]
    Validation(#[from] ValidationError),
}

pub fn encode_dictionary(mut dictionary: model::Dictionary) -> Result<Vec<u8>, CodecError> {
    validate_dictionary(&dictionary)?;
    dictionary.canonicalize();
    Ok(wire::Dictionary::from(dictionary).encode_to_vec())
}

pub fn decode_dictionary(bytes: &[u8]) -> Result<model::Dictionary, CodecError> {
    let wire = wire::Dictionary::decode(bytes)?;
    if wire.schema_version != SCHEMA_VERSION {
        return Err(CodecError::SchemaVersion(wire.schema_version));
    }
    if wire.encode_to_vec() != bytes {
        return Err(CodecError::Noncanonical);
    }
    let dictionary: model::Dictionary = wire.try_into()?;
    validate_dictionary(&dictionary)?;
    if !dictionary.is_canonical_order() {
        return Err(CodecError::Noncanonical);
    }
    Ok(dictionary)
}

macro_rules! enum_conversion {
    ($name:ident { $($variant:ident = $value:literal),+ $(,)? }) => {
        impl From<model::$name> for i32 {
            fn from(value: model::$name) -> Self {
                value as Self
            }
        }

        impl TryFrom<i32> for model::$name {
            type Error = CodecError;

            fn try_from(value: i32) -> Result<Self, Self::Error> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    _ => Err(CodecError::EnumValue { kind: stringify!($name), value }),
                }
            }
        }
    };
}

enum_conversion!(EntryKind {
    Word = 1,
    Term = 2,
    Idiom = 3,
    Proverb = 4,
    Saying = 5,
    FixedPhrase = 6,
    NamedEntity = 7,
    InterjectionExpression = 8,
    Symbol = 9,
    Morpheme = 10,
});

enum_conversion!(ExpressionSubtype {
    Chengyu = 1,
    Yanyu = 2,
    Xiehouyu = 3,
    Guanyongyu = 4,
    Suyu = 5,
});

enum_conversion!(FormKind {
    Abbreviation = 1,
    Variant = 2,
    AlternativeReading = 3,
    FullForm = 4,
});

enum_conversion!(GrammaticalClass {
    Noun = 1,
    ProperNoun = 2,
    Verb = 3,
    Adjective = 4,
    Adverb = 5,
    Pronoun = 6,
    Numeral = 7,
    Classifier = 8,
    Preposition = 9,
    Conjunction = 10,
    Particle = 11,
    Auxiliary = 12,
    Interjection = 13,
    Onomatopoeia = 14,
    Localizer = 15,
    TimeWord = 16,
});

enum_conversion!(UsageQualifier {
    Literal = 1,
    Figurative = 2,
    Literary = 3,
    Formal = 4,
    Colloquial = 5,
    Slang = 6,
    InternetSlang = 7,
    Vulgar = 8,
    Humorous = 9,
    Euphemistic = 10,
    Derogatory = 11,
    Archaic = 12,
    Obsolete = 13,
    Historical = 14,
    Honorific = 15,
    Humble = 16,
    Polite = 17,
    Dialectal = 18,
    Loanword = 19,
    Transliteration = 20,
    BoundForm = 21,
    Prefix = 22,
    Suffix = 23,
});

enum_conversion!(GrammarRole {
    Predicate = 1,
    Preposition = 2,
    AspectMarker = 3,
    Particle = 4,
    Auxiliary = 5,
    Conjunction = 6,
    FixedComponent = 7,
    SlotFiller = 8,
});

enum_conversion!(RelationKind {
    Synonym = 1,
    Antonym = 2,
    RelatedTerm = 3,
    SeeAlso = 4,
});

enum_conversion!(SourceKind {
    CcCedict = 1,
    Proverbs = 2,
    Idioms = 3,
    Hsk = 5,
});

enum_conversion!(ReviewStatus {
    Pending = 1,
    Reviewed = 2,
});

enum_conversion!(Hsk2Band {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
});

enum_conversion!(Hsk3Band {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    SevenToNine = 7,
});

enum_conversion!(SourceLicenseStatus {
    Unverified = 1,
    Approved = 2,
});

impl From<model::SourceSnapshot> for wire::SourceSnapshot {
    fn from(value: model::SourceSnapshot) -> Self {
        Self {
            id: value.id.get(),
            kind: value.kind.into(),
            filename: value.filename,
            sha256: value.sha256,
            attribution: value.attribution,
            license: value.license,
            upstream_reference: value.upstream_reference,
            record_count: value.record_count,
            license_status: value.license_status.into(),
        }
    }
}

impl TryFrom<wire::SourceSnapshot> for model::SourceSnapshot {
    type Error = CodecError;

    fn try_from(value: wire::SourceSnapshot) -> Result<Self, Self::Error> {
        Ok(Self {
            id: identity::SourceSnapshotId::new(value.id)?,
            kind: value.kind.try_into()?,
            filename: value.filename,
            sha256: value.sha256,
            attribution: value.attribution,
            license: value.license,
            upstream_reference: value.upstream_reference,
            record_count: value.record_count,
            license_status: value.license_status.try_into()?,
        })
    }
}

impl From<model::SourceReference> for wire::SourceReference {
    fn from(value: model::SourceReference) -> Self {
        Self {
            snapshot_id: value.snapshot_id.get(),
            record_id: value.record_id.get(),
            original_text: value.original_text,
        }
    }
}

impl TryFrom<wire::SourceReference> for model::SourceReference {
    type Error = CodecError;

    fn try_from(value: wire::SourceReference) -> Result<Self, Self::Error> {
        Ok(Self {
            snapshot_id: identity::SourceSnapshotId::new(value.snapshot_id)?,
            record_id: identity::SourceRecordId::new(value.record_id)?,
            original_text: value.original_text,
        })
    }
}

impl From<model::SourceOmission> for wire::SourceOmission {
    fn from(value: model::SourceOmission) -> Self {
        Self {
            snapshot_id: value.snapshot_id.get(),
            record_id: value.record_id.get(),
            reason: value.reason,
        }
    }
}

impl TryFrom<wire::SourceOmission> for model::SourceOmission {
    type Error = CodecError;

    fn try_from(value: wire::SourceOmission) -> Result<Self, Self::Error> {
        Ok(Self {
            snapshot_id: identity::SourceSnapshotId::new(value.snapshot_id)?,
            record_id: identity::SourceRecordId::new(value.record_id)?,
            reason: value.reason,
        })
    }
}

impl From<model::LexicalForm> for wire::LexicalForm {
    fn from(value: model::LexicalForm) -> Self {
        Self {
            kind: value.kind.into(),
            simplified: value.simplified,
            traditional: value.traditional,
            pinyin: value.pinyin,
            sense_ids: value
                .sense_ids
                .into_iter()
                .map(identity::SenseId::get)
                .collect(),
            sources: value.sources.into_iter().map(Into::into).collect(),
            hsk: value.hsk.map(Into::into),
        }
    }
}

impl TryFrom<wire::LexicalForm> for model::LexicalForm {
    type Error = CodecError;

    fn try_from(value: wire::LexicalForm) -> Result<Self, Self::Error> {
        Ok(Self {
            kind: value.kind.try_into()?,
            simplified: value.simplified,
            traditional: value.traditional,
            pinyin: value.pinyin,
            sense_ids: value
                .sense_ids
                .into_iter()
                .map(identity::SenseId::new)
                .collect::<Result<_, _>>()?,
            sources: value
                .sources
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            hsk: value.hsk.map(TryInto::try_into).transpose()?,
        })
    }
}

impl From<model::HskMembership> for wire::HskMembership {
    fn from(value: model::HskMembership) -> Self {
        Self {
            hsk2: value.hsk2.map(i32::from),
            hsk3: value.hsk3.map(i32::from),
        }
    }
}

impl TryFrom<wire::HskMembership> for model::HskMembership {
    type Error = CodecError;

    fn try_from(value: wire::HskMembership) -> Result<Self, Self::Error> {
        Ok(Self {
            hsk2: value.hsk2.map(model::Hsk2Band::try_from).transpose()?,
            hsk3: value.hsk3.map(model::Hsk3Band::try_from).transpose()?,
        })
    }
}

impl From<model::GrammarLink> for wire::GrammarLink {
    fn from(value: model::GrammarLink) -> Self {
        Self {
            pattern_id: Some(value.pattern_id.get()),
            role: value.role.into(),
            note: value.note,
        }
    }
}

impl TryFrom<wire::GrammarLink> for model::GrammarLink {
    type Error = CodecError;

    fn try_from(value: wire::GrammarLink) -> Result<Self, Self::Error> {
        Ok(Self {
            pattern_id: identity::GrammarPatternId::new(
                value
                    .pattern_id
                    .ok_or(CodecError::MissingField("GrammarLink.pattern_id"))?,
            ),
            role: value.role.try_into()?,
            note: value.note,
        })
    }
}

impl From<model::LexicalReference> for wire::LexicalReference {
    fn from(value: model::LexicalReference) -> Self {
        Self {
            entry_id: value.entry_id.get(),
            sense_id: value.sense_id.map(identity::SenseId::get),
        }
    }
}

impl TryFrom<wire::LexicalReference> for model::LexicalReference {
    type Error = CodecError;

    fn try_from(value: wire::LexicalReference) -> Result<Self, Self::Error> {
        Ok(Self {
            entry_id: identity::LexicalEntryId::new(value.entry_id)?,
            sense_id: value.sense_id.map(identity::SenseId::new).transpose()?,
        })
    }
}

impl From<model::LexicalRelation> for wire::LexicalRelation {
    fn from(value: model::LexicalRelation) -> Self {
        Self {
            kind: value.kind.into(),
            target: Some(value.target.into()),
        }
    }
}

impl TryFrom<wire::LexicalRelation> for model::LexicalRelation {
    type Error = CodecError;

    fn try_from(value: wire::LexicalRelation) -> Result<Self, Self::Error> {
        Ok(Self {
            kind: value.kind.try_into()?,
            target: value
                .target
                .ok_or(CodecError::MissingField("LexicalRelation.target"))?
                .try_into()?,
        })
    }
}

impl From<model::UsageExample> for wire::UsageExample {
    fn from(value: model::UsageExample) -> Self {
        Self {
            chinese: value.chinese,
            english: value.english,
            pinyin: value.pinyin,
            sources: value.sources.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<wire::UsageExample> for model::UsageExample {
    type Error = CodecError;

    fn try_from(value: wire::UsageExample) -> Result<Self, Self::Error> {
        Ok(Self {
            chinese: value.chinese,
            english: value.english,
            pinyin: value.pinyin,
            sources: value
                .sources
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl From<model::LexicalSense> for wire::LexicalSense {
    fn from(value: model::LexicalSense) -> Self {
        Self {
            id: value.id.get(),
            glosses: value.glosses,
            definition: value.definition,
            definition_zh: value.definition_zh,
            parts_of_speech: value.parts_of_speech.into_iter().map(i32::from).collect(),
            category_ids: value
                .category_ids
                .into_iter()
                .map(identity::CategoryId::get)
                .collect(),
            qualifiers: value.qualifiers.into_iter().map(i32::from).collect(),
            regions: value.regions,
            classifiers: value.classifiers.into_iter().map(Into::into).collect(),
            grammar: value.grammar.into_iter().map(Into::into).collect(),
            relations: value.relations.into_iter().map(Into::into).collect(),
            sources: value.sources.into_iter().map(Into::into).collect(),
            usage_note: value.usage_note,
        }
    }
}

impl TryFrom<wire::LexicalSense> for model::LexicalSense {
    type Error = CodecError;

    fn try_from(value: wire::LexicalSense) -> Result<Self, Self::Error> {
        Ok(Self {
            id: identity::SenseId::new(value.id)?,
            glosses: value.glosses,
            definition: value.definition,
            definition_zh: value.definition_zh,
            parts_of_speech: value
                .parts_of_speech
                .into_iter()
                .map(model::GrammaticalClass::try_from)
                .collect::<Result<_, _>>()?,
            category_ids: value
                .category_ids
                .into_iter()
                .map(identity::CategoryId::new)
                .collect::<Result<_, _>>()?,
            qualifiers: value
                .qualifiers
                .into_iter()
                .map(model::UsageQualifier::try_from)
                .collect::<Result<_, _>>()?,
            regions: value.regions,
            classifiers: value
                .classifiers
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            grammar: value
                .grammar
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            relations: value
                .relations
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            sources: value
                .sources
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            usage_note: value.usage_note,
        })
    }
}

impl From<model::LexicalEntry> for wire::LexicalEntry {
    fn from(value: model::LexicalEntry) -> Self {
        Self {
            id: value.id.get(),
            simplified: value.simplified,
            traditional: value.traditional,
            pinyin: value.pinyin,
            kind: value.kind.into(),
            expression_subtype: value.expression_subtype.map(i32::from),
            forms: value.forms.into_iter().map(Into::into).collect(),
            hsk: value.hsk.map(Into::into),
            senses: value.senses.into_iter().map(Into::into).collect(),
            literal_gloss: value.literal_gloss,
            origin: value.origin,
            story: value.story,
            sources: value.sources.into_iter().map(Into::into).collect(),
            review_status: value.review_status.into(),
            relations: value.relations.into_iter().map(Into::into).collect(),
            frequency_rank: value.frequency_rank,
        }
    }
}

impl TryFrom<wire::LexicalEntry> for model::LexicalEntry {
    type Error = CodecError;

    fn try_from(value: wire::LexicalEntry) -> Result<Self, Self::Error> {
        Ok(Self {
            id: identity::LexicalEntryId::new(value.id)?,
            simplified: value.simplified,
            traditional: value.traditional,
            pinyin: value.pinyin,
            kind: value.kind.try_into()?,
            expression_subtype: value
                .expression_subtype
                .map(model::ExpressionSubtype::try_from)
                .transpose()?,
            forms: value
                .forms
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            hsk: value.hsk.map(TryInto::try_into).transpose()?,
            senses: value
                .senses
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            literal_gloss: value.literal_gloss,
            origin: value.origin,
            story: value.story,
            sources: value
                .sources
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            review_status: value.review_status.try_into()?,
            relations: value
                .relations
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            frequency_rank: value.frequency_rank,
        })
    }
}

impl From<model::CategoryDefinition> for wire::CategoryDefinition {
    fn from(value: model::CategoryDefinition) -> Self {
        Self {
            id: value.id.get(),
            slug: value.slug,
            label: value.label,
            parent_id: value.parent_id.map(identity::CategoryId::get),
            description: value.description,
            retired: value.retired,
        }
    }
}

impl TryFrom<wire::CategoryDefinition> for model::CategoryDefinition {
    type Error = CodecError;

    fn try_from(value: wire::CategoryDefinition) -> Result<Self, Self::Error> {
        Ok(Self {
            id: identity::CategoryId::new(value.id)?,
            slug: value.slug,
            label: value.label,
            parent_id: value.parent_id.map(identity::CategoryId::new).transpose()?,
            description: value.description,
            retired: value.retired,
        })
    }
}

impl From<model::Dictionary> for wire::Dictionary {
    fn from(value: model::Dictionary) -> Self {
        Self {
            schema_version: value.schema_version,
            taxonomy_version: value.taxonomy_version,
            categories: value.categories.into_iter().map(Into::into).collect(),
            entries: value.entries.into_iter().map(Into::into).collect(),
            retired_entry_ids: value
                .retired_entry_ids
                .into_iter()
                .map(identity::LexicalEntryId::get)
                .collect(),
            retired_sense_ids: value
                .retired_sense_ids
                .into_iter()
                .map(identity::SenseId::get)
                .collect(),
            grammar_catalogue_sha256: value.grammar_catalogue_sha256,
            source_snapshots: value.source_snapshots.into_iter().map(Into::into).collect(),
            grammar_pattern_ids: value
                .grammar_pattern_ids
                .into_iter()
                .map(identity::GrammarPatternId::get)
                .collect(),
            category_catalogue_sha256: value.category_catalogue_sha256,
            entry_id_high_water: value.entry_id_high_water,
            sense_id_high_water: value.sense_id_high_water,
            omissions: value.omissions.into_iter().map(Into::into).collect(),
            sentence_id_high_water: value.sentence_id_high_water,
            retired_sentence_ids: value
                .retired_sentence_ids
                .into_iter()
                .map(identity::ExampleSentenceId::get)
                .collect(),
            example_sentences: value
                .example_sentences
                .into_iter()
                .map(Into::into)
                .collect(),
            entry_example_sentences: value
                .entry_example_sentences
                .into_iter()
                .map(Into::into)
                .collect(),
            difficulty: value.difficulty.map(Into::into),
            visual: value.visual.map(Into::into),
        }
    }
}

impl TryFrom<wire::Dictionary> for model::Dictionary {
    type Error = CodecError;

    fn try_from(value: wire::Dictionary) -> Result<Self, Self::Error> {
        Ok(Self {
            schema_version: value.schema_version,
            taxonomy_version: value.taxonomy_version,
            categories: value
                .categories
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            entries: value
                .entries
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            retired_entry_ids: value
                .retired_entry_ids
                .into_iter()
                .map(identity::LexicalEntryId::new)
                .collect::<Result<_, _>>()?,
            retired_sense_ids: value
                .retired_sense_ids
                .into_iter()
                .map(identity::SenseId::new)
                .collect::<Result<_, _>>()?,
            grammar_catalogue_sha256: value.grammar_catalogue_sha256,
            source_snapshots: value
                .source_snapshots
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            grammar_pattern_ids: value
                .grammar_pattern_ids
                .into_iter()
                .map(identity::GrammarPatternId::new)
                .collect(),
            category_catalogue_sha256: value.category_catalogue_sha256,
            entry_id_high_water: value.entry_id_high_water,
            sense_id_high_water: value.sense_id_high_water,
            omissions: value
                .omissions
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            sentence_id_high_water: value.sentence_id_high_water,
            retired_sentence_ids: value
                .retired_sentence_ids
                .into_iter()
                .map(identity::ExampleSentenceId::new)
                .collect::<Result<_, _>>()?,
            example_sentences: value
                .example_sentences
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            entry_example_sentences: value
                .entry_example_sentences
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
            difficulty: value.difficulty.map(TryInto::try_into).transpose()?,
            visual: value.visual.map(TryInto::try_into).transpose()?,
        })
    }
}

impl From<ExampleSentence> for wire::ExampleSentence {
    fn from(value: ExampleSentence) -> Self {
        Self {
            id: value.id.get(),
            content: Some(value.content.into()),
            traditional: value.traditional,
            source_kind: value.source_kind as i32,
            model_provenance: value.model_provenance.map(|model| wire::ModelProvenance {
                provider: model.provider,
                model: model.model,
            }),
            review_status: value.review_status.into(),
        }
    }
}

impl TryFrom<wire::ExampleSentence> for ExampleSentence {
    type Error = CodecError;

    fn try_from(value: wire::ExampleSentence) -> Result<Self, Self::Error> {
        Ok(Self {
            id: identity::ExampleSentenceId::new(value.id)?,
            content: value
                .content
                .ok_or(CodecError::MissingField("ExampleSentence.content"))?
                .try_into()?,
            traditional: value.traditional,
            source_kind: match value.source_kind {
                1 => SentenceSourceKind::SourceAttested,
                2 => SentenceSourceKind::AiGenerated,
                value => {
                    return Err(CodecError::EnumValue {
                        kind: "SentenceSourceKind",
                        value,
                    });
                }
            },
            model_provenance: value.model_provenance.map(|model| ModelProvenance {
                provider: model.provider,
                model: model.model,
            }),
            review_status: value.review_status.try_into()?,
        })
    }
}

impl From<EntryExampleSentence> for wire::EntryExampleSentence {
    fn from(value: EntryExampleSentence) -> Self {
        Self {
            entry_id: value.entry_id.get(),
            sentence_id: value.sentence_id.get(),
            sense_id: value.sense_id.map(identity::SenseId::get),
            display_order: value.display_order,
        }
    }
}

impl TryFrom<wire::EntryExampleSentence> for EntryExampleSentence {
    type Error = CodecError;

    fn try_from(value: wire::EntryExampleSentence) -> Result<Self, Self::Error> {
        Ok(Self {
            entry_id: identity::LexicalEntryId::new(value.entry_id)?,
            sentence_id: identity::ExampleSentenceId::new(value.sentence_id)?,
            sense_id: value.sense_id.map(identity::SenseId::new).transpose()?,
            display_order: value.display_order,
        })
    }
}
