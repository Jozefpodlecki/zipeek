use crate::native::QueryParameters;
use crate::dictionary::{word_english_gloss_rows, word_summary_rows};
use crate::refinement::{Attribution, ChangeSummary, Claim, LexicalChangeSet, RefinementOutcome, SenseRevision};
use serde::Serialize;
use zipeek_data_protocol::EntryKind;
use serde_json::{Value, json};
use std::collections::BTreeSet;

use super::{NativeRefinementError, RefinementRepository, error::invalid, sql};

impl ChangeSummary {
    fn compare(before: &Value, after: &Value) -> Result<Self, NativeRefinementError> {
        let previous: Vec<SenseRevision> = serde_json::from_value(before["senses"].clone())?;
        let current: Vec<SenseRevision> = serde_json::from_value(after["senses"].clone())?;
        let mut summary = Self {
            classification_updated: before["entry"]["kind"] != after["entry"]["kind"]
                || before["entry"]["expression_subtype"] != after["entry"]["expression_subtype"],
            ..Self::default()
        };
        for sense in &current {
            let Some(old) = previous.iter().find(|old| old.id == sense.id) else {
                summary.senses_added += 1;
                continue;
            };
            summary.definitions_updated += u32::from(
                old.definition != sense.definition || old.definition_zh != sense.definition_zh,
            );
            summary.glosses_updated += u32::from(old.glosses != sense.glosses);
            summary.parts_of_speech_updated += u32::from(old.parts_of_speech != sense.parts_of_speech);
            summary.usage_notes_updated += u32::from(old.usage_note != sense.usage_note);
            summary.qualifiers_updated += u32::from(old.qualifiers != sense.qualifiers);
            summary.regions_updated += u32::from(old.regions != sense.regions);
            let old_categories: BTreeSet<_> = old.category_ids.iter().collect();
            let new_categories: BTreeSet<_> = sense.category_ids.iter().collect();
            summary.categories_added += new_categories.difference(&old_categories).count() as u32;
            summary.categories_removed += old_categories.difference(&new_categories).count() as u32;
        }
        Ok(summary)
    }
}

fn label(value: impl Serialize) -> Result<String, NativeRefinementError> {
    serde_json::to_value(value)
        ?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| invalid("invalid lexical label"))
}

fn validate(changes: &LexicalChangeSet) -> Result<(), NativeRefinementError> {
    if changes.entry_id == 0
        || changes.senses.is_empty()
        || changes.senses.len() > 32
        || changes.evidence.is_empty()
        || changes.evidence.len() > 32
        || changes.rationale.trim().is_empty()
        || changes.rationale.len() > 2048
    {
        return Err(invalid(
            "a bounded change set requires an entry, senses, evidence and rationale",
        ));
    }
    let mut ids = BTreeSet::new();
    for sense in &changes.senses {
        if let Some(id) = sense.id {
            if id == 0 || !ids.insert(id) {
                return Err(invalid("duplicate or invalid sense ID"));
            }
        }
        if sense.glosses.len() > 16
            || sense.category_ids.len() > 8
            || sense.parts_of_speech.len() > 4
            || sense.qualifiers.len() > 8
            || sense.regions.len() > 8
        {
            return Err(invalid("sense metadata exceeds its bound"));
        }
        if sense.glosses.is_empty()
            && sense
                .definition
                .as_deref()
                .is_none_or(|text| text.trim().is_empty())
            && sense
                .definition_zh
                .as_deref()
                .is_none_or(|text| text.trim().is_empty())
        {
            return Err(invalid("sense must retain a supported meaning"));
        }
        for text in sense
            .glosses
            .iter()
            .chain(sense.definition.iter())
            .chain(sense.definition_zh.iter())
            .chain(sense.usage_note.iter())
            .chain(sense.regions.iter())
        {
            if text.trim().is_empty() || text.len() > 4096 {
                return Err(invalid(
                    "lexical text must be nonblank and at most 4096 bytes",
                ));
            }
        }
        for text in sense.glosses.iter().chain(sense.definition.iter()) {
            if text.contains("CL:")
                || text.contains("variant of ")
                || text.contains("abbr. for ")
                || text.contains('[')
                || text.contains('|')
            {
                return Err(invalid("source reference markup is not an English meaning"));
            }
            let han = text
                .chars()
                .filter(|character| matches!(*character as u32, 0x3400..=0x9fff))
                .count();
            if han > text.chars().count() / 2 {
                return Err(invalid(
                    "Chinese explanations belong in Chinese definition or source evidence",
                ));
            }
        }
    }
    Ok(())
}

