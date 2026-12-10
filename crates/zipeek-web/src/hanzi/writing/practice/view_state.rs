use zipeek_hanzi_writing::practice::{AttemptFeedback, StrokeStudy};
use super::controller::WritingState;

pub struct WritingViewState {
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
                study.session.is_complete() && state.animation.is_idle(),
                if !state.animation.is_idle() {
                    "animating"
                } else if study.session.is_complete() {
                    "complete"
                } else {
                    "ready"
                },
                study.session.completed(),
                study.session.assisted_strokes(),
            ),
        };
        let progress = if current && !state.animation.is_idle() {
            String::new()
        } else {
            match &study {
                None => "Loading character stroke data...".to_owned(),
                Some(Err(error)) => error.clone(),
                Some(Ok(_)) if complete => String::new(),
                Some(Ok(_)) => String::new(),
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
