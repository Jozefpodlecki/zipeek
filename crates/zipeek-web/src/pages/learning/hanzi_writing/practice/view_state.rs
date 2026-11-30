use super::{
    controller::{AttemptFeedback, WritingState},
    stroke_loading::StrokeStudy,
};

pub(super) struct WritingViewState {
    pub study: Option<Result<StrokeStudy, String>>,
    pub feedback: Option<AttemptFeedback>,
    pub enabled: bool,
    pub complete: bool,
    pub status: &'static str,
    pub progress: String,
    pub completed_strokes: usize,
    pub assisted_strokes: usize,
}

impl WritingViewState {
    pub fn derive(state: &WritingState, character: &str) -> Self {
        let current = state.character == character;
        let study = current.then(|| state.study.clone()).flatten();
        let feedback = current.then_some(state.feedback).flatten();
        let enabled = current && state.ready();
        let (complete, status, completed_strokes, assisted_strokes) = match &study {
            None => (false, "loading", 0, 0),
            Some(Err(_)) => (false, "error", 0, 0),
            Some(Ok(study)) => (
                study.session.is_complete(),
                if study.session.is_complete() { "complete" } else { "ready" },
                study.session.completed(),
                study.session.assisted_strokes(),
            ),
        };
        let progress = if current && state.assist_epoch.is_some() {
            "Showing this stroke before continuing automatically.".to_owned()
        } else if current && state.replay_epoch.is_some() {
            "Watching stroke order. Your practice progress is unchanged.".to_owned()
        } else {
            match &study {
                None => "Loading character stroke data...".to_owned(),
                Some(Err(error)) => error.clone(),
                Some(Ok(study)) if complete => format!(
                    "Character complete. {} handwritten, {} assisted, {} mistakes.",
                    completed_strokes - assisted_strokes,
                    assisted_strokes,
                    study.session.mistakes(),
                ),
                Some(Ok(study)) => {
                    let next = completed_strokes + 1;
                    match study.session.last_rejection() {
                        Some(reason) => format!(
                            "Stroke {next} of {}. {}",
                            study.session.total(),
                            reason.message(),
                        ),
                        None => format!(
                            "Trace stroke {next} of {} in the highlighted direction.",
                            study.session.total(),
                        ),
                    }
                }
            }
        };

        Self {
            study,
            feedback,
            enabled,
            complete,
            status,
            progress,
            completed_strokes,
            assisted_strokes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use yew::Reducible;
    use super::super::controller::WritingAction;

    #[test]
    fn stale_character_never_exposes_study_or_feedback() {
        let state = Rc::new(WritingState::default()).reduce(WritingAction::Select {
            target: 0,
            character: "人".to_owned(),
        });
        let view = WritingViewState::derive(&state, "我");
        assert_eq!(view.status, "loading");
        assert!(!view.enabled);
        assert!(!view.complete);
        assert!(view.study.is_none());
        assert!(view.feedback.is_none());
    }
    #[test]
    fn loaded_character_exposes_progress_only_for_active_target() {
        let study = StrokeStudy::parse(
            r#"{"strokes":["M 0 0"],"medians":[[[100,700],[800,700]]]}"#,
        )
        .unwrap();
        let state = Rc::new(WritingState::default())
            .reduce(WritingAction::Select {
                target: 0,
                character: "人".to_owned(),
            })
            .reduce(WritingAction::Load {
                character: "人".to_owned(),
                result: Ok(study),
            });
        let active = WritingViewState::derive(&state, "人");
        assert_eq!(active.status, "ready");
        assert!(active.enabled);
        assert_eq!(active.completed_strokes, 0);
        assert!(active.progress.contains("Stroke 1 of 1"));
        let inactive = WritingViewState::derive(&state, "我");
        assert_eq!(inactive.status, "loading");
        assert!(!inactive.enabled);
        assert!(inactive.study.is_none());
    }

}
