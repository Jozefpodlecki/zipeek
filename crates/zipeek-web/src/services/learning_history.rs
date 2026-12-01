use serde_json::Value;
use web_sys::Document;
use zipeek_db::{contracts::HistoryRow, learning::queries::LearningQuery, wasm::PersonalLearningHistory, PracticeOutcomeSummary};
use zipeek_pedagogy::learning::LearningEvent;
use zipeek_services::database::DatabaseService;
use super::database::backend::{self, DatabaseBackend};

pub async fn commit(database: &DatabaseService, document: &Document, id: &str,evidence: &str) -> Result<(), String> {
    let event = LearningEvent::decode(evidence).map_err(|error| error.to_string())?;
    if event.id.0 != id { return Err("Mismatched learning event identity".into()); }
    if backend::selected()? == DatabaseBackend::Native {
        database.commit_history(id,evidence).await.map_err(|error| error.to_string())
    } else {
        PersonalLearningHistory::new(document.clone()).commit(id,evidence).await.map_err(|error| error.to_string())
    }
}

pub async fn query(database: &DatabaseService,document: &Document,query: LearningQuery) -> Result<Vec<Value>,String> {
    query.plan()?;
    if backend::selected()? == DatabaseBackend::Native {
        database.learning_query(query).await.map_err(|error| error.to_string())
    } else {
        PersonalLearningHistory::new(document.clone()).query(query).await.map_err(|error| error.to_string())
    }
}

pub async fn recorded_rows(database: &DatabaseService,document: &Document) -> Result<Vec<HistoryRow>,String> {
    let mut result = Vec::new();
    let mut before = None;
    loop {
        let values = query(database,document,LearningQuery::Evidence { before: before.clone() }).await?;
        if values.is_empty() { break; }
        let page = values.into_iter().map(serde_json::from_value::<HistoryRow>).collect::<Result<Vec<_>,_>>().map_err(|error| error.to_string())?;
        let last = page.last().ok_or("Empty evidence page")?;
        let event = LearningEvent::decode(&last.evidence).map_err(|error| error.to_string())?;
        before = Some((event.completed_at.utc_ms,event.id.0));
        result.extend(page);
    }
    Ok(result)
}

pub async fn summary(database: &DatabaseService,document: &Document) -> Result<PracticeOutcomeSummary,String> {
    let rows = recorded_rows(database,document).await?;
    PracticeOutcomeSummary::from_evidence_rows(rows.iter().map(|row| (row.session_id.as_str(),row.evidence.as_str()))).map_err(|error| error.to_string())
}

pub async fn count(database: &DatabaseService,document: &Document) -> Result<u64,String> {
    let rows = query(database,document,LearningQuery::Overview { period: Default::default() }).await?;
    rows.first().and_then(|row| row["sessions"].as_u64()).ok_or_else(|| "Invalid saved session count".into())
}

pub async fn erase(database: &DatabaseService,document: &Document) -> Result<(),String> {
    if backend::selected()? == DatabaseBackend::Native {
        database.erase_history().await.map_err(|error| error.to_string())
    } else {
        PersonalLearningHistory::new(document.clone()).erase().await.map_err(|error| error.to_string())
    }
}
