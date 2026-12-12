use crate::contracts::HistoryRow;
use std::vec::IntoIter;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryRows(Vec<HistoryRow>);

impl HistoryRows {
    pub(super) fn new(rows: Vec<HistoryRow>) -> Self {
        Self(rows)
    }

    pub fn as_slice(&self) -> &[HistoryRow] {
        &self.0
    }

    pub fn into_vec(self) -> Vec<HistoryRow> {
        self.0
    }
}

impl IntoIterator for HistoryRows {
    type Item = HistoryRow;
    type IntoIter = IntoIter<HistoryRow>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
