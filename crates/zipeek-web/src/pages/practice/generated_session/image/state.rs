use std::{collections::BTreeSet, rc::Rc};

use yew::Reducible;
use zipeek_exercises::image_questions::{ImageQuestionMode, toggle_selection};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ImageLoad {
    #[default]
    Loading,
    Ready,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct ImageAnswerState {
    pub load: ImageLoad,
    pub selected: BTreeSet<i32>,
    pub checked: bool,
}

pub(super) enum ImageAction {
    Loaded,
    Failed,
    Select { id: i32, mode: ImageQuestionMode },
    Check { required: usize },
}

impl Reducible for ImageAnswerState {
    type Action = ImageAction;

    fn reduce(self: Rc<Self>, action: ImageAction) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            ImageAction::Loaded => next.load = ImageLoad::Ready,
            ImageAction::Failed => {
                next.load = ImageLoad::Failed;
                next.selected.clear();
                next.checked = false;
            }
            ImageAction::Select { id, mode } if next.load == ImageLoad::Ready && !next.checked => {
                next.selected = toggle_selection(&next.selected, mode, id);
            }
            ImageAction::Check { required }
                if next.load == ImageLoad::Ready && next.selected.len() == required =>
            {
                next.checked = true;
            }
            _ => return self,
        }
        Rc::new(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_exercises::image_questions::ImageVocabularyOptions;

    #[test]
    fn selection_replaces_single_answer_and_limits_multiple_answers() {
        let single = ImageQuestionMode::Grid(ImageVocabularyOptions {
            grid_size: 2,
            correct_count: 1,
        });
        let state = Rc::new(ImageAnswerState::default())
            .reduce(ImageAction::Loaded)
            .reduce(ImageAction::Select {
                id: 1,
                mode: single,
            })
            .reduce(ImageAction::Select {
                id: 2,
                mode: single,
            });
        assert_eq!(state.selected, BTreeSet::from([2]));
        let multi = ImageQuestionMode::Grid(ImageVocabularyOptions {
            grid_size: 3,
            correct_count: 2,
        });
        let state = state
            .reduce(ImageAction::Select { id: 1, mode: multi })
            .reduce(ImageAction::Select { id: 3, mode: multi });
        assert_eq!(state.selected.len(), 2);
        let state = state.reduce(ImageAction::Check { required: 2 });
        assert!(state.checked);
        let state = state.reduce(ImageAction::Failed);
        assert!(state.selected.is_empty());
        assert!(!state.checked);
    }
}
