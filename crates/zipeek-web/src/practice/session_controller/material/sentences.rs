use std::collections::BTreeMap;
use zipeek_application::practice::{BuilderSentenceSnapshot, MaterialResolution, SentenceSnapshot};
use zipeek_application::practice::session::prepare_launch_sentences;
use zipeek_db::sentence_bank::{SentenceBankQuery, SentenceBankResponse, SentenceRecord};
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
    let records = resolve_records(database, &draft.material.sentences).await?;
    Ok(Some(prepare_launch_sentences(records, draft)?))
}

pub(super) async fn resolve_builder(
    database: &DatabaseService,
    draft: &PracticeDraft,
    resolution: &mut MaterialResolution,
) -> Result<(), SessionLaunchError> {
    if !draft.has_exercise("sentence-builder") {
        return Ok(());
    }
    let Some(source) = draft.material.builder_sentences.saved() else {
        return Ok(());
    };
    let owned;
    let records = if draft.uses_saved_sentences() && source == &draft.material.sentences {
        resolution.sentences.as_ref().ok_or_else(|| SessionLaunchError::SentenceMaterial("Shared sentence snapshot is unavailable".into()))?
    } else {
        owned = SentenceSnapshot::new(resolve_records(database, source).await?)
            .map_err(SessionLaunchError::SentenceMaterial)?;
        &owned
    };
    let matching = records.records().len();
    let prepared = BuilderSentenceSnapshot::prepare(records).map_err(SessionLaunchError::SentenceMaterial)?;
    resolution.matching_builder_sentences = Some(matching);
    resolution.add_candidates("sentence-builder".to_owned(), prepared.as_ref().map_or(0, BuilderSentenceSnapshot::len), 1);
    resolution.builder_sentences = prepared;
    Ok(())
}

async fn resolve_records(
    database: &DatabaseService,
    source: &SentenceSource,
) -> Result<Vec<SentenceRecord>, SessionLaunchError> {
    let set_ids = match source {
        SentenceSource::PersonalSet(id) => vec![Some(id.to_string())],
        SentenceSource::PersonalSets(ids) if !ids.is_empty() && ids.len() <= 32 => {
            ids.iter().map(|id| Some(id.to_string())).collect()
        }
        SentenceSource::PersonalSets(_) => {
            return Err(SessionLaunchError::SentenceMaterial(
                "Choose 1–32 Sentence Sets".into(),
            ));
        }
        SentenceSource::AllSaved => vec![None],
        SentenceSource::GeneratedFromVocabulary => return Err(SessionLaunchError::SentenceMaterial("Select a saved sentence source".into())),
    };
    let mut unique = BTreeMap::new();
    for set_id in set_ids {
        let response = database
            .sentence_bank_query(SentenceBankQuery::PracticeSentences { set_id })
            .await
            .map_err(SessionLaunchError::SentenceRepository)?;
        let SentenceBankResponse::Sentences(records) = response else {
            return Err(SessionLaunchError::SentenceMaterial(
                "Unexpected database response".into(),
            ));
        };
        if records.is_empty() {
            return Err(SessionLaunchError::SentenceMaterial(
                "A selected Sentence Set contains no eligible sentences".into(),
            ));
        }
        for record in records {
            if unique
                .get(&record.id)
                .is_some_and(|previous| previous != &record)
            {
                return Err(SessionLaunchError::SentenceMaterial(
                    "Sentence changed while material was being resolved; retry".into(),
                ));
            }
            unique.insert(record.id.clone(), record);
        }
    }
    Ok(unique.into_values().collect())
}
