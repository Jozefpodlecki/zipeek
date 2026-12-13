use std::borrow::Cow;

use serde_json::{from_str, to_string};

use crate::practice::GeneratedInstance;
use crate::practice::material_storage::restore_session_material;
use serde_json::{Value, from_value};

use super::{MAX_STORED_SESSION_BYTES, PracticeSession, SessionStateError};

pub fn decode_stored_session(id: &str, raw: &str) -> Result<PracticeSession, SessionStateError> {
    if raw.len() > MAX_STORED_SESSION_BYTES {
        return Err(SessionStateError::InvalidStoredSession);
    }
    let mut record: Value = from_str(raw).map_err(|_| SessionStateError::InvalidStoredSession)?;
    restore_session_material(&mut record).map_err(|_| SessionStateError::InvalidStoredSession)?;
    let session: PracticeSession =
        from_value(record).map_err(|_| SessionStateError::InvalidStoredSession)?;
    session.validate()?;
    if session.id.as_str() != id {
        return Err(SessionStateError::WrongSession);
    }
    Ok(canonicalize_image_records(Cow::Owned(session))?.into_owned())
}

pub fn encode_stored_session(session: &PracticeSession) -> Result<String, SessionStateError> {
    session.validate()?;
    let normalized = canonicalize_image_records(Cow::Borrowed(session))?;
    let json =
        to_string(normalized.as_ref()).map_err(|_| SessionStateError::InvalidStoredSession)?;
    if json.len() > MAX_STORED_SESSION_BYTES {
        return Err(SessionStateError::InvalidStoredSession);
    }
    Ok(json)
}

fn canonicalize_image_records(
    mut session: Cow<'_, PracticeSession>,
) -> Result<Cow<'_, PracticeSession>, SessionStateError> {
    for index in 0..session.steps.len() {
        let step = &session.steps[index];
        if step.exercise_id != "image-vocabulary" {
            continue;
        }
        let Some(raw) = &step.generated_instance else {
            continue;
        };
        let image = GeneratedInstance::decode(raw, &step.exercise_id)
            .map_err(|_| SessionStateError::InvalidStoredSession)?;
        let normalized = to_string(&image).map_err(|_| SessionStateError::InvalidStoredSession)?;
        if normalized != *raw {
            session.to_mut().steps[index].generated_instance = Some(normalized);
        }
    }
    Ok(session)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use serde_json::{Value, from_str, json, to_string};
    use zipeek_core::WordId;

    use super::{decode_stored_session, encode_stored_session};
    use crate::practice::{
        SessionVocabulary,
        session::{PracticeSession, PracticeSessionId},
    };

    const ID: &str = "01234567-89ab-cdef-0123-456789abcdef";

    fn legacy_record() -> String {
        json!({
            "kind": "image_vocabulary",
            "choices": [
                {"id": 1, "hanzi": "猫", "english": "cat"},
                {"id": 2, "hanzi": "狗", "english": "dog"},
                {"id": 3, "hanzi": "书", "english": "book"},
                {"id": 4, "hanzi": "桌子", "english": "table"}
            ],
            "correct_ids": [1],
            "grid_size": 2,
            "image_url": format!("http://127.0.0.1:1431/v1/images/{ID}"),
            "scene": "A cat"
        })
        .to_string()
    }

    #[test]
    fn authored_session_round_trips_without_vocabulary() {
        let exercises = BTreeSet::from(["sentence-builder".to_owned()]);
        let id = "018f0000-0000-7000-8000-000000000001"
            .parse::<PracticeSessionId>()
            .unwrap();
        let session =
            PracticeSession::new(id.clone(), &exercises, 1, 17, SessionVocabulary::none()).unwrap();
        let encoded = encode_stored_session(&session).unwrap();
        let restored = decode_stored_session(id.as_str(), &encoded).unwrap();
        assert!(restored.vocabulary.is_empty());
        assert!(restored.sentences.is_none());
    }

    #[test]
    fn practice_snapshot_normalizes_legacy_images_without_changing_revision() {
        let vocabulary = SessionVocabulary::snapshot(
            (1_i64..=4)
                .map(|id| WordId::try_from(id).unwrap())
                .collect(),
        )
        .unwrap();
        let exercises = BTreeSet::from(["image-vocabulary".to_owned()]);
        let mut session = PracticeSession::new(
            "018f0000-0000-7000-8000-000000000001"
                .parse::<PracticeSessionId>()
                .unwrap(),
            &exercises,
            1,
            17,
            vocabulary,
        )
        .unwrap();
        let step_id = session.steps[0].id.clone();
        let attempt = session.start_generation(&step_id).unwrap();
        session
            .generation_succeeded(&step_id, attempt, legacy_record())
            .unwrap();
        let record: Value =
            from_str(session.steps[0].generated_instance.as_deref().unwrap()).unwrap();
        assert_eq!(record["image"], json!({"kind": "managed", "id": ID}));
        assert!(record.get("image_url").is_none());
        session.steps[0].generated_instance = Some(legacy_record());
        let revision = session.revision;
        let raw = to_string(&session).unwrap();
        let restored = decode_stored_session(session.id.as_str(), &raw).unwrap();
        assert_eq!(restored.revision, revision);
        let restored_record: Value =
            from_str(restored.steps[0].generated_instance.as_deref().unwrap()).unwrap();
        assert_eq!(restored_record, record);
        let encoded = encode_stored_session(&session).unwrap();
        assert!(!encoded.contains("http://127.0.0.1:1431"));
        assert_eq!(
            decode_stored_session(session.id.as_str(), &encoded).unwrap(),
            restored
        );
    }
}
