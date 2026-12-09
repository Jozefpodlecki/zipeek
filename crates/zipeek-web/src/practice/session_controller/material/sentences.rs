use crate::practice::session_store::SentenceSnapshot;
use zipeek_ai_protocol::saved_sentence_exercises::prepare_translation;
use zipeek_db::sentence_bank::{SentenceBankQuery, SentenceBankResponse};
use zipeek_exercises::material::SentenceSource;
use zipeek_exercises::practice_draft::{PracticeDraft, TranslationDirection};
use zipeek_exercises::translation::TranslationDirection as ExerciseTranslationDirection;
use zipeek_services::database::DatabaseService;

use super::super::SessionLaunchError;

pub(super) async fn resolve(
    database: &DatabaseService,
    draft: &PracticeDraft,
) -> Result<Option<SentenceSnapshot>, SessionLaunchError> {
    if !draft.uses_saved_sentences() {
        return Ok(None);
    }
    let set_id = match &draft.sentence_source {
        SentenceSource::PersonalSet(id) => Some(id.to_string()),
        SentenceSource::AllSaved => None,
        SentenceSource::GeneratedFromVocabulary => return Ok(None),
    };
    let response = database
        .sentence_bank_query(SentenceBankQuery::PracticeSentences { set_id })
        .await
        .map_err(SessionLaunchError::SentenceRepository)?;
    let SentenceBankResponse::Sentences(records) = response else {
        return Err(SessionLaunchError::SentenceMaterial(
            "Unexpected database response".to_owned(),
        ));
    };
    let snapshot =
        SentenceSnapshot::new(records).map_err(SessionLaunchError::SentenceMaterial)?;
    if draft.has_exercise("sentence-translation") {
        let directions = match draft.translation.direction {
            TranslationDirection::ChineseToEnglish => {
                &[ExerciseTranslationDirection::ChineseToEnglish][..]
            }
            TranslationDirection::EnglishToChinese => {
                &[ExerciseTranslationDirection::EnglishToChinese][..]
            }
            TranslationDirection::Mixed => &[
                ExerciseTranslationDirection::ChineseToEnglish,
                ExerciseTranslationDirection::EnglishToChinese,
            ][..],
        };
        for direction in directions {
            let eligible = snapshot.records().iter().any(|record| {
                record.material().is_ok_and(|material| {
                    prepare_translation(material.content(), *direction).is_ok()
                })
            });
            if !eligible {
                return Err(SessionLaunchError::SentenceMaterial(
                    "No saved sentence fits the selected translation direction and word-bank limits".to_owned(),
                ));
            }
        }
    }
    Ok(Some(snapshot))
}
