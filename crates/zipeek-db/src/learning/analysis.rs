use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use zipeek_pedagogy::{
    RecognitionIdentity,
    learning::{
        LearningItem,
        analysis::{
            ANALYSIS_BATCH_ITEMS, ANALYSIS_BATCH_ROWS, ItemAnalysis, MAX_ITEM_EVIDENCE_ROWS,
        },
        projection::PROJECTION_VERSION,
    },
};

use super::{projection::RecognitionRow, queries::QueryPlan};

const EVIDENCE_SELECT: &str = r#"
SELECT o.domain, o.item_id, o.observation_id,
       e.practice_session_id AS event_id,
       a.exercise_id, a.time_json, o.details_json, o.assisted,
       CAST(json_extract(e.evidence_json, '$.recognition_policy') AS VARCHAR) AS policy_json
FROM learning_observations o
JOIN learning_attempts a ON a.attempt_id = o.attempt_id
JOIN learning_events e ON e.event_id = o.event_id
WHERE o.domain IN ('vocabulary', 'hanzi')
  AND o.capability IN ('hanzi_recognition', 'vocabulary_meaning_matching')
"#;
const FINGERPRINT_SELECT: &str = r#"
SELECT r.domain, r.item_id, count(*)::INTEGER AS observation_count,
       sha256(string_agg(sha256(to_json(r)::VARCHAR), '' ORDER BY r.observation_id)) AS fingerprint
FROM recognition_evidence r
GROUP BY r.domain, r.item_id
"#;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceRevision {
    pub item: LearningItem,
    pub fingerprint: String,
    pub observation_count: usize,
}

