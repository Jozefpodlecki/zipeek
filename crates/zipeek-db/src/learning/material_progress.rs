//! Rebuildable personal collection progress; recognition is the source of truth.
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::json;
use zipeek_core::material::MaterialSetId;
use zipeek_pedagogy::learning::LearningItem;

use super::queries::QueryPlan;

pub const PROJECTION_VERSION: u32 = 3;
pub const DIRTY_PAGE_SIZE: u32 = 256;
pub const MEMBER_BATCH_SIZE: u32 = 1024;
const MAX_SETS: usize = 1024;

pub const STATE: &str = r#"
SELECT revision,
    EXISTS (SELECT 1 FROM learning_recognition WHERE acquired) AS has_learned,
    EXISTS (SELECT 1 FROM learning_material_progress_dirty) AS has_dirty
FROM learning_material_progress_state WHERE active
"#;
pub const READ: &str = r#"
SELECT set_id, total_items, learned_items, membership_fingerprint, projection_version
FROM learning_material_progress ORDER BY set_id
"#;
pub const DIRTY: &str = r#"
SELECT domain, item_id FROM learning_material_progress_dirty
ORDER BY domain, item_id LIMIT ? OFFSET ?
"#;
pub const LEARNED: &str = r#"
SELECT domain, item_id FROM learning_recognition WHERE acquired
ORDER BY domain, item_id LIMIT ? OFFSET ?
"#;
pub const REVISION: &str = "SELECT revision FROM learning_material_progress_state WHERE active";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MaterialProgressState {
    pub revision: u32,
    pub has_learned: bool,
    pub has_dirty: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MaterialProgressManifest {
    pub set_id: MaterialSetId,
    pub total_items: u32,
    pub membership_fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialProgress {
    pub set_id: MaterialSetId,
    pub total_items: u32,
    pub learned_items: u32,
    pub membership_fingerprint: String,
    pub projection_version: u32,
}

impl MaterialProgress {
    pub fn matches(&self, manifest: &MaterialProgressManifest) -> bool {
        self.set_id == manifest.set_id
            && self.total_items == manifest.total_items
            && self.membership_fingerprint == manifest.membership_fingerprint
            && self.projection_version == PROJECTION_VERSION
            && self.learned_items <= self.total_items
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgressDomain {
    Vocabulary,
    Hanzi,
    Grammar,
    Radical,
    Pinyin,
}

impl ProgressDomain {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Vocabulary => "vocabulary",
            Self::Hanzi => "hanzi",
            Self::Grammar => "grammar",
            Self::Radical => "radical",
            Self::Pinyin => "pinyin",
        }
    }

    fn valid_item(&self, id: &str) -> bool {
        match self {
            Self::Vocabulary => id
                .parse::<i32>()
                .is_ok_and(|n| n > 0 && n.to_string() == id),
            Self::Hanzi => id
                .parse::<char>()
                .is_ok_and(|c| LearningItem::Hanzi(c).valid()),
            Self::Grammar => id
                .parse::<u32>()
                .is_ok_and(|n| n > 0 && n.to_string() == id),
            Self::Radical => id
                .parse::<u16>()
                .is_ok_and(|n| (1..=214).contains(&n) && n.to_string() == id),
            Self::Pinyin => id.parse::<zipeek_core::material::PinyinItemId>().is_ok(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressIdentity {
    pub domain: ProgressDomain,
    pub item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressMember {
    pub set_id: MaterialSetId,
    pub domain: ProgressDomain,
    pub item_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProgressCount {
    pub set_id: MaterialSetId,
    pub total_items: u32,
    pub learned_items: u32,
}

/// Dirty marking must share the transaction that saves recognition, including
/// Simulator replay. A stale asynchronous projector can never clear newer work.
pub fn dirty_plan(items: &[LearningItem]) -> Vec<QueryPlan> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut plans = Vec::new();
    for group in items.chunks(DIRTY_PAGE_SIZE as usize) {
        let placeholders = vec!["(?, ?)"; group.len()].join(", ");
        plans.push(QueryPlan {
            sql: format!("INSERT INTO learning_material_progress_dirty (domain, item_id) VALUES {placeholders} ON CONFLICT (domain, item_id) DO NOTHING"),
            parameters: group.iter().flat_map(|item| [json!(item.domain()), json!(item.key())]).collect(),
        });
    }
    plans.push(QueryPlan {
        sql: "UPDATE learning_material_progress_state SET revision = revision + 1 WHERE active"
            .into(),
        parameters: Vec::new(),
    });
    plans
}

/// Count canonical memberships against personal recognition in bounded batches.
/// The revision guard on publication covers changes between these reads.
pub fn count_plan(members: &[ProgressMember]) -> Result<QueryPlan, String> {
    if members.is_empty()
        || members.len() > MEMBER_BATCH_SIZE as usize
        || members
            .iter()
            .any(|row| !row.domain.valid_item(&row.item_id))
        || members.iter().collect::<BTreeSet<_>>().len() != members.len()
    {
        return Err("Invalid material progress member batch".into());
    }
    // IDs have been validated and cannot contain the transport delimiters.
    // One scalar parameter avoids thousands of WASM prepared-statement slots.
    let packed = members
        .iter()
        .map(|row| format!("{}|{}|{}", row.set_id, row.domain.as_str(), row.item_id))
        .collect::<Vec<_>>()
        .join(",");
    Ok(QueryPlan {
        sql: r#"
WITH members AS (
    SELECT split_part(value, '|', 1) AS set_id, split_part(value, '|', 2) AS domain,
        split_part(value, '|', 3) AS item_id
    FROM unnest(string_split(?, ',')) AS packed(value)
)
SELECT m.set_id, count(*)::UINTEGER AS total_items,
    count(*) FILTER (WHERE r.acquired)::UINTEGER AS learned_items
FROM members m
LEFT JOIN learning_recognition r ON r.domain = m.domain AND r.item_id = m.item_id
GROUP BY m.set_id ORDER BY m.set_id
"#
        .into(),
        parameters: vec![json!(packed)],
    })
}

/// Transport for bounded reverse membership lookups. Valid identities cannot
/// contain a comma or pipe, so the scalar is not an SQL expression.
pub fn pack_identities(items: &[ProgressIdentity]) -> Result<String, String> {
    if items.is_empty()
        || items.len() > MEMBER_BATCH_SIZE as usize
        || items
            .iter()
            .any(|item| !item.domain.valid_item(&item.item_id))
        || items.iter().collect::<BTreeSet<_>>().len() != items.len()
    {
        return Err("Invalid material progress identity batch".into());
    }
    Ok(items
        .iter()
        .map(|item| format!("{}|{}", item.domain.as_str(), item.item_id))
        .collect::<Vec<_>>()
        .join(","))
}

/// All changed aggregates and the dirty queue are published atomically.
/// `revision` is the recognition revision captured before any counts were read.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialProgressRefresh {
    pub revision: u32,
    pub rows: Vec<MaterialProgress>,
    pub current_sets: Vec<MaterialSetId>,
    pub projected_at_ms: i64,
}

impl MaterialProgressRefresh {
    pub fn statements(&self) -> Result<Vec<QueryPlan>, String> {
        let current = self.current_sets.iter().collect::<BTreeSet<_>>();
        let changed = self
            .rows
            .iter()
            .map(|row| &row.set_id)
            .collect::<BTreeSet<_>>();
        if self.current_sets.len() > MAX_SETS
            || current.len() != self.current_sets.len()
            || changed.len() != self.rows.len()
            || !changed.is_subset(&current)
            || self.projected_at_ms <= 0
            || self.projected_at_ms > zipeek_pedagogy::learning::MAX_TIMESTAMP_MS
            || self.rows.iter().any(|row| {
                row.total_items == 0
                    || row.learned_items > row.total_items
                    || row.projection_version != PROJECTION_VERSION
                    || row.membership_fingerprint.len() != 64
                    || !row
                        .membership_fingerprint
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit())
            })
        {
            return Err("Invalid material progress refresh".into());
        }
        let mut statements = Vec::new();
        for batch in self.rows.chunks(128) {
            let placeholders = vec!["(?, ?, ?, ?, ?, ?)"; batch.len()].join(", ");
            statements.push(QueryPlan {
                sql: format!(r#"
INSERT INTO learning_material_progress
    (set_id, total_items, learned_items, membership_fingerprint, projection_version, projected_at_ms)
VALUES {placeholders}
ON CONFLICT (set_id) DO UPDATE SET
    total_items = excluded.total_items,
    learned_items = excluded.learned_items,
    membership_fingerprint = excluded.membership_fingerprint,
    projection_version = excluded.projection_version,
    projected_at_ms = excluded.projected_at_ms
"#),
                parameters: batch.iter().flat_map(|row| [json!(row.set_id), json!(row.total_items), json!(row.learned_items), json!(row.membership_fingerprint), json!(row.projection_version), json!(self.projected_at_ms)]).collect(),
            });
        }
        // Bounded set identities are validated lowercase slugs (no commas).
        statements.push(QueryPlan {
            sql: "DELETE FROM learning_material_progress WHERE set_id NOT IN (SELECT unnest(string_split(?, ',')))".into(),
            parameters: vec![json!(self.current_sets.iter().map(|id| id.as_str()).collect::<Vec<_>>().join(","))],
        });
        statements.push(QueryPlan {
            sql: "DELETE FROM learning_material_progress_dirty".into(),
            parameters: Vec::new(),
        });
        statements.push(QueryPlan {
            sql: "UPDATE learning_material_progress_state SET revision = revision + 1 WHERE active"
                .into(),
            parameters: Vec::new(),
        });
        Ok(statements)
    }
}
