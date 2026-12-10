use zipeek_application::practice::SentenceSnapshot;
use zipeek_application::practice::session::prepare_launch_sentences;
use zipeek_db::sentence_bank::{SentenceBankQuery, SentenceBankResponse};
use zipeek_exercises::material::SentenceSource;
use zipeek_exercises::practice_draft::PracticeDraft;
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
    Ok(Some(prepare_launch_sentences(records, draft)?))
}
