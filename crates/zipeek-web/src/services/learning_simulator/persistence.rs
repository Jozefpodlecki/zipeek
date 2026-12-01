use thiserror::Error;
use web_sys::Document;
use zipeek_services::database::DatabaseService;
use zipeek_simulator::{CancellationToken,SimulationEvent,SimulationEventKind};
use crate::services::learning_history;
use super::{evidence::encode_practice_event,identity::SimulatorCatalogue};

#[derive(Debug,Error,PartialEq,Eq)]
pub enum EventPersistenceError {
    #[error("Simulation stopped")] Cancelled,
    #[error("Cannot encode simulated event {sequence}: {reason}")] Encoding {sequence:usize,reason:String},
    #[error("Cannot save simulated event {sequence}: {reason}")] Storage {sequence:usize,reason:String},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EventPersistence {PracticeRecords(usize),GameRecords(usize)}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RecordingAudit {
    pub practice_events:usize,pub practice_records:usize,pub verified_practice_records:usize,
    pub study_set_records:usize,pub verified_study_set_records:usize,
    pub game_records:usize,pub verified_game_records:usize,pub missing_game_events:usize,
    pub observation_records:usize,pub verified_observation_records:usize,pub projection_records:usize,
}
impl RecordingAudit {
    pub fn observe(&mut self,result:EventPersistence) {match result {EventPersistence::PracticeRecords(count)=>{self.practice_events+=1;self.practice_records+=count;},EventPersistence::GameRecords(count)=>self.game_records+=count}}
    pub const fn has_discrepancies(&self)->bool {self.missing_game_events>0 || self.practice_records!=self.verified_practice_records || self.game_records!=self.verified_game_records || self.study_set_records!=self.verified_study_set_records}
}

pub async fn persist_event(database:&DatabaseService,document:&Document,seed:u64,event:SimulationEvent<'_>,catalogue:&SimulatorCatalogue,cancellation:&CancellationToken)->Result<EventPersistence,EventPersistenceError> {
    if cancellation.is_cancelled(){return Err(EventPersistenceError::Cancelled);}
    let sequence=event.sequence.index();
    let rows=encode_practice_event(seed,event,catalogue).map_err(|reason|EventPersistenceError::Encoding{sequence,reason})?;
    let count=rows.len();
    for record in rows {
        if cancellation.is_cancelled(){return Err(EventPersistenceError::Cancelled);}
        learning_history::commit(database,document,&record.session_id,&record.evidence).await.map_err(|reason|EventPersistenceError::Storage{sequence,reason})?;
    }
    Ok(match event.kind {SimulationEventKind::PracticeCompleted(_)=>EventPersistence::PracticeRecords(count),SimulationEventKind::GameCompleted(_)=>EventPersistence::GameRecords(count)})
}

