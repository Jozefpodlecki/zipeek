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

