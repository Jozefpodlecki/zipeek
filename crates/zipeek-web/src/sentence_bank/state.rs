use std::rc::Rc;
use yew::Reducible;
use zipeek_ai_protocol::sentence_assessment::SentenceAssessment;
use zipeek_core::material::*;
use zipeek_db::sentence_bank::SentenceRecord;

use super::controller::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Loading,
    Creating,
    Assessing,
    Saving,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct FormDraft {
    pub text: String,
    pub orthography: Option<OrthographyCode>,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct BankState {
    pub snapshot: Option<BankSnapshot>,
    pub operation: Option<Operation>,
    pub set_name: String,
    pub forms: Vec<FormDraft>,
    pub context: String,
    pub review: Option<Review>,
    pub editing: Option<Box<SentenceRecord>>,
    pub inspected: Option<String>,
    pub load_error: bool,
}

impl BankState {
    pub fn busy(&self) -> bool {
        self.operation.is_some()
    }

    pub fn inspected_sentence(&self) -> Option<&SentenceRecord> {
        self.snapshot
            .as_ref()?
            .sentences
            .iter()
            .find(|sentence| Some(&sentence.id) == self.inspected.as_ref())
    }

    pub fn draft(&self) -> Option<SentenceDraft> {
        let profile = &self.snapshot.as_ref()?.writing_profile;
        if self.editing.as_ref().is_some_and(|sentence| {
            sentence.draft.primary_form().language_code() != &profile.language_code
        }) {
            return None;
        }
        let forms = self
            .forms
            .iter()
            .map(|form| {
                WrittenForm::new(
                    profile.language_code.clone(),
                    form.orthography.clone()?,
                    form.text.clone(),
                )
                .ok()
            })
            .collect::<Option<Vec<_>>>()?;
        let draft = SentenceDraft::new(forms, Some(&self.context)).ok()?;
        profile.validate_draft(&draft).ok()?;
        Some(draft)
    }

    fn replace_draft(&mut self, draft: &SentenceDraft) {
        self.forms = draft
            .forms()
            .iter()
            .map(|form| FormDraft {
                text: form.text().to_owned(),
                orthography: Some(form.orthography_code().clone()),
            })
            .collect();
        self.context = draft.intended_meaning().unwrap_or_default().to_owned();
        self.review = None;
    }

    fn clear_editor(&mut self) {
        self.forms = vec![FormDraft {
            text: String::new(),
            orthography: self
                .snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.writing_profile.orthographies.first())
                .map(|item| item.code.clone()),
        }];
        self.context.clear();
        self.review = None;
        self.editing = None;
    }

    pub fn save_content(&self) -> Option<SaveContent> {
        if self.busy() || self.load_error {
            return None;
        }
        let target = self.snapshot.as_ref()?.selected_set()?;
        let draft = self.draft()?;
        let content = match self.review.as_ref()? {
            Review::Assessed(SentenceAssessment::Accepted(content))
                if content.draft() == &draft =>
            {
                content
            }
            Review::Unassessed(content) if content.draft() == &draft => content,
            Review::Existing {
                draft: assessed,
                sentence,
            } if assessed == &draft
                && self.editing.is_none()
                && !target.members.contains(&sentence.id) =>
            {
                return Some(SaveContent::Existing(sentence.clone()));
            }
            _ => return None,
        };
        Some(match &self.editing {
            Some(original) => SaveContent::Replacement {
                original: original.clone(),
                content: content.clone(),
            },
            None => SaveContent::New(content.clone()),
        })
    }

    pub fn can_save(&self) -> bool {
        self.save_content().is_some()
    }
}

pub enum Action {
    Begin(Operation),
    Loaded(BankSnapshot),
    SetName(String),
    FormText(usize, String),
    FormOrthography(usize, OrthographyCode),
    AddForm,
    RemoveForm(usize),
    MoveForm(usize, usize),
    Context(String),
    Assessed {
        draft: SentenceDraft,
        editing: Option<Box<SentenceRecord>>,
        review: Review,
    },
    UseRevision,
    Edit(String),
    CancelEdit,
    Created,
    Saved,
    Inspect(String),
    Failed {
        load: bool,
    },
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
                if next
                    .snapshot
                    .as_ref()
                    .is_some_and(|previous| previous.writing_profile != snapshot.writing_profile)
                {
                    next.review = None;
                }
                if next.forms.is_empty() {
                    next.forms.push(FormDraft::default());
                }
                for form in &mut next.forms {
                    if form.orthography.as_ref().is_none_or(|code| {
                        !snapshot
                            .writing_profile
                            .orthographies
                            .iter()
                            .any(|item| &item.code == code)
                    }) {
                        form.orthography = snapshot
                            .writing_profile
                            .orthographies
                            .first()
                            .map(|item| item.code.clone());
                        next.review = None;
                    }
                }
                next.inspected = next
                    .inspected
                    .take()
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
            Action::FormText(position, value) if !next.busy() => {
                let Some(form) = next.forms.get_mut(position) else {
                    return self;
                };
                form.text = value;
                next.review = None;
            }
            Action::FormOrthography(position, value) if !next.busy() => {
                let Some(form) = next.forms.get_mut(position) else {
                    return self;
                };
                form.orthography = Some(value);
                next.review = None;
            }
            Action::AddForm if !next.busy() => {
                let orthography = next.snapshot.as_ref().and_then(|snapshot| {
                    snapshot
                        .writing_profile
                        .orthographies
                        .iter()
                        .find(|item| {
                            !next
                                .forms
                                .iter()
                                .any(|form| form.orthography.as_ref() == Some(&item.code))
                        })
                        .or_else(|| snapshot.writing_profile.orthographies.first())
                        .map(|item| item.code.clone())
                });
                next.forms.push(FormDraft {
                    text: String::new(),
                    orthography,
                });
                next.review = None;
            }
            Action::RemoveForm(position)
                if !next.busy() && next.forms.len() > 1 && position < next.forms.len() =>
            {
                next.forms.remove(position);
                next.review = None;
            }
            Action::MoveForm(from, to)
                if !next.busy() && from < next.forms.len() && to < next.forms.len() =>
            {
                let form = next.forms.remove(from);
                next.forms.insert(to, form);
                next.review = None;
            }
            Action::Context(value) if !next.busy() => {
                next.context = value;
                next.review = None;
            }
            Action::Assessed {
                draft,
                editing,
                review,
            } if next.operation == Some(Operation::Assessing)
                && next.draft().as_ref() == Some(&draft)
                && next.editing == editing =>
            {
                next.review = Some(review);
                next.operation = None;
            }
            Action::UseRevision if !next.busy() => {
                if let Some(Review::Assessed(SentenceAssessment::NeedsCorrection {
                    suggested_revision,
                    ..
                })) = next.review.take()
                {
                    next.replace_draft(&suggested_revision);
                }
            }
            Action::Edit(id) if !next.busy() => {
                let Some(sentence) = next
                    .snapshot
                    .as_ref()
                    .and_then(|snapshot| {
                        snapshot.sentences.iter().find(|sentence| sentence.id == id)
                    })
                    .cloned()
                else {
                    return self;
                };
                if next.snapshot.as_ref().is_none_or(|snapshot| {
                    snapshot
                        .writing_profile
                        .validate_draft(&sentence.draft)
                        .is_err()
                }) {
                    return self;
                }
                next.replace_draft(&sentence.draft);
                next.editing = Some(Box::new(sentence));
            }
            Action::CancelEdit if !next.busy() => next.clear_editor(),
            Action::Saved => next.clear_editor(),
            Action::Created => next.set_name.clear(),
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
