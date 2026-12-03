use serde_json::Value;
use web_sys::Document;
use zipeek_db::{contracts::HistoryRow, learning::queries::LearningQuery, wasm::PersonalLearningHistory, PracticeOutcomeSummary};
use zipeek_pedagogy::learning::LearningEvent;
use zipeek_services::database::DatabaseService;
use crate::platform::database::queries::backend;
use crate::platform::database::queries::backend::DatabaseBackend;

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


pub(crate) async fn export_database(environment: &crate::app::environment::AppEnvironment) -> Result<Vec<u8>, String> {
    environment.word_sets.export_database().await
}

pub(crate) async fn wipe_progress(environment: &crate::app::environment::AppEnvironment) -> Result<(), String> {
    let inventory = environment.practice_sessions.recoverable_sessions()
        .map_err(|error| format!("Cannot inspect saved Practice sessions: {error:?}"))?;
    if !inventory.sessions.is_empty() || inventory.invalid_records != 0 {
        return Err("Finish or discard saved Practice sessions before wiping learning progress".into());
    }
    ensure_no_other_app_window(&environment.window).await?;
    let database = environment.services.database();
    if backend::selected()? == DatabaseBackend::Native {
        database.erase_learning_progress().await.map_err(|error| error.to_string())?;
    } else {
        PersonalLearningHistory::new(environment.document.clone()).erase_progress().await.map_err(|error| error.to_string())?;
    }
    let observations = crate::practice::observations::erase(&environment.local_storage);
    let courses = crate::courses::lessons::progress::CourseProgressStore::new(environment.local_storage.clone()).clear();
    environment.notifications.learning.publish();
    match (observations, courses) {
        (Ok(()), Ok(())) => Ok(()),
        (observations, courses) => Err(format!(
            "Database progress was cleared, but local cleanup was incomplete. Retry the wipe. {} {}",
            observations.err().unwrap_or_default(), courses.err().unwrap_or_default()
        )),
    }
}

async fn ensure_no_other_app_window(window: &web_sys::Window) -> Result<(), String> {
    use crate::app::reset::browser::call;
    use crate::app::reset::browser::property;
    use crate::app::reset::browser::wait;
    use js_sys::Array;
    let locks = property(window.navigator().as_ref(), "locks")?;
    if !locks.is_object() {
        return Err("This browser cannot check for other Zipeek windows".into());
    }
    let snapshot = wait(call(&locks, "query", &[])?).await?;
    let held = Array::from(&property(&snapshot, "held")?);
    let app_sessions = held.iter().filter(|lock| {
        property(lock, "name").ok().and_then(|name| name.as_string()).as_deref() == Some("zipeek-app-storage-session")
    }).count();
    if app_sessions != 1 {
        return Err("Close other Zipeek tabs or windows before wiping learning progress".into());
    }
    Ok(())
}
