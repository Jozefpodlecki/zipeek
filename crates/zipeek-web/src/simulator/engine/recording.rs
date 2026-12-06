#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventPersistence {
    PracticeRecords(usize),
    GameRecords(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordingSummary {
    pub practice_records: usize,
    pub study_set_records: usize,
    pub game_records: usize,
}

impl RecordingSummary {
    pub fn observe(&mut self, result: EventPersistence) {
        match result {
            EventPersistence::PracticeRecords(count) => self.practice_records += count,
            EventPersistence::GameRecords(count) => self.game_records += count,
        }
    }

    pub const fn total(self) -> usize {
        self.practice_records + self.game_records + self.study_set_records
    }
}
