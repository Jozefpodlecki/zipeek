use serde::{Deserialize, Serialize};
use zipeek_ai_client::AiFailureClass;

use crate::error::CompilerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Research,
    Lexical,
    Difficulty,
    Examples,
    Candidate,
    ExamplesProgress,
    Preflight,
    Classifiers,
    VisualRepresentation,
    VisualProgress,
}

impl Stage {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Research => "research",
            Self::Lexical => "lexical",
            Self::Difficulty => "difficulty",
            Self::Examples => "examples",
            Self::Candidate => "candidate",
            Self::ExamplesProgress => "examples_progress",
            Self::Preflight => "preflight",
            Self::Classifiers => "classifiers",
            Self::VisualRepresentation => "visual_representation",
            Self::VisualProgress => "visual_progress",
        }
    }

    pub const fn schema_name(self) -> &'static str {
        match self {
            Self::Research => "research",
            Self::Lexical => "lexical_refinement",
            Self::Difficulty => "vocabulary_difficulty",
            Self::Examples => "lexical_examples",
            Self::Candidate => "lexical_candidate",
            Self::ExamplesProgress => "lexical_examples_progress",
            Self::Preflight => "refinement_preflight",
            Self::Classifiers => "classifier_suggestions",
            Self::VisualRepresentation => "sense_visual_representation",
            Self::VisualProgress => "sense_visual_progress",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingReason {
    NotRequested,
    ModelRepairExhausted,
    EmptyCompletion,
    OutputLimit,
    ContextBudget,
    Deadline,
    ProviderTransient,
    CircuitOpen,
    VisualUnresolved,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Enrichment<T> {
    Pending {
        reason: PendingReason,
        attempts: u32,
    },
    Partial {
        value: T,
        reason: PendingReason,
        attempts: u32,
    },
    Complete {
        value: T,
    },
}

impl<T> Enrichment<T> {
    pub fn complete(&self) -> Option<&T> {
        match self {
            Self::Complete { value } => Some(value),
            Self::Pending { .. } | Self::Partial { .. } => None,
        }
    }

    pub fn is_pending(&self) -> bool {
        !matches!(self, Self::Complete { .. })
    }

    pub const fn attempts(&self) -> u32 {
        match self {
            Self::Pending { attempts, .. } | Self::Partial { attempts, .. } => *attempts,
            Self::Complete { .. } => 0,
        }
    }

    pub fn add_previous_attempts(&mut self, previous: u32) {
        match self {
            Self::Pending { attempts, .. } | Self::Partial { attempts, .. } => {
                *attempts = attempts.saturating_add(previous);
            }
            Self::Complete { .. } => {}
        }
    }

    pub fn retained(&self) -> Option<&T> {
        match self {
            Self::Complete { value } | Self::Partial { value, .. } => Some(value),
            Self::Pending { .. } => None,
        }
    }
}

pub fn pending_reason(expected_stage: Stage, error: &CompilerError) -> Option<PendingReason> {
    match error {
        CompilerError::StructuredResponseRejected { stage, .. } if *stage == expected_stage => {
            Some(PendingReason::ModelRepairExhausted)
        }
        CompilerError::StructuredEmptyStop { stage, .. } if *stage == expected_stage => {
            Some(PendingReason::EmptyCompletion)
        }
        CompilerError::StructuredBudget { stage, .. } if *stage == expected_stage => {
            Some(PendingReason::ContextBudget)
        }
        CompilerError::StructuredDeadline { stage } if *stage == expected_stage => {
            Some(PendingReason::Deadline)
        }
        CompilerError::StructuredInference { stage, source } if *stage == expected_stage => {
            match source.class() {
                AiFailureClass::Transient | AiFailureClass::Busy | AiFailureClass::Unavailable => {
                    Some(PendingReason::ProviderTransient)
                }
                AiFailureClass::Deadline => Some(PendingReason::Deadline),
                AiFailureClass::OutputLimit => Some(PendingReason::OutputLimit),
                AiFailureClass::ContextBudget => Some(PendingReason::ContextBudget),
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn lexical_rejection_reason(error: &CompilerError) -> Option<PendingReason> {
    pending_reason(Stage::Lexical, error).filter(|reason| {
        matches!(
            reason,
            PendingReason::ModelRepairExhausted
                | PendingReason::EmptyCompletion
                | PendingReason::OutputLimit
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{Enrichment, PendingReason, Stage, lexical_rejection_reason, pending_reason};
    use crate::error::CompilerError;
    use std::path::PathBuf;
    use zipeek_ai_client::{AiClientError, AiFailure};

    #[test]
    fn enrichment_failure_policy_does_not_downgrade_integrity_or_cancellation() {
        assert_eq!(
            pending_reason(
                Stage::Examples,
                &CompilerError::StructuredEmptyStop {
                    stage: Stage::Examples,
                    reasoning_chars: 333
                }
            ),
            Some(PendingReason::EmptyCompletion)
        );
        assert_eq!(
            pending_reason(
                Stage::Difficulty,
                &CompilerError::StructuredInference {
                    stage: Stage::Difficulty,
                    source: AiClientError::OutputLimit
                }
            ),
            Some(PendingReason::OutputLimit)
        );
        assert_eq!(
            pending_reason(
                Stage::Examples,
                &CompilerError::StructuredInference {
                    stage: Stage::Examples,
                    source: AiClientError::Cancelled
                }
            ),
            None
        );
        assert_eq!(
            pending_reason(
                Stage::Examples,
                &CompilerError::CheckpointCorrupt {
                    path: PathBuf::from("fixture.json")
                }
            ),
            None
        );
        assert_eq!(
            pending_reason(
                Stage::Examples,
                &CompilerError::StructuredInference {
                    stage: Stage::Examples,
                    source: AiClientError::Provider(AiFailure::http(503, "unavailable"))
                }
            ),
            Some(PendingReason::ProviderTransient)
        );
        assert_eq!(
            pending_reason(
                Stage::Examples,
                &CompilerError::StructuredInference {
                    stage: Stage::Examples,
                    source: AiClientError::Provider(AiFailure::http(401, "denied"))
                }
            ),
            None
        );
    }

    #[test]
    fn only_lexical_rejections_count_toward_the_lexical_circuit() {
        let example = CompilerError::StructuredEmptyStop {
            stage: Stage::Examples,
            reasoning_chars: 333,
        };
        assert_eq!(lexical_rejection_reason(&example), None);
        assert_eq!(pending_reason(Stage::Difficulty, &example), None);
        let lexical = CompilerError::StructuredEmptyStop {
            stage: Stage::Lexical,
            reasoning_chars: 333,
        };
        assert_eq!(
            lexical_rejection_reason(&lexical),
            Some(PendingReason::EmptyCompletion)
        );
    }

    #[test]
    fn pending_attempts_accumulate_without_counting_an_open_circuit() {
        let mut state: Enrichment<String> = Enrichment::Pending {
            reason: PendingReason::CircuitOpen,
            attempts: 0,
        };
        state.add_previous_attempts(2);
        assert_eq!(state.attempts(), 2);
        let mut state = Enrichment::Partial {
            value: "retained".to_owned(),
            reason: PendingReason::ModelRepairExhausted,
            attempts: 1,
        };
        state.add_previous_attempts(2);
        assert_eq!(state.attempts(), 3);
    }

    #[test]
    fn pending_stage_does_not_manufacture_a_value() {
        let stage: Enrichment<Vec<String>> = Enrichment::Pending {
            reason: PendingReason::ModelRepairExhausted,
            attempts: 2,
        };
        let encoded = serde_json::to_vec(&stage).unwrap();
        let recovered: Enrichment<Vec<String>> = serde_json::from_slice(&encoded).unwrap();
        assert!(recovered.is_pending());
        assert!(recovered.complete().is_none());
        let complete = Enrichment::Complete {
            value: Vec::<String>::new(),
        };
        assert!(!complete.is_pending());
        assert_eq!(complete.complete(), Some(&Vec::new()));
    }
}
