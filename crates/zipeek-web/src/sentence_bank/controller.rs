use crate::platform::ai::ai_failure_message;
use thiserror::Error;
use uuid::Uuid;
use zipeek_ai_protocol::sentence_assessment::SentenceAssessment;
use zipeek_core::material::{
    Revision, SentenceDraft, SentenceMaterial, SentenceOrigin, SentenceSet, ValidatedSentence,
};
use zipeek_db::sentence_bank::{
    SentenceBankMutation, SentenceBankQuery, SentenceBankResponse, SentenceRecord,
    SentenceSetRecord, SetTarget,
};
use zipeek_services::{ServiceError, database::DatabaseService};

use crate::platform::ai::AiRuntime;

pub const PAGE_SIZE: u32 = 25;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BankSnapshot {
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
    #[error("Invalid Sentence Set: {0}")]
    InvalidSet(String),
    #[error("Enter a valid Mandarin sentence and optional context ({0})")]
    InvalidDraft(String),
    #[error("Sentence assessment failed: {0}")]
    Assessment(String),
    #[error("Unable to allocate a personal identifier")]
    InvalidIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Review {
    Assessed(SentenceAssessment),
    Existing {
        draft: SentenceDraft,
        sentence: Box<SentenceRecord>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveContent {
    New(Box<ValidatedSentence>),
    Existing(Box<SentenceRecord>),
}

impl SaveContent {
    pub fn hanzi(&self) -> &str {
        match self {
            Self::New(content) => content.draft().hanzi(),
            Self::Existing(sentence) => &sentence.hanzi,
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
            sets,
            selected,
            sentences,
            offset,
        })
    }

    pub async fn create_set(&self, name: &str) -> Result<String, BankError> {
        let id = Uuid::now_v7()
            .simple()
            .to_string()
            .parse()
            .map_err(|_| BankError::InvalidIdentity)?;
        let set = SentenceSet::new(id, name, Revision::INITIAL, Vec::new())
            .map_err(|error| BankError::InvalidSet(format!("{error:?}")))?;
        let record = SentenceSetRecord::from(&set);
        let id = record.id.clone();
        self.database
            .sentence_bank_mutate(SentenceBankMutation::CreateSet { set: record })
            .await?;
        Ok(id)
    }

    pub async fn assess(&self, hanzi: &str, context: &str) -> Result<Review, BankError> {
        let draft = SentenceDraft::new(hanzi, Some(context))
            .map_err(|error| BankError::InvalidDraft(format!("{error:?}")))?;
        let SentenceBankResponse::Sentences(mut existing) = self
            .database
            .sentence_bank_query(SentenceBankQuery::FindSentence {
                hanzi: draft.hanzi().to_owned(),
            })
            .await?
        else {
            return Err(BankError::UnexpectedResponse);
        };
        match existing.len() {
            0 => self
                .ai
                .assess_sentence(&draft)
                .await
                .map_err(ai_failure_message)
                .map(Review::Assessed)
                .map_err(BankError::Assessment),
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
                let id = Uuid::now_v7()
                    .simple()
                    .to_string()
                    .parse()
                    .map_err(|_| BankError::InvalidIdentity)?;
                let material = SentenceMaterial::new(id, Revision::INITIAL, origin, *content);
                SentenceBankMutation::InsertSentence {
                    sentence: Box::new(SentenceRecord::from(&material)),
                    add_to: Some(target),
                }
            }
            SaveContent::Existing(sentence) => {
                SentenceBankMutation::AttachSentence { sentence, target }
            }
        };
        self.database.sentence_bank_mutate(change).await?;
        Ok(())
    }
}