impl RefinementRepository<'_> {
    fn replace_sense(
        &self,
        entry: u32,
        sense: &SenseRevision,
        next_order: &mut i64,
    ) -> Result<u32, NativeRefinementError> {
        let id = if let Some(id) = sense.id {
            self.one(sql::OWNED_SENSE, QueryParameters::new(&[&id, &entry]))?;
            self.execute(sql::UPDATE_SENSE,
                QueryParameters::new(&[
                    &sense.definition,
                    &sense.definition_zh,
                    &sense.usage_note,
                    &id,
                    &entry,
                ]),
            )?;
            id
        } else {
            let next = self.one(sql::NEXT_SENSE_ID,QueryParameters::EMPTY)?["id"].as_u64().and_then(|id| u32::try_from(id).ok()).filter(|id| *id<=i32::MAX as u32).ok_or_else(|| invalid("sense identity space exhausted"))?;
            *next_order += 1;
            self.execute(sql::INSERT_SENSE,
                QueryParameters::new(&[
                    &next,
                    &entry,
                    next_order,
                    &sense.definition,
                    &sense.definition_zh,
                    &sense.usage_note,
                ]),
            )?;
            self.execute(sql::ADVANCE_SENSE_ID, QueryParameters::new(&[&next]))?;
            next
        };
        for table in [
            "lexical_glosses",
            "lexical_sense_pos",
            "lexical_sense_categories",
            "lexical_sense_qualifiers",
            "lexical_sense_regions",
        ] {
            self.execute(&format!("DELETE FROM {table} WHERE sense_id = $1"),
                QueryParameters::new(&[&id]),
            )?;
        }
        for (order, gloss) in sense.glosses.iter().enumerate() {
            self.execute(sql::INSERT_GLOSS, QueryParameters::new(&[&id, &(order as i32 + 1), gloss]))?;
        }
        for code in &sense.parts_of_speech {
            self.execute(sql::INSERT_POS, QueryParameters::new(&[&id, &label(code)?]))?;
        }
        for category in &sense.category_ids {
            self.one(sql::ACTIVE_CATEGORY, QueryParameters::new(&[category]))
            .map_err(|error| match error {
                NativeRefinementError::Conflict => invalid("category must be an active registered taxonomy ID"),
                error => error,
            })?;
            self.execute(sql::INSERT_CATEGORY, QueryParameters::new(&[&id, category]))?;
        }
        for code in &sense.qualifiers {
            self.execute(sql::INSERT_QUALIFIER, QueryParameters::new(&[&id, &label(code)?]))?;
        }
        for region in &sense.regions {
            self.execute(sql::INSERT_REGION, QueryParameters::new(&[&id, region]))?;
        }
        Ok(id)
    }

    fn refresh(&self, entry: u32) -> Result<(), NativeRefinementError> {
        self.execute(sql::DELETE_SUMMARY, QueryParameters::new(&[&entry]))?;
        let summary = word_summary_rows(sql::SELECT_ENTRY);
        self.execute(&format!("INSERT INTO word_summaries {summary}"), QueryParameters::new(&[&entry]))?;
        self.execute(sql::DELETE_NORMALIZED_GLOSSES, QueryParameters::new(&[&entry]))?;
        let glosses = word_english_gloss_rows(sql::SELECT_ENTRY);
        self.execute(&format!("INSERT INTO word_english_glosses {glosses}"), QueryParameters::new(&[&entry]))?;
        self.execute(sql::REFRESH_SEARCH_DOCUMENT, QueryParameters::new(&[&entry]))?;
        self.execute(sql::MARK_SEARCH_DIRTY, QueryParameters::new(&[&entry]))
    }

    pub(super) fn commit(
        &self,
        claim: &Claim,
        mut changes: LexicalChangeSet,
        attribution: Attribution,
        latency_ms: u64,
    ) -> Result<Value, NativeRefinementError> {
        validate(&changes)?;
        if claim.lexical_entry_id() != Some(changes.entry_id)
            || claim.revision != changes.expected_revision
        {
            return Err(NativeRefinementError::Conflict);
        }
        self.transaction(|| {
            self.claim_matches(claim)?;
            let before = self.entry(changes.entry_id)?;
            if before["entry"]["review_status"] != "pending" {
                return Err(NativeRefinementError::Protected);
            }
            if !self.rows(sql::AUTHORED_ENTRY, QueryParameters::new(&[&changes.entry_id]))?
            .is_empty()
            {
                return Err(NativeRefinementError::Protected);
            }
            if before["entry"]["revision"].as_u64() != Some(changes.expected_revision) {
                return Err(NativeRefinementError::Conflict);
            }
            for evidence in &changes.evidence {
                self.one(sql::CHECK_EVIDENCE,QueryParameters::new(&[&changes.entry_id,&evidence.snapshot_id,&evidence.record_id])).map_err(|error| match error {
                    NativeRefinementError::Conflict => invalid("evidence must be attached to the authorized entry"),
                    error => error,
                })?;
            }
            if let Some(kind) = changes.kind {
                if changes.expression_subtype.is_some()
                    && !matches!(
                        kind,
                        EntryKind::Idiom
                            | EntryKind::Proverb
                            | EntryKind::Saying
                            | EntryKind::FixedPhrase
                    )
                {
                    return Err(invalid("expression subtype requires an expression kind"));
                }
                self.execute(sql::UPDATE_CLASSIFICATION,
                    QueryParameters::new(&[
                        &label(kind)?,
                        &changes.expression_subtype.map(label).transpose()?,
                        &changes.entry_id,
                    ]),
                )?;
            }
            let mut order = self.one(sql::MAX_SENSE_ORDER,QueryParameters::new(&[&changes.entry_id]))?["maximum"].as_i64().ok_or_else(|| invalid("invalid sense order"))?;
            for sense in &mut changes.senses {
                let new = sense.id.is_none();
                let id = self.replace_sense(changes.entry_id, sense, &mut order)?;
                sense.id = Some(id);
                if new {
                    for (index, evidence) in changes.evidence.iter().enumerate() {
                        self.execute(sql::INSERT_EVIDENCE,
                            QueryParameters::new(&[
                                &changes.entry_id,
                                &id,
                                &(index as i32 + 1),
                                &evidence.snapshot_id,
                                &evidence.record_id,
                            ]),
                        )?;
                    }
                }
            }
            let after = self.entry(changes.entry_id)?;
            let summary = ChangeSummary::compare(&before, &after)?;
            if summary == ChangeSummary::default() {
                self.execute(sql::COMPLETE_JOB, QueryParameters::new(&[&claim.target]))?;
                self.execute(sql::COMPLETE_ATTEMPT, QueryParameters::new(&[
                    &latency_ms,
                    &attribution.provider,
                    &attribution.model,
                    &attribution.reasoning,
                    &attribution.contract,
                    &RefinementOutcome::Unchanged.code(),
                    &"Proposed change set produced no semantic differences.",
                    &claim.target,
                    &claim.attempt,
                ]))?;
                return Ok(json!({"committed":false,"entry_id":changes.entry_id,"revision":changes.expected_revision}));
            }
            let revision = changes
                .expected_revision
                .checked_add(1)
                .ok_or_else(|| invalid("revision space exhausted"))?;
            self.execute(sql::UPDATE_REVISION, QueryParameters::new(&[&revision, &changes.entry_id]))?;
            self.refresh(changes.entry_id)?;
            self.invalidate_difficulty(changes.entry_id)?;
            self.invalidate_visual(changes.entry_id)?;
            let previous = serde_json::to_string(&before)?;
            let applied = serde_json::to_string(&changes)?;
            let evidence = serde_json::to_string(&changes.evidence)?;
            let attribution_json = serde_json::to_string(&attribution)?;
            let summary_json = serde_json::to_string(&summary)?;
            self.execute(sql::INSERT_CHANGE,
                QueryParameters::new(&[
                    &claim.target,
                    &claim.attempt,
                    &changes.entry_id,
                    &changes.expected_revision,
                    &revision,
                    &previous,
                    &applied,
                    &evidence,
                    &attribution_json,
                    &summary_json,
                ]),
            )?;
            self.execute(sql::COMPLETE_JOB, QueryParameters::new(&[&claim.target]))?;
            self.execute(sql::COMPLETE_ATTEMPT,
                QueryParameters::new(&[
                    &latency_ms,
                    &attribution.provider,
                    &attribution.model,
                    &attribution.reasoning,
                    &attribution.contract,
                    &RefinementOutcome::Modified.code(),
                    &changes.rationale,
                    &claim.target,
                    &claim.attempt,
                ]),
            )?;
            Ok(json!({"committed":true,"entry_id":changes.entry_id,"revision":revision}))
        })
    }

    pub(super) fn revert(&self, change_id: u64) -> Result<Value, NativeRefinementError> {
        self.transaction(|| {
            let change = self.one(sql::UNREVERTED_CHANGE, QueryParameters::new(&[&change_id]))?;
            let entry = change["entry_id"]
                .as_u64()
                .and_then(|id| u32::try_from(id).ok())
                .ok_or_else(|| invalid("invalid audit entry"))?;
            let revision = self.one(sql::ENTRY_REVISION, QueryParameters::new(&[&entry]))?["revision"]
                .as_u64()
                .ok_or(NativeRefinementError::Conflict)?;
            if change["new_revision"].as_u64() != Some(revision) {
                return Err(NativeRefinementError::Conflict);
            }
            if !self.rows(sql::RUNNING_ENTRY_JOB, QueryParameters::new(&[&entry]))?.is_empty() {
                return Err(NativeRefinementError::Conflict);
            }
            let before = match &change["previous_values"] {
                value @ Value::Object(_) => value.clone(),
                Value::String(value) => serde_json::from_str(value)?,
                _ => return Err(invalid("invalid previous audit snapshot")),
            };
            let senses: Vec<SenseRevision> =
                serde_json::from_value(before["senses"].clone())?;
            let current = self.senses(entry)?;
            let previous_ids: BTreeSet<_> = senses.iter().filter_map(|sense| sense.id).collect();
            if current
                .iter()
                .filter_map(|sense| sense.id)
                .any(|id| !previous_ids.contains(&id))
            {
                return Err(invalid(
                    "this change added senses; dependent references require explicit review before reversal",
                ));
            }
            let mut order = 0;
            for sense in &senses {
                self.replace_sense(entry, sense, &mut order)?;
            }
            let kind = before["entry"]["kind"]
                .as_str()
                .ok_or_else(|| invalid("missing previous classification"))?;
            let subtype = before["entry"]["expression_subtype"]
                .as_str()
                .map(str::to_owned);
            self.execute(sql::UPDATE_CLASSIFICATION, QueryParameters::new(&[&kind, &subtype, &entry]))?;
            let next = revision.checked_add(1).ok_or_else(|| invalid("revision space exhausted"))?;
            self.execute(sql::UPDATE_REVISION, QueryParameters::new(&[&next, &entry]))?;
            self.execute(sql::MARK_REVERTED, QueryParameters::new(&[&next, &change_id]))?;
            self.refresh(entry)?;
            self.invalidate_difficulty(entry)?;
            self.invalidate_visual(entry)?;
            Ok(json!({"reverted":true,"entry_id":entry,"revision":next}))
        })
    }
}
