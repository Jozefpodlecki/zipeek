use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use zipeek_data_protocol::{LexicalEntryId, SenseId};
use zipeek_data_protocol::visual::*;

use super::{DbError, DuckDb};
use crate::dictionary::*;

impl DuckDb {
    async fn read_visual<T: DeserializeOwned>(&self, sql: &str, parameters: Vec<Value>) -> Result<Vec<T>, DbError> {
        let rows: Vec<VisualPayloadRow> = self.query(sql, parameters).await?;
        decode_visual_rows(rows).map_err(|error| DbError::Decode(error.to_string()))
    }

    pub async fn visual_assessments(&self, entry_id: LexicalEntryId, sense_id: Option<SenseId>) -> Result<Vec<VisualAssessmentDetails>, DbError> {
        self.read_visual(&visual_assessments_sql(), vec![
            json!(VISUAL_METHODOLOGY_ID), json!(VISUAL_METHODOLOGY_VERSION),
            json!(entry_id.get()), json!(sense_id.map(SenseId::get)),
        ]).await
    }

    pub async fn visual_families(&self, query: &VisualFamilySearch) -> Result<Vec<VisualFamily>, DbError> {
        self.read_visual(&visual_family_search_sql(), vec![json!(query.text()), json!(VISUAL_FAMILY_SEARCH_LIMIT)]).await
    }

    pub async fn visual_coverage(&self) -> Result<Option<VisualCoverage>, DbError> {
        let mut rows = self.read_visual(VISUAL_COVERAGE_SQL, vec![json!(VISUAL_METHODOLOGY_ID), json!(VISUAL_METHODOLOGY_VERSION)]).await?;
        if rows.len() > 1 {
            return Err(DbError::Decode("duplicate visual coverage".into()));
        }
        Ok(rows.pop())
    }

    pub async fn visual_methodology(&self) -> Result<Option<VisualMethodology>, DbError> {
        let mut rows = self.read_visual(VISUAL_METHODOLOGY_SQL, vec![json!(VISUAL_METHODOLOGY_ID), json!(VISUAL_METHODOLOGY_VERSION)]).await?;
        if rows.len() > 1 {
            return Err(DbError::Decode("duplicate visual methodology".into()));
        }
        Ok(rows.pop())
    }
}
