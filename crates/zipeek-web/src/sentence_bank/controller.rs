use crate::app::sentence_assessments;
use crate::platform::ai::ai_failure_message;
use thiserror::Error;
use zipeek_ai_protocol::sentence_assessment::*;
use zipeek_core::material::*;
use zipeek_db::sentence_bank::*;
use zipeek_services::{ServiceError, database::DatabaseService};

use crate::platform::ai::AiRuntime;

pub const PAGE_SIZE: u32 = 25;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BankSnapshot {
    pub writing_profile: DictionaryWritingProfile,
    pub sets: Vec<SentenceSetRecord>,
    pub selected: Option<String>,
    pub sentences: Vec<SentenceRecord>,
    pub offset: u32,
}

impl BankSnapshot {
    pub fn selected_set(&self) -> Option<&SentenceSetRecord> {
        self.sets
            .iter()
            .find(|set| Some(&set.id) == self.selected.as_ref())
    }
}

#[derive(Debug, Error)]
pub enum BankError {
    #[error(transparent)]
    Service(#[from] ServiceError),
    #[error("Unexpected Sentence Bank query response")]
    UnexpectedResponse,
    #[error("Enter valid written forms and optional context ({0})")]
    InvalidDraft(String),
    #[error("Sentence assessment failed: {0}")]
    Assessment(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Review {
    Assessed(SentenceAssessment),
    Unassessed(Box<ValidatedSentence>),
    Existing {
        draft: SentenceDraft,
        sentence: Box<SentenceRecord>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveContent {
    New(Box<ValidatedSentence>),
    Existing(Box<SentenceRecord>),
    Replacement {
        original: Box<SentenceRecord>,
        content: Box<ValidatedSentence>,
    },
}

impl SaveContent {
    pub fn text(&self) -> &str {
        match self {
            Self::New(content) => content.draft().text(),
            Self::Existing(sentence) => sentence.draft.text(),
            Self::Replacement { content, .. } => content.draft().text(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct BankController {
    database: DatabaseService,
    ai: AiRuntime,
}

impl BankController {
    pub fn new(database: DatabaseService, ai: AiRuntime) -> Self {
        Self { database, ai }
    }

    pub async fn load(
        &self,
        selected: Option<String>,
        offset: u32,
    ) -> Result<BankSnapshot, BankError> {
        let writing_profile = self.database.dictionary_writing_profile().await?;
        let SentenceBankResponse::Sets(sets) = self
            .database
            .sentence_bank_query(SentenceBankQuery::ListSets)
            .await?
        else {
            return Err(BankError::UnexpectedResponse);
        };
        let chosen = selected
            .as_ref()
            .and_then(|id| sets.iter().find(|set| &set.id == id))
            .or_else(|| sets.first());
        let (selected, sentences, offset) = match chosen {
            Some(set) => {
                let last = (set.members.len().saturating_sub(1) as u32 / PAGE_SIZE) * PAGE_SIZE;
                let offset = offset.min(last);
                let SentenceBankResponse::Sentences(sentences) = self
                    .database
                    .sentence_bank_query(SentenceBankQuery::ListSetSentences {
                        id: set.id.clone(),
                        offset,
                        limit: PAGE_SIZE,
                    })
                    .await?
                else {
                    return Err(BankError::UnexpectedResponse);
                };
                (Some(set.id.clone()), sentences, offset)
            }
            None => (None, Vec::new(), 0),
        };
        Ok(BankSnapshot {
            writing_profile,
            sets,
            selected,
            sentences,
            offset,
        })
    }

    pub async fn create_set(&self, name: &str) -> Result<String, BankError> {
        let SentenceBankResponse::Sets(mut sets) = self
            .database
            .sentence_bank_mutate(SentenceBankMutation::CreateSet {
                set: NewSentenceSet {
                    name: name.trim().to_owned(),
                    members: Vec::new(),
                },
            })
            .await?
        else {
            return Err(BankError::UnexpectedResponse);
        };
        match sets.pop() {
            Some(set) if sets.is_empty() => Ok(set.id),
            _ => Err(BankError::UnexpectedResponse),
        }
    }

    pub async fn assess(
        &self,
        draft: SentenceDraft,
        editing: Option<&SentenceRecord>,
    ) -> Result<Review, BankError> {
        let profile = self.database.dictionary_writing_profile().await?;
        if draft.forms().iter().any(|form| !profile.admits(form)) {
            return Err(BankError::InvalidDraft(
                "Written form is not in the installed dictionary registry".into(),
            ));
        }
        let revision = match editing {
            Some(sentence) => sentence
                .material()
                .map_err(|error| BankError::InvalidDraft(error.to_string()))?
                .revision()
                .next()
                .ok_or_else(|| BankError::InvalidDraft("Sentence revision is exhausted".into()))?,
            None => Revision::INITIAL,
        };
        let SentenceBankResponse::Sentences(mut existing) = self
            .database
            .sentence_bank_query(SentenceBankQuery::FindSentence {
                form: draft.primary_form().clone(),
            })
            .await?
        else {
            return Err(BankError::UnexpectedResponse);
        };
        if let Some(sentence) = editing {
            if existing.iter().any(|item| item.id != sentence.id) {
                return Err(BankError::InvalidDraft(
                    "These written forms belong to another saved sentence".into(),
                ));
            }
            existing.clear();
        }
        match existing.len() {
            0 if matches!(
                sentence_assessments().for_language(draft.primary_form().language_code()),
                Err(AssessmentError::UnsupportedLanguage)
            ) =>
            {
                let content = ValidatedSentence::new(draft, None)
                    .map_err(|error| BankError::InvalidDraft(format!("{error:?}")))?;
                Ok(Review::Unassessed(Box::new(content)))
            }
            0 => {
                let registration = sentence_assessments()
                    .for_language(draft.primary_form().language_code())
                    .map_err(|error| {
                        BankError::Assessment(format!("Invalid assessment capability: {error:?}"))
                    })?;
                let assessed = self
                    .ai
                    .assess_sentence(&draft, &profile, revision, registration)
                    .await
                    .map_err(ai_failure_message)
                    .map_err(BankError::Assessment)?;
                match assessed {
                    SentenceAssessment::Accepted(content) => {
                        let (draft, mut assessment) = content.into_parts();
                        if let Some(assessment) = &mut assessment {
                            self.database
                                .resolve_sentence_occurrences(&mut assessment.analysis)
                                .await?;
                        }
                        let content = ValidatedSentence::new(draft, assessment)
                            .map_err(|error| BankError::InvalidDraft(format!("{error:?}")))?;
                        Ok(Review::Assessed(SentenceAssessment::Accepted(Box::new(
                            content,
                        ))))
                    }
                    other => Ok(Review::Assessed(other)),
                }
            }
            1 => {
                let sentence = existing.pop().ok_or(BankError::UnexpectedResponse)?;
                Ok(Review::Existing {
                    draft,
                    sentence: Box::new(sentence),
                })
            }
            _ => Err(BankError::UnexpectedResponse),
        }
    }

    pub async fn save(
        &self,
        content: SaveContent,
        target: SentenceSetRecord,
        origin: SentenceOrigin,
    ) -> Result<(), BankError> {
        let target = SetTarget {
            id: target.id,
            expected_revision: target.revision,
        };
        let change = match content {
            SaveContent::New(content) => {
                let profile = self.database.dictionary_writing_profile().await?;
                if content
                    .draft()
                    .forms()
                    .iter()
                    .any(|form| !profile.admits(form))
                {
                    return Err(BankError::InvalidDraft(
                        "Written forms no longer match the installed dictionary registry".into(),
                    ));
                }
                SentenceBankMutation::InsertSentence {
                    sentence: Box::new(NewSentence::new(origin, &content)),
                    add_to: Some(target),
                }
            }
            SaveContent::Existing(sentence) => {
                SentenceBankMutation::AttachSentence { sentence, target }
            }
            SaveContent::Replacement { original, content } => {
                let next = original
                    .material()
                    .map_err(|error| BankError::InvalidDraft(error.to_string()))?
                    .revision()
                    .next()
                    .ok_or_else(|| {
                        BankError::InvalidDraft("Sentence revision is exhausted".into())
                    })?;
                let (draft, assessment) = content.into_parts();
                SentenceBankMutation::ReplaceSentence {
                    sentence: Box::new(SentenceRecord {
                        id: original.id,
                        revision: next.get().to_string(),
                        origin: original.origin,
                        draft,
                        assessment,
                    }),
                    expected_revision: original.revision,
                }
            }
        };
        self.database.sentence_bank_mutate(change).await?;
        Ok(())
    }
}