impl EvidenceRevision {
    fn valid(&self) -> bool {
        self.item.valid_identity()
            && self.fingerprint.len() == 64
            && self
                .fingerprint
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
            && (1..=MAX_ITEM_EVIDENCE_ROWS).contains(&self.observation_count)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisCheckpoint {
    pub revision: EvidenceRevision,
    pub analysis: ItemAnalysis,
}

impl AnalysisCheckpoint {
    pub fn valid(&self) -> bool {
        self.revision.valid()
            && self.revision.item == self.analysis.item
            && self
                .analysis
                .accepted_attempts
                .checked_add(self.analysis.supporting_attempts)
                == Some(self.revision.observation_count)
    }
}

#[derive(Deserialize)]
pub struct ManifestRow {
    domain: String,
    item_id: String,
    fingerprint: String,
    observation_count: usize,
    accepted_attempts: Option<usize>,
    supporting_attempts: Option<usize>,
    needs_review: Option<bool>,
}

pub struct ManifestEntry {
    pub revision: EvidenceRevision,
    pub checkpoint: Option<AnalysisCheckpoint>,
}

impl ManifestRow {
    pub fn into_entry(self) -> Result<ManifestEntry, String> {
        let item = identity(&self.domain, &self.item_id)?;
        let revision = EvidenceRevision {
            item: item.clone(),
            fingerprint: self.fingerprint,
            observation_count: self.observation_count,
        };
        if !revision.valid() {
            return Err(format!(
                "Invalid or oversized recognition history: {}:{}",
                self.domain, self.item_id
            ));
        }
        let checkpoint = match (
            self.accepted_attempts,
            self.supporting_attempts,
            self.needs_review,
        ) {
            (Some(accepted_attempts), Some(supporting_attempts), Some(needs_review)) => {
                let checkpoint = AnalysisCheckpoint {
                    revision: revision.clone(),
                    analysis: ItemAnalysis {
                        item,
                        accepted_attempts,
                        supporting_attempts,
                        needs_review,
                    },
                };
                if !checkpoint.valid() {
                    return Err("Invalid stored recognition analysis checkpoint".into());
                }
                Some(checkpoint)
            }
            (None, None, None) => None,
            _ => return Err("Incomplete recognition analysis checkpoint".into()),
        };
        Ok(ManifestEntry {
            revision,
            checkpoint,
        })
    }
}

#[derive(Deserialize)]
pub struct EvidenceRow {
    domain: String,
    item_id: String,
    pub fingerprint: String,
    #[serde(flatten)]
    evidence: RecognitionRow,
}

impl EvidenceRow {
    pub fn into_event(
        self,
    ) -> Result<(String, zipeek_pedagogy::RecognitionEvent<LearningItem>), String> {
        let item = identity(&self.domain, &self.item_id)?;
        Ok((self.fingerprint, self.evidence.into_event(&item)?))
    }
}

fn identity(domain: &str, item_id: &str) -> Result<LearningItem, String> {
    let item = match domain {
        "vocabulary" => item_id.parse::<i32>().ok().map(LearningItem::Vocabulary),
        "hanzi" => {
            let mut characters = item_id.chars();
            characters
                .next()
                .filter(|_| characters.next().is_none())
                .map(LearningItem::Hanzi)
        }
        _ => None,
    };
    item.filter(RecognitionIdentity::valid_identity)
        .ok_or_else(|| format!("Invalid recognition identity: {domain}:{item_id}"))
}

pub fn manifest_plan() -> QueryPlan {
    QueryPlan {
        sql: format!(
            r#"
WITH missing_items AS (
    SELECT r.domain, r.item_id
    FROM learning_recognition r
    WHERE NOT EXISTS (
        SELECT 1 FROM learning_analysis_sources s
        WHERE s.domain = r.domain AND s.item_id = r.item_id
    )
), recognition_evidence AS (
    {EVIDENCE_SELECT}
    AND EXISTS (SELECT 1 FROM missing_items m WHERE m.domain = o.domain AND m.item_id = o.item_id)
), missing_manifest AS ({FINGERPRINT_SELECT}), manifest AS (
    SELECT domain, item_id, observation_count, fingerprint FROM learning_analysis_sources WHERE observation_count > 0
    UNION ALL
    SELECT domain, item_id, observation_count, fingerprint FROM missing_manifest
)
SELECT m.*, c.accepted_attempts, c.supporting_attempts, c.needs_review
FROM manifest m
LEFT JOIN learning_analysis_checkpoints c
  ON c.domain = m.domain AND c.item_id = m.item_id
 AND c.fingerprint = m.fingerprint AND c.observation_count = m.observation_count
 AND c.projection_version = ?
ORDER BY m.domain, m.item_id
"#
        ),
        parameters: vec![json!(PROJECTION_VERSION)],
    }
}

fn validate_batch(revisions: &[EvidenceRevision]) -> Result<(), String> {
    let mut distinct = BTreeSet::new();
    let mut total = 0usize;
    if revisions.is_empty() || revisions.len() > ANALYSIS_BATCH_ITEMS {
        return Err("Invalid recognition analysis batch size".into());
    }
    for revision in revisions {
        if !revision.valid() || !distinct.insert(&revision.item) {
            return Err("Invalid or duplicate recognition evidence revision".into());
        }
        total = total
            .checked_add(revision.observation_count)
            .ok_or_else(|| "Invalid recognition analysis row count".to_owned())?;
    }
    let limit = if revisions.len() == 1 {
        MAX_ITEM_EVIDENCE_ROWS
    } else {
        ANALYSIS_BATCH_ROWS
    };
    if total > limit {
        return Err("Recognition analysis batch exceeds its row limit".into());
    }
    Ok(())
}

fn selected_evidence() -> String {
    format!(
        r#"{EVIDENCE_SELECT}
  AND EXISTS (SELECT 1 FROM selected s WHERE s.domain = o.domain AND s.item_id = o.item_id)
"#
    )
}

pub fn evidence_plan(revisions: &[EvidenceRevision]) -> Result<QueryPlan, String> {
    validate_batch(revisions)?;
    let mut parameters = Vec::new();
    let placeholders = revisions
        .iter()
        .map(|revision| {
            parameters.extend([
                json!(revision.item.domain()),
                json!(revision.item.key()),
                json!(revision.fingerprint),
                json!(revision.observation_count),
            ]);
            "(?, ?, ?, ?)"
        })
        .collect::<Vec<_>>()
        .join(", ");
    let evidence = selected_evidence();
    Ok(QueryPlan {
        sql: format!(
            r#"
WITH selected(domain, item_id, fingerprint, observation_count) AS (VALUES {placeholders}),
     recognition_evidence AS ({evidence}),
     manifest AS ({FINGERPRINT_SELECT})
SELECT r.*, m.fingerprint
FROM recognition_evidence r
JOIN manifest m USING (domain, item_id)
JOIN selected s ON s.domain = m.domain AND s.item_id = m.item_id
 AND s.fingerprint = m.fingerprint AND s.observation_count = m.observation_count
ORDER BY r.domain, r.item_id, r.observation_id
"#
        ),
        parameters,
    })
}

pub fn source_revision_plan(items: &[LearningItem]) -> Result<QueryPlan, String> {
    if items.is_empty()
        || items.len() > ANALYSIS_BATCH_ITEMS
        || items.iter().any(|item| !item.valid_identity())
        || items.iter().collect::<BTreeSet<_>>().len() != items.len()
    {
        return Err("Invalid recognition source revision batch".into());
    }
    let mut parameters = Vec::new();
    let placeholders = items
        .iter()
        .map(|item| {
            parameters.extend([json!(item.domain()), json!(item.key())]);
            "(?, ?)"
        })
        .collect::<Vec<_>>()
        .join(", ");
    let evidence = selected_evidence();
    Ok(QueryPlan {
        sql: format!(
            r#"
INSERT INTO learning_analysis_sources (domain, item_id, fingerprint, observation_count)
WITH selected(domain, item_id) AS (VALUES {placeholders}),
     recognition_evidence AS ({evidence}), manifest AS ({FINGERPRINT_SELECT})
SELECT s.domain, s.item_id, coalesce(m.fingerprint, sha256('')), coalesce(m.observation_count, 0)
FROM selected s LEFT JOIN manifest m USING (domain, item_id)
WHERE EXISTS (SELECT 1 FROM learning_recognition r WHERE r.domain = s.domain AND r.item_id = s.item_id)
ON CONFLICT (domain, item_id) DO UPDATE SET
    fingerprint = excluded.fingerprint,
    observation_count = excluded.observation_count
"#
        ),
        parameters,
    })
}

pub fn checkpoint_plan(checkpoints: &[AnalysisCheckpoint]) -> Result<QueryPlan, String> {
    let revisions = checkpoints
        .iter()
        .map(|checkpoint| checkpoint.revision.clone())
        .collect::<Vec<_>>();
    validate_batch(&revisions)?;
    let mut parameters: Vec<Value> = Vec::new();
    let placeholders = checkpoints
        .iter()
        .map(|checkpoint| {
            if !checkpoint.valid() {
                return Err("Invalid recognition analysis checkpoint".to_owned());
            }
            let revision = &checkpoint.revision;
            let analysis = &checkpoint.analysis;
            parameters.extend([
                json!(revision.item.domain()),
                json!(revision.item.key()),
                json!(revision.fingerprint),
                json!(revision.observation_count),
                json!(analysis.accepted_attempts),
                json!(analysis.supporting_attempts),
                json!(analysis.needs_review),
                json!(PROJECTION_VERSION),
            ]);
            Ok("(?, ?, ?, ?, ?, ?, ?, ?)")
        })
        .collect::<Result<Vec<_>, String>>()?
        .join(", ");
    Ok(QueryPlan {
        sql: format!(
            r#"
INSERT INTO learning_analysis_checkpoints
    (domain, item_id, fingerprint, observation_count, accepted_attempts, supporting_attempts, needs_review, projection_version)
WITH selected(domain, item_id, fingerprint, observation_count, accepted_attempts, supporting_attempts, needs_review, projection_version) AS (VALUES {placeholders})
SELECT s.* FROM selected s
JOIN learning_analysis_sources m ON s.domain = m.domain AND s.item_id = m.item_id
 AND s.fingerprint = m.fingerprint AND s.observation_count = m.observation_count
ON CONFLICT (domain, item_id) DO UPDATE SET
    fingerprint = excluded.fingerprint,
    observation_count = excluded.observation_count,
    accepted_attempts = excluded.accepted_attempts,
    supporting_attempts = excluded.supporting_attempts,
    needs_review = excluded.needs_review,
    projection_version = excluded.projection_version
"#
        ),
        parameters,
    })
}
