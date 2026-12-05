use zipeek_hanzi_writing::WritingSession;
use zipeek_pedagogy::learning::assessment::AssessmentEvidence;
use zipeek_pedagogy::writing::assessment::WritingObservation;

pub fn completed_evidence(
    session: &WritingSession,
    character: char,
    watches: usize,
    guided: bool,
) -> Option<AssessmentEvidence> {
    if !session.is_complete() {
        return None;
    }
    Some(
        WritingObservation {
            prefilled: session.prefilled(),
            independently_drawn: session
                .learner_completed()
                .saturating_sub(session.assisted_strokes()),
            accepted_attempts: session.accepted_attempts(),
            rejected_attempts: session.mistakes(),
            automatic_assistance: session.assistance_used(),
            demonstrations: watches,
            full_outline: guided,
        }
        .evidence(character),
    )
}
