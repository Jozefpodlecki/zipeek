use crate::native::QueryParameters;
use crate::refinement::*;
use std::collections::BTreeMap;
use serde::Deserialize;
use zipeek_data_protocol::*;
use serde_json::{Value, json};

use super::{NativeRefinementError, RefinementRepository, error::invalid, sql};

#[derive(Deserialize)]
struct QueueCapabilityRow {
    capability: RefinementCapability,
    state: String,
    count: u64,
}

fn queue_counts(counts: BTreeMap<String, u64>) -> Vec<QueueStateCount> {
    counts
        .into_iter()
        .map(|(state, count)| QueueStateCount { state, count })
        .collect()
}

#[derive(Deserialize)]
struct SenseRow {
    id: u32,
    definition: Option<String>,
    definition_zh: Option<String>,
    usage_note: Option<String>,
}

#[derive(Deserialize)]
struct GlossRow {
    gloss: String,
}

#[derive(Deserialize)]
struct CategoryRow {
    category_id: u32,
}

#[derive(Deserialize)]
struct CodeRow<T> {
    code: T,
}

#[derive(Deserialize)]
struct RegionRow {
    region: String,
}

impl RefinementRepository<'_> {
    pub(super) fn senses(&self, entry_id: u32) -> Result<Vec<SenseRevision>, NativeRefinementError> {
        let mut result = Vec::new();
        for row in self.read::<SenseRow>(sql::ENTRY_SENSES, QueryParameters::new(&[&entry_id]))? {
            let id = row.id;
            let glosses = self.read::<GlossRow>(sql::SENSE_GLOSSES, QueryParameters::new(&[&id]))?
                .into_iter().map(|row| row.gloss).collect();
            let parts_of_speech = self.read::<CodeRow<GrammaticalClass>>(sql::SENSE_POS, QueryParameters::new(&[&id]))?
                .into_iter().map(|row| row.code).collect();
            let category_ids = self.read::<CategoryRow>(sql::SENSE_CATEGORIES, QueryParameters::new(&[&id]))?
                .into_iter().map(|row| row.category_id).collect();
            let qualifiers = self.read::<CodeRow<UsageQualifier>>(sql::SENSE_QUALIFIERS, QueryParameters::new(&[&id]))?
                .into_iter().map(|row| row.code).collect();
            let regions = self.read::<RegionRow>(sql::SENSE_REGIONS, QueryParameters::new(&[&id]))?
                .into_iter().map(|row| row.region).collect();
            result.push(SenseRevision {
                id: Some(id),
                glosses,
                definition: row.definition,
                definition_zh: row.definition_zh,
                usage_note: row.usage_note,
                parts_of_speech,
                category_ids,
                qualifiers,
                regions,
            });
        }
        Ok(result)
    }

    pub(super) fn entry(&self, entry_id: u32) -> Result<Value, NativeRefinementError> {
        let entry = self.one(sql::ENTRY_DETAILS, QueryParameters::new(&[&entry_id]))?;
        let senses = self.senses(entry_id)?;
        let forms = self.rows(sql::ENTRY_FORMS, QueryParameters::new(&[&entry_id]))?;
        let relations = self.rows(sql::ENTRY_RELATIONS, QueryParameters::new(&[&entry_id]))?;
        let evidence = self.rows(sql::ENTRY_EVIDENCE, QueryParameters::new(&[&entry_id]))?;
        Ok(
            json!({"entry":entry,"senses":senses,"forms":forms,"relations":relations,"evidence":evidence}),
        )
    }

    pub(super) fn status(&self) -> Result<Value, NativeRefinementError> {
        let rows = self.read::<QueueCapabilityRow>(sql::JOB_STATES, QueryParameters::EMPTY)?;
        let mut aggregate = BTreeMap::<String, u64>::new();
        let mut by_capability = BTreeMap::<RefinementCapability, BTreeMap<String, u64>>::new();
        for row in rows {
            *aggregate.entry(row.state.clone()).or_default() += row.count;
            *by_capability.entry(row.capability).or_default().entry(row.state).or_default() += row.count;
        }
        let capability_states: Vec<_> = by_capability
            .into_iter()
            .map(|(capability, counts)| CapabilityQueueStatus {
                capability,
                states: queue_counts(counts),
            })
            .collect();
        let states = queue_counts(aggregate);
        let totals = self.one(sql::JOB_TOTALS, QueryParameters::EMPTY)?;
        let difficulty_coverage = self.difficulty_coverage()?;
        let visual_rows: Vec<crate::dictionary::VisualCoverage> = crate::dictionary::decode_visual_rows(self.read(crate::dictionary::VISUAL_COVERAGE_SQL, QueryParameters::new(&[&zipeek_data_protocol::visual::VISUAL_METHODOLOGY_ID, &zipeek_data_protocol::visual::VISUAL_METHODOLOGY_VERSION]))?)?;
        let visual_coverage = visual_rows.into_iter().next();
        Ok(json!({"available":true,"initialized":true,"states":states,"capability_states":capability_states,"totals":totals,"difficulty_coverage":difficulty_coverage,"visual_coverage":visual_coverage}))
    }

    pub(super) fn history(&self, request: HistoryRequest) -> Result<Value, NativeRefinementError> {
        if request.view == HistoryView::Events {
            return self.event_history(request);
        }
        if let Some(target) = request.target {
            return self.job_details(&target, request.capability);
        }
        if request.query.len() > 120 {
            return Err(invalid("history query exceeds 120 bytes"));
        }
        let limit = request.limit.clamp(1, MAX_HISTORY_PAGE_SIZE);
        let query = sql::history(request.view).ok_or_else(|| invalid("event history must use event query"))?;
        let mut jobs = self.rows(
            &query,
            QueryParameters::new(&[
                &request.query,
                &request.state,
                &(limit + 1),
                &request.offset,
                &request.capability.map(|stage| stage.code().to_owned()),
            ]),
        )?;
        let has_more = jobs.len() > limit as usize;
        jobs.truncate(limit as usize);
        Ok(json!({"jobs":jobs,"attempts":[],"changes":[],"events":[],"has_more":has_more}))
    }

    fn event_history(&self, request: HistoryRequest) -> Result<Value, NativeRefinementError> {
        if request.query.len() > 120 || request.state.as_ref().is_some_and(|stage| stage.len() > 64)
            || request.target.as_ref().is_some_and(|target| target.is_empty() || target.len() > 120) {
            return Err(invalid("invalid refinement event filter"));
        }
        let limit = request.limit.clamp(1, MAX_HISTORY_PAGE_SIZE);
        let mut events = self.rows(
            sql::EVENT_HISTORY,
            QueryParameters::new(&[
                &request.target,
                &request.query,
                &request.state,
                &(limit + 1),
                &request.offset,
                &request.capability.map(|stage| stage.code().to_owned()),
            ]),
        )?;
        let has_more = events.len() > limit as usize;
        events.truncate(limit as usize);
        Ok(json!({"jobs":[],"attempts":[],"changes":[],"events":events,"has_more":has_more}))
    }

    fn job_details(
        &self,
        target: &str,
        capability: Option<RefinementCapability>,
    ) -> Result<Value, NativeRefinementError> {
        if target.is_empty() || target.len() > 120 {
            return Err(invalid("invalid refinement target"));
        }
        let capability_code = capability.map(|value| value.code().to_owned());
        let jobs = self.rows(
            sql::JOB_DETAILS,
            QueryParameters::new(&[&target, &capability_code]),
        )?;
        if jobs.is_empty() {
            return Ok(serde_json::to_value(RefinementHistory::default())?);
        }
        let attempts = self.rows(sql::JOB_ATTEMPTS, QueryParameters::new(&[&target]))?;
        let changes = self.rows(sql::JOB_CHANGES, QueryParameters::new(&[&target]))?;
        let events = self.rows(sql::JOB_EVENTS, QueryParameters::new(&[&target]))?;
        let difficulty_assessment = self.difficulty_details(target)?;
        Ok(json!({"jobs":jobs,"attempts":attempts,"changes":changes,"events":events,"has_more":false,"difficulty_assessment":difficulty_assessment}))
    }
}
