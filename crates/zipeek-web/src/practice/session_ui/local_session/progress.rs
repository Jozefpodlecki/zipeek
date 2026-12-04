use crate::practice::session_store::PracticeSession;
use crate::practice::session_store::PracticeSessionError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HanziCompletionPreview {
    pub(super) step_id: String,
    pub(super) ready: bool,
}

pub fn preview_progress(
    completed: usize,
    step_id: Option<&str>,
    preview: Option<&HanziCompletionPreview>,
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

pub fn session_progress(
    snapshot: &Option<Result<PracticeSession, PracticeSessionError>>,
    preview: Option<&HanziCompletionPreview>,
) -> Option<(usize, usize, bool)> {
    let Some(Ok(saved)) = snapshot else {
        return None;
    };
    let active_hanzi_id = saved.current_step().and_then(|step| {
        matches!(
            step.exercise_id.as_str(),
            "write-hanzi" | "character-builder" | "matching" | "multiple-choice"
        )
        .then_some(step.id.as_str())
    });
    Some((
        preview_progress(saved.current, active_hanzi_id, preview),
        saved.steps.len(),
        saved.session_mode.is_endless(),
    ))
}
