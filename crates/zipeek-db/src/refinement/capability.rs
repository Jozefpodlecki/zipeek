use serde::{Deserialize, Serialize};
use zipeek_data_protocol::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefinementCapability {
    #[default]
    Lexical,
    Difficulty,
    VisualRepresentation,
    Examples,
}

impl RefinementCapability {
    pub const ALL: [Self; 4] = [
        Self::Lexical,
        Self::Difficulty,
        Self::VisualRepresentation,
        Self::Examples,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Lexical => "lexical",
            Self::Difficulty => "difficulty",
            Self::VisualRepresentation => "visual_representation",
            Self::Examples => "examples",
        }
    }

    pub fn from_code(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|capability| capability.code() == value)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Lexical => "Lexical refinement",
            Self::Difficulty => "Difficulty enrichment",
            Self::VisualRepresentation => "Visual representation",
            Self::Examples => "Example enrichment",
        }
    }

    pub fn valid_selection(capabilities: &[Self]) -> bool {
        !capabilities.is_empty()
            && capabilities.len() <= Self::ALL.len()
            && capabilities.iter().enumerate().all(|(index, capability)| {
                capability.implemented() && !capabilities[..index].contains(capability)
            })
    }

    pub const fn implemented(self) -> bool {
        matches!(self, Self::Lexical | Self::Difficulty | Self::VisualRepresentation)
    }

    const fn prefix(self) -> &'static str {
        match self {
            Self::Lexical => "entry:",
            Self::Difficulty => "difficulty:",
            Self::VisualRepresentation => "visual:",
            Self::Examples => "examples:",
        }
    }

    fn for_namespace(namespace: &str) -> Option<Self> {
        if namespace == "source" {
            return Some(Self::Lexical);
        }
        Self::ALL
            .into_iter()
            .find(|capability| capability.prefix().strip_suffix(':') == Some(namespace))
    }

    pub fn for_key(key: &str) -> Option<Self> {
        RefinementTarget::parse_key(key).map(|(capability, _)| capability)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RefinementTarget {
    Entry {
        entry_id: LexicalEntryId,
    },
    Sense {
        entry_id: LexicalEntryId,
        sense_id: SenseId,
    },
    SourceRecord {
        snapshot_id: SourceSnapshotId,
        record_id: SourceRecordId,
    },
}

impl RefinementTarget {
    pub fn entry_sense_ids(self) -> Option<(u32, Option<u32>)> {
        match self {
            Self::Entry { entry_id } => Some((entry_id.get(), None)),
            Self::Sense { entry_id, sense_id } => Some((entry_id.get(), Some(sense_id.get()))),
            Self::SourceRecord { .. } => None,
        }
    }

    pub fn key(self, capability: RefinementCapability) -> Option<String> {
        match (capability, self) {
            (RefinementCapability::Lexical, Self::Entry { entry_id }) => {
                Some(format!("entry:{}", entry_id.get()))
            }
            (
                RefinementCapability::Lexical,
                Self::SourceRecord {
                    snapshot_id,
                    record_id,
                },
            ) => Some(format!("source:{}:{}", snapshot_id.get(), record_id.get())),
            (RefinementCapability::Difficulty, Self::Entry { entry_id }) => {
                Some(format!("{}entry:{}", capability.prefix(), entry_id.get()))
            }
            (
                RefinementCapability::Difficulty
                | RefinementCapability::VisualRepresentation
                | RefinementCapability::Examples,
                Self::Sense { entry_id, sense_id },
            ) => Some(format!(
                "{}sense:{}:{}",
                capability.prefix(),
                entry_id.get(),
                sense_id.get()
            )),
            _ => None,
        }
    }

    pub fn parse_key(key: &str) -> Option<(RefinementCapability, Self)> {
        let mut parts = key.split(':');
        let namespace = parts.next()?;
        let capability = RefinementCapability::for_namespace(namespace)?;
        let kind = if capability == RefinementCapability::Lexical {
            namespace
        } else {
            parts.next()?
        };
        let target = match kind {
            "entry" => Self::Entry {
                entry_id: LexicalEntryId::new(parts.next()?.parse().ok()?).ok()?,
            },
            "sense" => Self::Sense {
                entry_id: LexicalEntryId::new(parts.next()?.parse().ok()?).ok()?,
                sense_id: SenseId::new(parts.next()?.parse().ok()?).ok()?,
            },
            "source" => Self::SourceRecord {
                snapshot_id: SourceSnapshotId::new(parts.next()?.parse().ok()?).ok()?,
                record_id: SourceRecordId::new(parts.next()?.parse().ok()?).ok()?,
            },
            _ => return None,
        };
        if parts.next().is_some() || target.key(capability).as_deref() != Some(key) {
            return None;
        }
        Some((capability, target))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_keys_preserve_existing_identities_and_separate_senses() {
        let entry_id = LexicalEntryId::new(1).unwrap();
        let sense_id = SenseId::new(2).unwrap();
        let entry = RefinementTarget::Entry { entry_id };
        let sense = RefinementTarget::Sense { entry_id, sense_id };
        assert_eq!(entry.key(RefinementCapability::Lexical).as_deref(), Some("entry:1"));
        assert_eq!(
            sense.key(RefinementCapability::VisualRepresentation).as_deref(),
            Some("visual:sense:1:2")
        );
        assert_ne!(
            sense.key(RefinementCapability::Difficulty),
            sense.key(RefinementCapability::Examples)
        );
        assert!(sense.key(RefinementCapability::Lexical).is_none());
        assert!(entry.key(RefinementCapability::VisualRepresentation).is_none());
        assert_eq!(
            RefinementCapability::for_key("source:1:2"),
            Some(RefinementCapability::Lexical)
        );
        assert!(RefinementCapability::valid_selection(&[RefinementCapability::Lexical]));
        assert!(RefinementCapability::valid_selection(&[RefinementCapability::Difficulty]));
        assert!(!RefinementCapability::valid_selection(&[]));
        assert!(!RefinementCapability::valid_selection(&[
            RefinementCapability::Lexical,
            RefinementCapability::Lexical
        ]));
        assert!(RefinementCapability::valid_selection(&[
            RefinementCapability::VisualRepresentation
        ]));
        assert!(!RefinementCapability::valid_selection(&[RefinementCapability::Examples]));
    }

    #[test]
    fn canonical_keys_round_trip_and_reject_malformed_targets() {
        for key in [
            "entry:1",
            "source:1:2",
            "difficulty:entry:1",
            "difficulty:sense:1:2",
            "visual:sense:1:2",
            "examples:sense:1:2",
        ] {
            let (capability, target) = RefinementTarget::parse_key(key).unwrap();
            assert_eq!(target.key(capability).as_deref(), Some(key));
        }
        for key in [
            "entry:",
            "entry:0",
            "entry:01",
            "entry:+1",
            "entry:1:2",
            "source:1",
            "source:0:1",
            "difficulty:entry:0",
            "difficulty:source:1:2",
            "visual:entry:1",
            "visual:sense:1:0",
            "examples:sense:1:2:3",
            "unknown:sense:1:2",
        ] {
            assert!(RefinementTarget::parse_key(key).is_none(), "{key}");
        }
    }

    #[test]
    fn capability_codes_match_serialized_identity_not_storage_prefixes() {
        for capability in RefinementCapability::ALL {
            assert_eq!(RefinementCapability::from_code(capability.code()), Some(capability));
            assert_eq!(serde_json::to_value(capability).unwrap(), capability.code());
            assert_eq!(RefinementCapability::from_code(capability.prefix()), None);
        }
        assert_eq!(RefinementCapability::from_code("unknown"), None);
    }
}
