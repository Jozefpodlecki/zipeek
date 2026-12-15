use serde::de::DeserializeOwned;
use zipeek_data_protocol::{LexicalEntryId, SenseId};
use zipeek_data_protocol::visual::*;

use super::{DatabaseSession, QueryParameters, RowError};
use crate::dictionary::*;

impl DatabaseSession<'_> {
    fn read_visual<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: QueryParameters<'_>,
        limit: Option<usize>,
    ) -> Result<Vec<T>, RowError> {
        Ok(decode_visual_rows(self.read_rows(sql, parameters, limit)?)?)
    }

    pub fn visual_assessments(
        &self,
        entry_id: LexicalEntryId,
        sense_id: Option<SenseId>,
    ) -> Result<Vec<VisualAssessmentDetails>, RowError> {
        self.read_visual(&visual_assessments_sql(), QueryParameters::new(&[
            &VISUAL_METHODOLOGY_ID, &VISUAL_METHODOLOGY_VERSION,
            &entry_id.get(), &sense_id.map(SenseId::get),
        ]), None)
    }

    pub fn visual_families(&self, query: &VisualFamilySearch) -> Result<Vec<VisualFamily>, RowError> {
        self.read_visual(&visual_family_search_sql(), QueryParameters::new(&[
            &query.text(), &(VISUAL_FAMILY_SEARCH_LIMIT as u32),
        ]), Some(VISUAL_FAMILY_SEARCH_LIMIT))
    }

    pub fn visual_coverage(&self) -> Result<Option<VisualCoverage>, RowError> {
        let mut rows = self.read_visual(VISUAL_COVERAGE_SQL, QueryParameters::new(&[
            &VISUAL_METHODOLOGY_ID, &VISUAL_METHODOLOGY_VERSION,
        ]), Some(1))?;
        Ok(rows.pop())
    }

    pub fn visual_methodology(&self) -> Result<Option<VisualMethodology>, RowError> {
        let mut rows = self.read_visual(VISUAL_METHODOLOGY_SQL, QueryParameters::new(&[
            &VISUAL_METHODOLOGY_ID, &VISUAL_METHODOLOGY_VERSION,
        ]), Some(1))?;
        Ok(rows.pop())
    }
}
