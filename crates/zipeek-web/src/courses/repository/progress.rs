use chrono::Utc;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::json;
use zipeek_core::material::MaterialSetId;
use zipeek_db::{
    learning::{material_progress as progress, queries::LearningQuery},
    world,
};
use zipeek_services::database::DatabaseService;

use super::MaterialRepository;
use crate::platform::database::queries::DbError;
use progress::{
    MaterialProgress, MaterialProgressManifest, MaterialProgressRefresh, MaterialProgressState,
    ProgressCount, ProgressIdentity, ProgressMember,
};

const WIDE_REBUILD_SETS: usize = 32;
const MAX_REFRESH_ATTEMPTS: usize = 3;

#[derive(Deserialize)]
struct SetIdentity {
    set_id: MaterialSetId,
}

#[derive(Deserialize)]
struct LearnedCount {
    set_id: MaterialSetId,
    learned_items: u32,
}

impl MaterialRepository {
    pub async fn refresh_progress(
        &self,
        personal: &DatabaseService,
    ) -> Result<Vec<MaterialProgress>, DbError> {
        let manifest: Vec<MaterialProgressManifest> =
            self.0.query(world::PROGRESS_MANIFEST, vec![]).await?;
        for _ in 0..MAX_REFRESH_ATTEMPTS {
            if let Some(rows) = self.refresh_progress_once(personal, &manifest).await? {
                return Ok(rows);
            }
        }
        Err(DbError::Operation {
            operation: "Refreshing material progress",
            message: "Learning changed during projection; retry after recording finishes".into(),
        })
    }

    async fn refresh_progress_once(
        &self,
        personal: &DatabaseService,
        manifest: &[MaterialProgressManifest],
    ) -> Result<Option<Vec<MaterialProgress>>, DbError> {
        let state = projection_state(personal).await?;
        let saved: Vec<MaterialProgress> =
            personal_rows(personal, LearningQuery::MaterialProgressRows).await?;
        let mut rows = saved
            .into_iter()
            .map(|row| (row.set_id.clone(), row))
            .collect::<BTreeMap<_, _>>();
        let current = manifest
            .iter()
            .map(|row| row.set_id.clone())
            .collect::<BTreeSet<_>>();
        if current.len() != manifest.len() || manifest.iter().any(|row| row.total_items == 0) {
            return Err(DbError::Decode("Invalid material progress manifest".into()));
        }
        let removed = rows.keys().any(|id| !current.contains(id));
        rows.retain(|id, _| current.contains(id));
        let mut changed = manifest
            .iter()
            .filter(|entry| {
                !rows
                    .get(&entry.set_id)
                    .is_some_and(|row| row.matches(entry))
            })
            .map(|entry| entry.set_id.clone())
            .collect::<BTreeSet<_>>();
        if state.has_dirty && changed.len() != current.len() {
            let affected = self.affected_sets(personal).await?;
            changed.extend(affected.into_iter().filter(|id| current.contains(id)));
        }
        if changed.is_empty() && !removed && !state.has_dirty {
            return Ok(
                (projection_state(personal).await?.revision == state.revision)
                    .then(|| rows.into_values().collect()),
            );
        }

        let counts = if !state.has_learned || changed.is_empty() {
            BTreeMap::new()
        } else if changed.len() > WIDE_REBUILD_SETS {
            self.count_learned_identities(personal, &changed).await?
        } else {
            self.count_changed_members(personal, &changed, manifest)
                .await?
        };
        let mut updates = Vec::new();
        for entry in manifest
            .iter()
            .filter(|entry| changed.contains(&entry.set_id))
        {
            let learned_items = counts.get(&entry.set_id).copied().unwrap_or_default();
            if learned_items > entry.total_items {
                if projection_state(personal).await?.revision != state.revision {
                    return Ok(None);
                }
                return Err(DbError::Decode(
                    "Learned material exceeds collection membership".into(),
                ));
            }
            let row = MaterialProgress {
                set_id: entry.set_id.clone(),
                total_items: entry.total_items,
                learned_items,
                membership_fingerprint: entry.membership_fingerprint.clone(),
                projection_version: progress::PROJECTION_VERSION,
            };
            rows.insert(row.set_id.clone(), row.clone());
            updates.push(row);
        }
        let published = personal
            .refresh_material_progress(MaterialProgressRefresh {
                revision: state.revision,
                rows: updates,
                current_sets: current.into_iter().collect(),
                projected_at_ms: Utc::now().timestamp_millis(),
            })
            .await?;
        Ok(published.then(|| rows.into_values().collect()))
    }

