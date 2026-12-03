#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventPersistence {
    PracticeRecords(usize),
    GameRecords(usize),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordingAudit {
    pub practice_events: usize,
    pub practice_records: usize,
    pub verified_practice_records: usize,
    pub study_set_records: usize,
    pub verified_study_set_records: usize,
    pub game_records: usize,
    pub verified_game_records: usize,
    pub missing_game_events: usize,
    pub observation_records: usize,
    pub verified_observation_records: usize,
    pub projection_records: usize,
}
impl RecordingAudit {
    pub fn observe(&mut self, result: EventPersistence) {
        match result {
            EventPersistence::PracticeRecords(count) => {
                self.practice_events += 1;
                self.practice_records += count;
            }
            EventPersistence::GameRecords(count) => self.game_records += count,
        }
    }
    pub const fn has_discrepancies(&self) -> bool {
        self.missing_game_events > 0
            || self.practice_records != self.verified_practice_records
            || self.game_records != self.verified_game_records
            || self.study_set_records != self.verified_study_set_records
    }
}
