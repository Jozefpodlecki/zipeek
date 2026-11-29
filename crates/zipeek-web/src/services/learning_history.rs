use zipeek_db::contracts::HistoryRow;

use super::database::backend::{self, DatabaseBackend};
use web_sys::Document;
use zipeek_db::{PracticeOutcomeSummary, wasm::PersonalLearningHistory};
use zipeek_services::database::DatabaseService;

pub async fn commit(
    database: &DatabaseService,
    document: &Document,
    session_id: &str,
    evidence: &str,
) -> Result<(), String> {
    if backend::selected()? == DatabaseBackend::Native {
        database
            .commit_history(session_id, evidence)
            .await
            .map_err(|error| error.to_string())
    } else {
        PersonalLearningHistory::new(document.clone())
            .commit(session_id, evidence)
            .await
            .map_err(|error| error.to_string())
    }
}

pub async fn recorded_rows(
    database: &DatabaseService,
    document: &Document,
) -> Result<Vec<HistoryRow>, String> {
    let rows = if backend::selected()? == DatabaseBackend::Native {
        database
            .history_rows()
            .await
            .map_err(|error| error.to_string())?
    } else {
        PersonalLearningHistory::new(document.clone())
            .recorded_rows()
            .await
            .map(|rows| rows.into_vec())
            .map_err(|error| error.to_string())?
    };
    if rows.len() > 100_000 {
        return Err("Too many saved Practice sessions".into());
    }
    PracticeOutcomeSummary::from_evidence_rows(
        rows.iter()
            .map(|row| (row.session_id.as_str(), row.evidence.as_str())),
    )
    .map_err(|error| error.to_string())?;
    Ok(rows)
}

pub async fn summary(
    database: &DatabaseService,
    document: &Document,
) -> Result<PracticeOutcomeSummary, String> {
    if backend::selected()? == DatabaseBackend::Native {
        let rows = database
            .history_rows()
            .await
            .map_err(|error| error.to_string())?;
        if rows.len() > 100_000 {
            return Err("Too many native Practice sessions for summary".into());
        }
        PracticeOutcomeSummary::from_evidence_rows(
            rows.iter()
                .map(|row| (row.session_id.as_str(), row.evidence.as_str())),
        )
        .map_err(|error| error.to_string())
    } else {
        PersonalLearningHistory::new(document.clone())
            .recorded_outcome_summary()
            .await
            .map_err(|error| error.to_string())
    }
}

pub async fn count(database: &DatabaseService, document: &Document) -> Result<u64, String> {
    if backend::selected()? == DatabaseBackend::Native {
        Ok(database
            .history_rows()
            .await
            .map_err(|error| error.to_string())?
            .len() as u64)
    } else {
        PersonalLearningHistory::new(document.clone())
            .recorded_session_count()
            .await
            .map_err(|error| error.to_string())
    }
}

pub async fn erase(database: &DatabaseService, document: &Document) -> Result<(), String> {
    if backend::selected()? == DatabaseBackend::Native {
        database
            .erase_history()
            .await
            .map_err(|error| error.to_string())
    } else {
        PersonalLearningHistory::new(document.clone())
            .erase()
            .await
            .map_err(|error| error.to_string())
    }
}
