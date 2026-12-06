use std::rc::Rc;
use yew::Reducible;
use zipeek_ai_protocol::sentence_assessment::SentenceAssessment;
use zipeek_core::material::SentenceDraft;
use zipeek_db::sentence_bank::SentenceRecord;

use super::controller::{BankSnapshot, Review, SaveContent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Loading,
    Creating,
    Assessing,
    Saving,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct BankState {
    pub snapshot: Option<BankSnapshot>,
    pub operation: Option<Operation>,
    pub set_name: String,
    pub hanzi: String,
    pub context: String,
    pub review: Option<Review>,
    pub inspected: Option<String>,
    pub load_error: bool,
}

impl BankState {
    pub fn busy(&self) -> bool {
        self.operation.is_some()
    }

    pub fn inspected_sentence(&self) -> Option<&SentenceRecord> {
        let snapshot = self.snapshot.as_ref()?;
        snapshot
            .sentences
            .iter()
            .find(|sentence| Some(&sentence.id) == self.inspected.as_ref())
    }

    pub fn draft(&self) -> Option<SentenceDraft> {
        SentenceDraft::new(&self.hanzi, Some(&self.context)).ok()
    }

    pub fn save_content(&self) -> Option<SaveContent> {
        if self.busy() || self.load_error {
            return None;
        }
        let target = self.snapshot.as_ref()?.selected_set()?;
        let draft = self.draft()?;
        match self.review.as_ref()? {
            Review::Assessed(SentenceAssessment::Accepted(content))
                if content.draft() == &draft =>
            {
                Some(SaveContent::New(content.clone()))
            }
            Review::Existing {
                draft: assessed,
                sentence,
            } if assessed == &draft && !target.members.contains(&sentence.id) => {
                Some(SaveContent::Existing(sentence.clone()))
            }
            _ => None,
        }
    }

    pub fn can_save(&self) -> bool {
        self.save_content().is_some()
    }
}

pub enum Action {
    Begin(Operation),
    Loaded(BankSnapshot),
    SetName(String),
    Hanzi(String),
    Context(String),
    Assessed(Review),
    UseRevision,
    Created,
    Saved,
    Inspect(String),
    Failed { load: bool },
}

impl Reducible for BankState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::Begin(operation) => {
                next.operation = Some(operation);
                if operation == Operation::Assessing {
                    next.review = None;
                }
            }
            Action::Loaded(snapshot) => {
                let previous = next.inspected.take();
                next.inspected = previous
                    .filter(|id| snapshot.sentences.iter().any(|sentence| &sentence.id == id))
                    .or_else(|| {
                        snapshot
                            .sentences
                            .first()
                            .map(|sentence| sentence.id.clone())
                    });
                next.snapshot = Some(snapshot);
                next.operation = None;
                next.load_error = false;
            }
            Action::SetName(value) if !next.busy() => next.set_name = value,
            Action::Hanzi(value) if !next.busy() => {
                next.hanzi = value;
                next.review = None;
            }
            Action::Context(value) if !next.busy() => {
                next.context = value;
                next.review = None;
            }
            Action::Assessed(result) => {
                next.review = Some(result);
                next.operation = None;
            }
            Action::UseRevision if !next.busy() => {
                if let Some(Review::Assessed(SentenceAssessment::NeedsCorrection {
                    suggested_revision,
                    ..
                })) = &next.review
                {
                    next.hanzi = suggested_revision.hanzi().to_owned();
                    next.review = None;
                }
            }
            Action::Created => next.set_name.clear(),
            Action::Saved => {
                next.hanzi.clear();
                next.context.clear();
                next.review = None;
            }
            Action::Inspect(id) if !next.busy() => next.inspected = Some(id),
            Action::Failed { load } => {
                next.operation = None;
                next.load_error |= load;
            }
            _ => return self,
        }
        Rc::new(next)
    }
}
