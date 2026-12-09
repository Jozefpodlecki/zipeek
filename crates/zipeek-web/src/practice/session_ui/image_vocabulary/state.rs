use std::{collections::BTreeSet, rc::Rc};
use zipeek_exercises::image_questions::toggle_selection as toggle_image_selection;

use yew::Reducible;
use zipeek_exercises::image_questions::{ImageQuestion, ImageQuestionMode};

use super::generation::GeneratedQuestion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageVocabularyState {
    pub mode: ImageQuestionMode,
    pub phase: String,
    pub busy: bool,
    pub error: String,
    pub question: Option<ImageQuestion>,
    pub scene_sentence: String,
    pub image_url: Option<String>,
    pub approved: bool,
    pub image_loaded: bool,
    pub image_failed: bool,
    pub selected: BTreeSet<i32>,
    pub checked: bool,
}

impl Default for ImageVocabularyState {
    fn default() -> Self {
        Self {
            mode: ImageQuestionMode::OneOfThree,
            phase: "Loading eligible HSK vocabulary".to_owned(),
            busy: true,
            error: String::new(),
            question: None,
            scene_sentence: String::new(),
            image_url: None,
            approved: false,
            image_loaded: false,
            image_failed: false,
            selected: BTreeSet::new(),
            checked: false,
        }
    }
}

pub enum Action {
    Start,
    ChooseMode(ImageQuestionMode),
    Progress(String),
    Generated(GeneratedQuestion),
    Failed(String),
    ImageLoaded,
    ImageFailed,
    Approve,
    Toggle(i32),
    Check,
}

impl Reducible for ImageVocabularyState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::Start => {
                return Rc::new(Self {
                    mode: self.mode,
                    ..Self::default()
                });
            }
            Action::ChooseMode(mode) => {
                if mode == self.mode {
                    return self;
                }
                return Rc::new(Self {
                    mode,
                    ..Self::default()
                });
            }
            Action::Progress(message) if next.busy => next.phase = message,
            Action::Generated(generated) if next.busy => {
                next.scene_sentence = generated.sentence;
                next.question = Some(generated.question);
                next.image_url = Some(generated.image_url);
                next.phase = "Review generated image".to_owned();
                next.busy = false;
            }
            Action::Failed(message) if next.busy => {
                next.error = message;
                next.busy = false;
            }
            Action::ImageLoaded if next.image_url.is_some() => {
                next.image_failed = false;
                next.image_loaded = true;
            }
            Action::ImageFailed if next.image_url.is_some() => {
                next.image_loaded = false;
                next.image_failed = true;
                next.approved = false;
                next.selected.clear();
                next.checked = false;
            }
            Action::Approve
                if next.image_loaded && !next.image_failed && next.question.is_some() =>
            {
                next.approved = true;
            }
            Action::Toggle(id) if next.approved && !next.checked => {
                if let Some(question) = next.question.as_ref() {
                    if question.mode == next.mode
                        && question.options.iter().any(|word| word.id == id)
                    {
                        next.selected = toggle_selection(&next.selected, next.mode, id);
                    }
                }
            }
            Action::Check if next.approved && !next.checked => {
                if next
                    .question
                    .as_ref()
                    .is_some_and(|question| question.grade(&next.selected).is_ok())
                {
                    next.checked = true;
                }
            }
            _ => {}
        }
        Rc::new(next)
    }
}

pub fn toggle_selection(
    current: &BTreeSet<i32>,
    mode: ImageQuestionMode,
    id: i32,
) -> BTreeSet<i32> {
    toggle_image_selection(current, mode, id)
}
