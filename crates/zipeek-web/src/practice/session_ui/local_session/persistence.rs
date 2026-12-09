use chrono::Utc;

use crate::practice::session_store::{PracticeSessionError, PracticeSessionStore};
use zipeek_application::practice::session::{PracticeSession};
use zipeek_pedagogy::learning::assessment::{ExerciseOutcome};

pub fn is_current_step(session: &PracticeSession, step_id: &str) -> bool {
    session
        .current_step()
        .is_some_and(|step| step.id == step_id)
}

fn same_step(expected: &PracticeSession, current: &PracticeSession, step_id: &str) -> bool {
    is_current_step(expected, step_id)
        && expected.id == current.id
        && expected.current == current.current
        && expected.current_step() == current.current_step()
        && expected.vocabulary == current.vocabulary
        && expected.sentences == current.sentences
        && expected.exercise_configurations == current.exercise_configurations
}

pub async fn retry_generation(
    store: &PracticeSessionStore,
    session: &PracticeSession,
    expected_step_id: &str,
) -> Result<PracticeSession, PracticeSessionError> {
    let expected = session.clone();
    let step_id = expected_step_id.to_owned();
    store
        .update(session.id.as_str(), move |current| {
            if !same_step(&expected, current, &step_id) {
                return Ok(false);
            }
            current.retry_generation(&step_id)?;
            Ok(true)
        })
        .await
}

pub async fn regenerate_image(
    store: &PracticeSessionStore,
    session: &PracticeSession,
    expected_step_id: &str,
) -> Result<PracticeSession, PracticeSessionError> {
    let expected = session.clone();
    let step_id = expected_step_id.to_owned();
    store
        .update(session.id.as_str(), move |current| {
            if !same_step(&expected, current, &step_id) {
                return Ok(false);
            }
            current.regenerate_image(&step_id)?;
            Ok(true)
        })
        .await
}

pub async fn complete_step(
    store: &PracticeSessionStore,
    session: &PracticeSession,
    expected_step_id: &str,
    outcome: ExerciseOutcome,
) -> Result<PracticeSession, PracticeSessionError> {
    let expected = session.clone();
    let step_id = expected_step_id.to_owned();
    store
        .update_progress(session.id.as_str(), move |current| {
            if !same_step(&expected, current, &step_id) {
                return Ok(false);
            }
            current.complete(&step_id, outcome)?;
            if current.is_completed() {
                current.stamp_completed_at(Utc::now().timestamp_millis() as u64)?;
            } else {
                current.start_current()?;
            }
            Ok(true)
        })
        .await
}

pub async fn finish_endless(
    store: &PracticeSessionStore,
    session: &PracticeSession,
) -> Result<PracticeSession, PracticeSessionError> {
    let expected = session.clone();
    store
        .update_progress(session.id.as_str(), move |current| {
            if !current.same_progress_as(&expected) {
                return Ok(false);
            }
            current.finish_endless()?;
            current.stamp_completed_at(Utc::now().timestamp_millis() as u64)?;
            Ok(true)
        })
        .await
}
