use std::rc::Rc;
use yew::Reducible;

use crate::word_sets::model::CourseWordSetSource;
use crate::word_sets::model::UserWordSet;
use crate::word_sets::model::WordSetId;
use crate::word_sets::model::find;

#[derive(Clone, PartialEq)]
pub(crate) enum WordSetsFeedback {
    Success(String),
    Error(String),
}

#[derive(Clone, PartialEq)]
pub(super) struct WordSetsState {
    pub sets: Result<Vec<UserWordSet>, String>,
    pub target: Option<WordSetId>,
    pub feedback: Option<WordSetsFeedback>,
    pub course_feedback: Option<(CourseWordSetSource, WordSetsFeedback)>,
}

pub(crate) enum WordSetsAction {
    Loaded(Result<Vec<UserWordSet>, String>),
    Select(Option<WordSetId>),
    Feedback(WordSetsFeedback),
    CourseFeedback(CourseWordSetSource, WordSetsFeedback),
    Committed(Vec<UserWordSet>, String),
    Removed(Vec<UserWordSet>, String),
}

fn preferred_target(sets: &[UserWordSet], preferred: Option<&WordSetId>) -> Option<WordSetId> {
    preferred
        .filter(|id| find(sets, id).is_some())
        .cloned()
        .or_else(|| sets.first().map(|set| set.id.clone()))
}

impl WordSetsState {
    pub fn loading(target: Option<WordSetId>) -> Self {
        Self {
            sets: Err("Loading Word Sets".into()),
            target,
            feedback: None,
            course_feedback: None,
        }
    }

}

impl Reducible for WordSetsState {
    type Action = WordSetsAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            WordSetsAction::Loaded(sets) => {
                next.target = match &sets {
                    Ok(items)
                        if next
                            .target
                            .as_ref()
                            .is_some_and(|id| find(items, id).is_some()) =>
                    {
                        next.target.clone()
                    }
                    Ok(items) => items.first().map(|set| set.id.clone()),
                    Err(_) => None,
                };
                next.sets = sets;
                next.feedback = None;
                next.course_feedback = None;
            }
            WordSetsAction::Select(target) => {
                if target.as_ref().is_none_or(|id| {
                    next.sets
                        .as_ref()
                        .is_ok_and(|sets| find(sets, id).is_some())
                }) {
                    next.target = target;
                }
            }
            WordSetsAction::Feedback(feedback) => {
                next.feedback = Some(feedback);
                next.course_feedback = None;
            }
            WordSetsAction::CourseFeedback(source, feedback) => {
                next.course_feedback = Some((source, feedback));
            }
            WordSetsAction::Committed(sets, message) => {
                if next
                    .target
                    .as_ref()
                    .is_none_or(|id| find(&sets, id).is_none())
                {
                    next.target = sets.last().map(|set| set.id.clone());
                }
                next.sets = Ok(sets);
                next.feedback = Some(WordSetsFeedback::Success(message));
                next.course_feedback = None;
            }
            WordSetsAction::Removed(sets, message) => {
                next.target = sets.first().map(|set| set.id.clone());
                next.sets = Ok(sets);
                next.feedback = Some(WordSetsFeedback::Success(message));
                next.course_feedback = None;
            }
        }
        next.into()
    }
}

