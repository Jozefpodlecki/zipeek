use super::{Connection, claim_matches, execute, invalid, one, queries, rows, transaction};
use crate::refinement::{Attribution, Claim, LexicalChangeSet, RefinementError, SenseRevision};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn label(value: impl serde::Serialize) -> Result<String, RefinementError> {
    serde_json::to_value(value)
        .map_err(invalid)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| invalid("invalid lexical label"))
}

fn validate(changes: &LexicalChangeSet) -> Result<(), RefinementError> {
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

fn replace_sense(
    connection: &Connection,
    entry: u32,
    sense: &SenseRevision,
    next_order: &mut i64,
) -> Result<u32, RefinementError> {
    let id = if let Some(id) = sense.id {
        one(
            connection,
            "SELECT id FROM lexical_senses WHERE id = $1 AND entry_id = $2",
            &[&id, &entry],
        )?;
        execute(
            connection,
            "UPDATE lexical_senses SET definition = $1, definition_zh = $2, usage_note = $3 WHERE id = $4 AND entry_id = $5",
            &[
                &sense.definition,
                &sense.definition_zh,
                &sense.usage_note,
                &id,
                &entry,
            ],
        )?;
        id
    } else {
        let next = one(connection,"SELECT greatest(coalesce(max(id),0), (SELECT max(sense_id_high_water) FROM lexical_metadata)) + 1 AS id FROM lexical_senses",&[])?["id"].as_u64().and_then(|id| u32::try_from(id).ok()).filter(|id| *id<=i32::MAX as u32).ok_or_else(|| invalid("sense identity space exhausted"))?;
        *next_order += 1;
        execute(
            connection,
            "INSERT INTO lexical_senses (id,entry_id,sense_order,definition,definition_zh,usage_note) VALUES ($1,$2,$3,$4,$5,$6)",
            &[
                &next,
                &entry,
                next_order,
                &sense.definition,
                &sense.definition_zh,
                &sense.usage_note,
            ],
        )?;
        execute(
            connection,
            "UPDATE lexical_metadata SET sense_id_high_water = $1",
            &[&next],
        )?;
        next
    };
    for table in [
        "lexical_glosses",
        "lexical_sense_pos",
        "lexical_sense_categories",
        "lexical_sense_qualifiers",
        "lexical_sense_regions",
    ] {
        execute(
            connection,
            &format!("DELETE FROM {table} WHERE sense_id = $1"),
            &[&id],
        )?;
    }
    for (order, gloss) in sense.glosses.iter().enumerate() {
        execute(
            connection,
            "INSERT INTO lexical_glosses (sense_id,gloss_order,gloss) VALUES ($1,$2,$3)",
            &[&id, &(order as i32 + 1), gloss],
        )?;
    }
    for code in &sense.parts_of_speech {
        execute(
            connection,
            "INSERT INTO lexical_sense_pos (sense_id,code) VALUES ($1,$2)",
            &[&id, &label(code)?],
        )?;
    }
    for category in &sense.category_ids {
        one(
            connection,
            "SELECT id FROM categories WHERE id = $1 AND status = 'active'",
            &[category],
        )
        .map_err(|_| invalid("category must be an active registered taxonomy ID"))?;
        execute(
            connection,
            "INSERT INTO lexical_sense_categories (sense_id,category_id) VALUES ($1,$2)",
            &[&id, category],
        )?;
    }
    for code in &sense.qualifiers {
        execute(
            connection,
            "INSERT INTO lexical_sense_qualifiers (sense_id,code) VALUES ($1,$2)",
            &[&id, &label(code)?],
        )?;
    }
    for region in &sense.regions {
        execute(
            connection,
            "INSERT INTO lexical_sense_regions (sense_id,region) VALUES ($1,$2)",
            &[&id, region],
        )?;
    }
    Ok(id)
}

fn refresh(connection: &Connection, entry: u32) -> Result<(), RefinementError> {
    execute(
        connection,
        "UPDATE word_search_documents SET english_text = coalesce((SELECT string_agg(text,' ' ORDER BY sense_order) FROM (SELECT s.sense_order, concat_ws(' ',string_agg(g.gloss,' ' ORDER BY g.gloss_order),s.definition) AS text FROM lexical_senses AS s LEFT JOIN lexical_glosses AS g ON g.sense_id = s.id WHERE s.entry_id = $1 GROUP BY s.sense_order,s.definition) AS meanings),'') WHERE word_id = $1",
        &[&entry],
    )?;
    execute(
        connection,
        "INSERT INTO lexical_search_updates (word_id) VALUES ($1) ON CONFLICT DO NOTHING",
        &[&entry],
    )
}

pub(super) fn commit(
    connection: &Connection,
    claim: &Claim,
    mut changes: LexicalChangeSet,
    attribution: Attribution,
    latency_ms: u64,
) -> Result<Value, RefinementError> {
    validate(&changes)?;
    if claim.entry_id != Some(changes.entry_id) || claim.revision != changes.expected_revision {
        return Err(RefinementError::Conflict);
    }
    transaction(connection, || {
        claim_matches(connection, claim)?;
        let before = queries::entry(connection, changes.entry_id)?;
        if before["entry"]["review_status"] != "pending" {
            return Err(RefinementError::Protected);
        }
        if !rows(
            connection,
            "SELECT entry_id FROM lexical_authored_entries WHERE entry_id = $1",
            &[&changes.entry_id],
        )?
        .is_empty()
        {
            return Err(RefinementError::Protected);
        }
        if before["entry"]["revision"].as_u64() != Some(changes.expected_revision) {
            return Err(RefinementError::Conflict);
        }
        for evidence in &changes.evidence {
            one(connection,"SELECT r.record_id FROM lexical_raw_records AS r JOIN lexical_source_references AS ref ON ref.snapshot_id = r.snapshot_id AND ref.record_id = r.record_id WHERE ref.entry_id = $1 AND r.snapshot_id = $2 AND r.record_id = $3 LIMIT 1",&[&changes.entry_id,&evidence.snapshot_id,&evidence.record_id]).map_err(|_| invalid("evidence must be attached to the authorized entry"))?;
        }
        if let Some(kind) = changes.kind {
            if changes.expression_subtype.is_some()
                && !matches!(
                    kind,
                    zipeek_data_protocol::EntryKind::Idiom
                        | zipeek_data_protocol::EntryKind::Proverb
                        | zipeek_data_protocol::EntryKind::Saying
                        | zipeek_data_protocol::EntryKind::FixedPhrase
                )
            {
                return Err(invalid("expression subtype requires an expression kind"));
            }
            execute(
                connection,
                "UPDATE lexical_entries SET kind = $1, expression_subtype = $2 WHERE id = $3",
                &[
                    &label(kind)?,
                    &changes.expression_subtype.map(label).transpose()?,
                    &changes.entry_id,
                ],
            )?;
        }
        let mut order = one(connection,"SELECT coalesce(max(sense_order),0) AS maximum FROM lexical_senses WHERE entry_id = $1",&[&changes.entry_id])?["maximum"].as_i64().ok_or_else(|| invalid("invalid sense order"))?;
        for sense in &mut changes.senses {
            let new = sense.id.is_none();
            let id = replace_sense(connection, changes.entry_id, sense, &mut order)?;
            sense.id = Some(id);
            if new {
                for (index, evidence) in changes.evidence.iter().enumerate() {
                    execute(
                        connection,
                        "INSERT INTO lexical_source_references (entry_id,sense_id,form_order,reference_order,snapshot_id,record_id,original_text) VALUES ($1,$2,NULL,$3,$4,$5,NULL)",
                        &[
                            &changes.entry_id,
                            &id,
                            &(index as i32 + 1),
                            &evidence.snapshot_id,
                            &evidence.record_id,
                        ],
                    )?;
                }
            }
        }
        let revision = changes
            .expected_revision
            .checked_add(1)
            .ok_or_else(|| invalid("revision space exhausted"))?;
        execute(
            connection,
            "UPDATE lexical_revisions SET revision = $1 WHERE entry_id = $2",
            &[&revision, &changes.entry_id],
        )?;
        refresh(connection, changes.entry_id)?;
        let previous = serde_json::to_string(&before).map_err(invalid)?;
        let applied = serde_json::to_string(&changes).map_err(invalid)?;
        let evidence = serde_json::to_string(&changes.evidence).map_err(invalid)?;
        let attribution_json = serde_json::to_string(&attribution).map_err(invalid)?;
        execute(
            connection,
            "INSERT INTO lexical_refinement_changes (target,attempt,entry_id,previous_revision,new_revision,previous_values,changes,evidence,attribution,validation) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,'validated')",
            &[
                &claim.target,
                &claim.attempt,
                &changes.entry_id,
                &changes.expected_revision,
                &revision,
                &previous,
                &applied,
                &evidence,
                &attribution_json,
            ],
        )?;
        execute(
            connection,
            "UPDATE lexical_refinement_jobs SET state = 'completed', finished_at = current_timestamp, updated_at = current_timestamp WHERE target = $1",
            &[&claim.target],
        )?;
        execute(
            connection,
            "UPDATE lexical_refinement_attempts SET state = 'completed', finished_at = current_timestamp, latency_ms = $1, provider = $2, model = $3, reasoning = $4, contract = $5 WHERE target = $6 AND attempt = $7",
            &[
                &latency_ms,
                &attribution.provider,
                &attribution.model,
                &attribution.reasoning,
                &attribution.contract,
                &claim.target,
                &claim.attempt,
            ],
        )?;
        Ok(json!({"committed":true,"entry_id":changes.entry_id,"revision":revision}))
    })
}

pub(super) fn revert(connection: &Connection, change_id: u64) -> Result<Value, RefinementError> {
    transaction(connection, || {
        let change = one(
            connection,
            "SELECT * FROM lexical_refinement_changes WHERE id = $1 AND reverted_by IS NULL",
            &[&change_id],
        )?;
        let entry = change["entry_id"]
            .as_u64()
            .ok_or_else(|| invalid("invalid audit entry"))? as u32;
        let revision = one(
            connection,
            "SELECT revision FROM lexical_revisions WHERE entry_id = $1",
            &[&entry],
        )?["revision"]
            .as_u64()
            .ok_or(RefinementError::Conflict)?;
        if change["new_revision"].as_u64() != Some(revision) {
            return Err(RefinementError::Conflict);
        }
        if !rows(connection,"SELECT target FROM lexical_refinement_jobs WHERE entry_id = $1 AND state = 'running' LIMIT 1",&[&entry])?.is_empty() { return Err(RefinementError::Conflict); }
        let before = change["previous_values"]
            .as_object()
            .cloned()
            .map(Value::Object)
            .or_else(|| {
                change["previous_values"]
                    .as_str()
                    .and_then(|value| serde_json::from_str(value).ok())
            })
            .ok_or_else(|| invalid("invalid previous audit snapshot"))?;
        let senses: Vec<SenseRevision> =
            serde_json::from_value(before["senses"].clone()).map_err(invalid)?;
        let current = queries::senses(connection, entry)?;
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
            replace_sense(connection, entry, sense, &mut order)?;
        }
        let kind = before["entry"]["kind"]
            .as_str()
            .ok_or_else(|| invalid("missing previous classification"))?;
        let subtype = before["entry"]["expression_subtype"]
            .as_str()
            .map(str::to_owned);
        execute(
            connection,
            "UPDATE lexical_entries SET kind = $1, expression_subtype = $2 WHERE id = $3",
            &[&kind, &subtype, &entry],
        )?;
        let next = revision + 1;
        execute(
            connection,
            "UPDATE lexical_revisions SET revision = $1 WHERE entry_id = $2",
            &[&next, &entry],
        )?;
        execute(
            connection,
            "UPDATE lexical_refinement_changes SET reverted_by = $1 WHERE id = $2",
            &[&next, &change_id],
        )?;
        refresh(connection, entry)?;
        Ok(json!({"reverted":true,"entry_id":entry,"revision":next}))
    })
}
