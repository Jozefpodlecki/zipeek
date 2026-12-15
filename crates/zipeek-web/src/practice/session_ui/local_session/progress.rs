use crate::practice::session_store::PracticeSessionError;
use zipeek_application::practice::session::PracticeSession;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionPreview {
    pub(super) step_id: String,
    pub(super) ready: bool,
}

pub fn preview_progress(
    completed: usize,
    step_id: Option<&str>,
    preview: Option<&CompletionPreview>,
) -> usize {
    completed
        + usize::from(step_id.is_some_and(|id| {
            preview.is_some_and(|pending| pending.step_id == id && pending.ready)
        }))
}

pub fn completion_percentage(completed: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        (completed.saturating_mul(100) / total).min(100)
    }
}

#[derive(Clone, PartialEq)]
pub struct SessionProgress {
    pub completed: usize,
    pub total: usize,
    pub endless: bool,
}

pub fn session_progress(
    snapshot: &Option<Result<PracticeSession, PracticeSessionError>>,
    preview: Option<&CompletionPreview>,
) -> Option<SessionProgress> {
    let Some(Ok(saved)) = snapshot else {
        return None;
    };
    let active_step_id = saved.current_step().map(|step| step.id.as_str());
    Some(SessionProgress {
        completed: if saved.session_mode.is_endless() {
            saved.current
        } else {
            preview_progress(saved.current, active_step_id, preview)
        },
        total: saved.steps.len(),
        endless: saved.session_mode.is_endless() && !saved.is_completed(),
    })
}
