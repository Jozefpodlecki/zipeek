use serde::{Deserialize, de::DeserializeOwned};
use zipeek_core::cedict::normalize_pronunciation;
use zipeek_data_protocol::*;
use zipeek_data_protocol::visual::*;

use crate::dictionary::*;
use crate::native::QueryParameters;
use super::super::{NativeRefinementError, RefinementRepository, error::invalid, sql as refinement_sql};
use super::sql;

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct VisualResearch {
    pub entry: LexicalEntry,
    pub methodology: VisualMethodology,
    pub input_sha256: String,
    pub revision: u64,
    pub existing: Option<VisualAssessmentDetails>,
    pub input: serde_json::Value,
    pub discovery: serde_json::Value,
    pub family_ids: Vec<String>,
}

#[derive(Deserialize)]
struct DigestRow {
    digest: String,
}

#[derive(Deserialize)]
struct RevisionRow {
    revision: u64,
}


impl RefinementRepository<'_> {
    pub(super) fn visual_digest(&self, bytes: &[u8]) -> Result<String, NativeRefinementError> {
        let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let row: DigestRow = self.read_one(sql::DIGEST, QueryParameters::new(&[&hex]))?;
        Ok(row.digest)
    }

    pub(super) fn visual_entry(
        &self,
        entry_id: LexicalEntryId,
        sense_id: SenseId,
    ) -> Result<LexicalEntry, NativeRefinementError> {
        self.read_one(sql::ENTRY, QueryParameters::new(&[&entry_id.get(), &sense_id.get()]))
    }

    pub(super) fn visual_input_digest(
        &self,
        entry: &LexicalEntry,
        sense_id: SenseId,
        methodology: &VisualMethodology,
    ) -> Result<String, NativeRefinementError> {
        let input = VisualInput::from_entry(entry, sense_id, methodology, normalize_pronunciation)?;
        self.visual_digest(&input.fingerprint_bytes())
    }

    pub(super) fn read_visual_records<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: QueryParameters<'_>,
    ) -> Result<Vec<T>, NativeRefinementError> {
        Ok(decode_visual_rows(self.read(sql, parameters)?)?)
    }

    pub(super) fn pinned_visual_methodology(&self) -> Result<VisualMethodology, NativeRefinementError> {
        let mut rows: Vec<VisualMethodology> = self.read_visual_records(VISUAL_METHODOLOGY_SQL, QueryParameters::new(&[
            &VISUAL_METHODOLOGY_ID, &VISUAL_METHODOLOGY_VERSION,
        ]))?;
        if rows.len() != 1 {
            return Err(invalid("expected one pinned visual methodology"));
        }
        let methodology = rows.pop().ok_or_else(|| invalid("missing visual methodology"))?;
        methodology.validate()?;
        if self.visual_digest(&methodology.definition_bytes())? != methodology.definition_sha256 {
            return Err(invalid("visual methodology fingerprint mismatch"));
        }
        Ok(methodology)
    }

    pub fn visual_research(
        &self,
        entry_id: LexicalEntryId,
        sense_id: SenseId,
    ) -> Result<VisualResearch, NativeRefinementError> {
        self.transaction(|| self.visual_research_in_transaction(entry_id, sense_id))
    }

    pub(super) fn visual_research_in_transaction(
        &self,
        entry_id: LexicalEntryId,
        sense_id: SenseId,
    ) -> Result<VisualResearch, NativeRefinementError> {
        let revision = self.read_one::<RevisionRow>(refinement_sql::ENTRY_REVISION,
            QueryParameters::new(&[&entry_id.get()]))?.revision;
        let methodology = self.pinned_visual_methodology()?;
        let entry = self.visual_entry(entry_id, sense_id)?;
        let input_sha256 = self.visual_input_digest(&entry, sense_id, &methodology)?;
        let mut rows: Vec<VisualAssessmentDetails> = self.read_visual_records(
            &visual_assessments_sql(), QueryParameters::new(&[
                &methodology.methodology_id, &methodology.version, &entry_id.get(), &Some(sense_id.get()),
            ]))?;
        if rows.len() > 1 {
            return Err(invalid("duplicate visual assessment"));
        }
        let mut existing = rows.pop();
        if let Some(assessment) = &mut existing {
            assessment.input_current = assessment.input_sha256 == input_sha256;
        }
        let input = VisualInput::from_entry(&entry, sense_id, &methodology, normalize_pronunciation)?;
        let mut families = std::collections::BTreeMap::new();
        for term in input.family_search_text().split_whitespace().filter(|word| word.chars().count() >= 3).take(4) {
            let query = VisualFamilySearch::new(term).map_err(invalid)?;
            for family in self.read_visual_records::<VisualFamily>(&visual_family_search_sql(), QueryParameters::new(&[&query.text(), &(VISUAL_FAMILY_SEARCH_LIMIT as u32)]))? {
                if families.len() < VISUAL_FAMILY_SEARCH_LIMIT {
                    families.insert(family.family_id.clone(), family);
                }
            }
        }
        let ids = serde_json::to_string(&families.keys().collect::<Vec<_>>())?;
        let representations = self.read_visual_records(&visual_representations_by_id_sql(),
            QueryParameters::new(&[&serde_json::to_string(&self.read::<serde_json::Value>(
                sql::DISCOVER_SUBJECT_IDS, QueryParameters::new(&[&ids]))?.iter()
                .filter_map(|row| row["representation_id"].as_str()).collect::<Vec<_>>())?]))?;
        let registry = VisualDataset { methodology: methodology.clone(), families: families.into_values().collect(), representations, assessments: Vec::new() };
        let discovered = registry.discover(&input)?;
        let family_ids = discovered.families.iter().map(|family| family.family_id.to_owned()).collect();
        let discovery = serde_json::to_value(&discovered)?;
        Ok(VisualResearch { entry, methodology, input_sha256, revision, existing, input: serde_json::to_value(&input)?, discovery, family_ids })
    }

}
