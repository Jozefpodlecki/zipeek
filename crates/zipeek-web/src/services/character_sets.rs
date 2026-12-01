use std::{cell::Cell,collections::BTreeSet,rc::Rc};
use chrono::Utc;
use web_sys::Document;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_db::{contracts::HistoryRow,learning::queries::LearningQuery};
use zipeek_pedagogy::learning::{EventId,LearningEvent,LearningEventKind,RecordingSource,EVIDENCE_VERSION};
use zipeek_services::database::DatabaseService;
use crate::{hooks::{use_app_environment,use_database_status},contexts::database::DatabaseStatus,components::learning_simulator_task::SimulatorTaskContext};
use super::{learning_history,learning_time};
pub use zipeek_pedagogy::learning::study_sets::{CharacterStudySet,StudyItem,StudyKind,validate};

pub fn decode(raw:&str)->Result<Vec<CharacterStudySet>,String> {
    let sets:Vec<CharacterStudySet>=serde_json::from_str(raw).map_err(|error|format!("Invalid study sets: {error}"))?;
    validate(&sets)?;Ok(sets)
}

pub async fn read(database:&DatabaseService,document:&Document)->Result<Vec<CharacterStudySet>,String> {
    let mut sets=Vec::new();let mut seen=BTreeSet::new();let mut before=None;
    loop {
        let values=learning_history::query(database,document,LearningQuery::Collections {before:before.clone()}).await?;
        if values.is_empty(){break;}
        for value in values {
            let row:HistoryRow=serde_json::from_value(value).map_err(|error|error.to_string())?;
            let event=LearningEvent::decode(&row.evidence).map_err(|error|error.to_string())?;
            before=Some((event.completed_at.utc_ms,event.id.0));
            if let LearningEventKind::StudySet(set)=event.activity {if seen.insert(set.id.clone()){sets.push(set);}}
        }
        if sets.len()>4000 {return Err("Too many study sets".into());}
    }
    validate(&sets)?;Ok(sets)
}

pub async fn acquire(database:&DatabaseService,document:&Document,set:CharacterStudySet)->Result<Vec<CharacterStudySet>,String> {
    validate(std::slice::from_ref(&set))?;
    let id=format!("study-set:{}",set.id);
    let existing=learning_history::query(database,document,LearningQuery::Event {id:id.clone()}).await?;
    if existing.is_empty() {
        let now=Utc::now().timestamp_millis();
        let event=LearningEvent {version:EVIDENCE_VERSION,id:EventId(id),started_at_ms:Some(now),completed_at:learning_time::capture(now)?,source:RecordingSource::Learner,context:None,activity:LearningEventKind::StudySet(set)};
        learning_history::commit(database,document,&event.id.0,&event.encode().map_err(|error|error.to_string())?).await?;
    }else {
        let row:HistoryRow=serde_json::from_value(existing[0].clone()).map_err(|error|error.to_string())?;
        let event=LearningEvent::decode(&row.evidence).map_err(|error|error.to_string())?;
        if !matches!(event.activity,LearningEventKind::StudySet(ref saved) if saved==&set){return Err("Existing study-set identity conflicts with this collection".into());}
    }
    read(database,document).await
}

#[hook]
pub fn use_character_study_sets()->UseStateHandle<Option<Result<Vec<CharacterStudySet>,String>>> {
    let environment=use_app_environment();let database_status=use_database_status();
    let phase=use_context::<SimulatorTaskContext>().map(|context|context.state.phase);
    let state=use_state(||None);let revision=use_state(||0u32);
    {let revision=revision.clone();let notifications=environment.notifications.learning.clone();use_effect_with((),move |_|{let subscription=notifications.subscribe(move||revision.set(revision.wrapping_add(1)));move||drop(subscription)});}
    {let state=state.clone();let database=environment.services.database();let document=environment.document.clone();use_effect_with((database_status,phase,*revision),move |(status,_,_)|{
        let alive=Rc::new(Cell::new(true));
        match status {
            DatabaseStatus::Ready(_)=>{let active=alive.clone();state.set(None);spawn_local(async move{let result=read(&database,&document).await;if active.get(){state.set(Some(result));}});}
            DatabaseStatus::Failed(error)=>state.set(Some(Err(error.clone()))),DatabaseStatus::Loading=>state.set(None),
        }
        move||alive.set(false)
    });}
    state
}