    async fn affected_sets(
        &self,
        personal: &DatabaseService,
    ) -> Result<BTreeSet<MaterialSetId>, DbError> {
        let mut affected = BTreeSet::new();
        let mut offset = 0;
        loop {
            let dirty: Vec<ProgressIdentity> =
                personal_rows(personal, LearningQuery::MaterialProgressDirty { offset }).await?;
            if dirty.is_empty() {
                break;
            }
            let packed = progress::pack_identities(&dirty).map_err(DbError::InvalidRequest)?;
            let sets: Vec<SetIdentity> = self
                .0
                .query(world::PROGRESS_AFFECTED_SETS, vec![json!(packed)])
                .await?;
            affected.extend(sets.into_iter().map(|row| row.set_id));
            if dirty.len() < progress::DIRTY_PAGE_SIZE as usize {
                break;
            }
            offset += progress::DIRTY_PAGE_SIZE;
        }
        Ok(affected)
    }

    async fn count_changed_members(
        &self,
        personal: &DatabaseService,
        changed: &BTreeSet<MaterialSetId>,
        manifest: &[MaterialProgressManifest],
    ) -> Result<BTreeMap<MaterialSetId, u32>, DbError> {
        let set_ids = pack_sets(changed);
        let mut offset = 0;
        let mut counts = BTreeMap::<MaterialSetId, u32>::new();
        let mut totals = BTreeMap::<MaterialSetId, u32>::new();
        loop {
            let members: Vec<ProgressMember> = self
                .0
                .query(
                    world::PROGRESS_MEMBERS,
                    vec![
                        json!(set_ids),
                        json!(progress::MEMBER_BATCH_SIZE),
                        json!(offset),
                    ],
                )
                .await?;
            if members.is_empty() {
                break;
            }
            let size = members.len();
            let batch: Vec<ProgressCount> =
                personal_rows(personal, LearningQuery::MaterialProgressCounts { members }).await?;
            for row in batch {
                add_count(&mut totals, &row.set_id, row.total_items)?;
                add_count(&mut counts, &row.set_id, row.learned_items)?;
            }
            if size < progress::MEMBER_BATCH_SIZE as usize {
                break;
            }
            offset += progress::MEMBER_BATCH_SIZE;
        }
        for entry in manifest
            .iter()
            .filter(|entry| changed.contains(&entry.set_id))
        {
            if totals.get(&entry.set_id) != Some(&entry.total_items) {
                return Err(DbError::Decode(
                    "Material progress membership count does not match manifest".into(),
                ));
            }
        }
        Ok(counts)
    }

    async fn count_learned_identities(
        &self,
        personal: &DatabaseService,
        changed: &BTreeSet<MaterialSetId>,
    ) -> Result<BTreeMap<MaterialSetId, u32>, DbError> {
        let set_ids = pack_sets(changed);
        let mut counts = BTreeMap::new();
        let mut offset = 0;
        loop {
            let learned: Vec<ProgressIdentity> =
                personal_rows(personal, LearningQuery::MaterialProgressLearned { offset }).await?;
            if learned.is_empty() {
                break;
            }
            let packed = progress::pack_identities(&learned).map_err(DbError::InvalidRequest)?;
            let batch: Vec<LearnedCount> = self
                .0
                .query(
                    world::PROGRESS_LEARNED_COUNTS,
                    vec![json!(packed), json!(set_ids)],
                )
                .await?;
            for row in batch {
                add_count(&mut counts, &row.set_id, row.learned_items)?;
            }
            if learned.len() < progress::MEMBER_BATCH_SIZE as usize {
                break;
            }
            offset += progress::MEMBER_BATCH_SIZE;
        }
        Ok(counts)
    }
}

fn pack_sets(ids: &BTreeSet<MaterialSetId>) -> String {
    ids.iter()
        .map(|id| id.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

fn add_count(
    counts: &mut BTreeMap<MaterialSetId, u32>,
    id: &MaterialSetId,
    value: u32,
) -> Result<(), DbError> {
    let count = counts.entry(id.clone()).or_default();
    *count = count
        .checked_add(value)
        .ok_or_else(|| DbError::Decode("Material progress count overflow".into()))?;
    Ok(())
}

async fn personal_rows<T: DeserializeOwned>(
    personal: &DatabaseService,
    query: LearningQuery,
) -> Result<Vec<T>, DbError> {
    personal
        .learning_query(query)
        .await?
        .into_iter()
        .map(|row| serde_json::from_value(row).map_err(|error| DbError::Decode(error.to_string())))
        .collect()
}

async fn projection_state(personal: &DatabaseService) -> Result<MaterialProgressState, DbError> {
    let rows: Vec<MaterialProgressState> =
        personal_rows(personal, LearningQuery::MaterialProgressState).await?;
    let [state] = rows.as_slice() else {
        return Err(DbError::Decode("Missing material progress state".into()));
    };
    Ok(state.clone())
}
