use crate::ServiceError;
use crate::database::DatabaseService;
use serde_json::json;
use zipeek_core::WordId;
use zipeek_core::material::*;
use zipeek_db::acquisition::*;
use zipeek_db::word_sets::MAX_WORDS;
use zipeek_db::world::{self, MaterialPreview, MembershipRow};

use super::MaterialRepository;
use crate::dictionary::DbError;

#[derive(Debug, thiserror::Error)]
pub enum MaterialAcquisitionError {
    #[error(transparent)]
    Dictionary(#[from] DbError),
    #[error(transparent)]
    Storage(#[from] ServiceError),
    #[error("Material set no longer exists")]
    Missing,
    #[error("Material set is empty")]
    Empty,
    #[error("Material set has not been acquired")]
    NotAcquired,
    #[error("Material ownership removal was not verified")]
    NotRemoved,
    #[error(transparent)]
    Backup(#[from] AcquisitionBackupError),
}

pub struct AcquisitionReceipt {
    pub set: MaterialSet,
    pub owned: Vec<MaterialAcquisition>,
}

impl MaterialRepository {
    pub async fn acquire_set(
        &self,
        personal: &DatabaseService,
        id: &MaterialSetId,
    ) -> Result<AcquisitionReceipt, MaterialAcquisitionError> {
        let set = self
            .material_set(id)
            .await?
            .ok_or(MaterialAcquisitionError::Missing)?;
        if set.member_count == 0 {
            return Err(MaterialAcquisitionError::Empty);
        }
        let owned = personal
            .material_acquisitions(AcquisitionOperation::Acquire { set_id: id.clone() })
            .await?;
        if !owned.iter().any(|row| &row.set_id == id) {
            return Err(MaterialAcquisitionError::NotAcquired);
        }
        Ok(AcquisitionReceipt { set, owned })
    }

    pub async fn remove_acquisition(
        &self,
        personal: &DatabaseService,
        id: &MaterialSetId,
    ) -> Result<(), MaterialAcquisitionError> {
        let operation = AcquisitionOperation::Remove { set_id: id.clone() };
        let rows = personal.material_acquisitions(operation.clone()).await?;
        if !operation.satisfied_by(&rows) {
            return Err(MaterialAcquisitionError::NotRemoved);
        }
        Ok(())
    }

    pub async fn export_acquisitions(
        &self,
        personal: &DatabaseService,
    ) -> Result<String, MaterialAcquisitionError> {
        let rows = personal
            .material_acquisitions(AcquisitionOperation::List)
            .await?;
        Ok(encode_backup(&rows)?)
    }

    pub async fn restore_acquisitions(
        &self,
        personal: &DatabaseService,
        text: &str,
    ) -> Result<(), MaterialAcquisitionError> {
        let set_ids = decode_backup(text)?;
        if set_ids.is_empty() {
            return Ok(());
        }
        let ids = set_ids
            .iter()
            .map(MaterialSetId::as_str)
            .collect::<Vec<_>>()
            .join(",");
        let sets: Vec<MaterialSet> = self.0.query(world::ACQUIRED_SETS, vec![json!(ids)]).await?;
        if set_ids
            .iter()
            .any(|id| !sets.iter().any(|set| &set.id == id))
        {
            return Err(MaterialAcquisitionError::Missing);
        }
        if sets.iter().any(|set| set.member_count == 0) {
            return Err(MaterialAcquisitionError::Empty);
        }
        let operation = AcquisitionOperation::Merge { set_ids };
        let rows = personal.material_acquisitions(operation.clone()).await?;
        if !operation.satisfied_by(&rows) {
            return Err(MaterialAcquisitionError::NotAcquired);
        }
        Ok(())
    }

    pub async fn acquired_sets(
        &self,
        personal: &DatabaseService,
    ) -> Result<Vec<MaterialSet>, MaterialAcquisitionError> {
        let owned = personal
            .material_acquisitions(AcquisitionOperation::List)
            .await?;
        if owned.is_empty() {
            return Ok(Vec::new());
        }
        let ids = owned
            .iter()
            .map(|row| row.set_id.as_str())
            .collect::<Vec<_>>()
            .join(",");
        Ok(self.0.query(world::ACQUIRED_SETS, vec![json!(ids)]).await?)
    }

    pub async fn acquired_vocabulary_sets(
        &self,
        personal: &DatabaseService,
    ) -> Result<Vec<MaterialSet>, MaterialAcquisitionError> {
        Ok(self
            .acquired_sets(personal)
            .await?
            .into_iter()
            .filter(|set| set.kind == AcquisitionKind::Vocabulary)
            .collect())
    }

    pub async fn acquired_vocabulary_ids(
        &self,
        personal: &DatabaseService,
        id: &MaterialSetId,
    ) -> Result<Vec<WordId>, MaterialAcquisitionError> {
        let set = self
            .acquired_vocabulary_sets(personal)
            .await?
            .into_iter()
            .find(|set| &set.id == id)
            .ok_or(MaterialAcquisitionError::Missing)?;
        if set.member_count as usize > MAX_WORDS {
            return Err(DbError::InvalidRequest(
                "Collection exceeds the Practice snapshot limit".into(),
            )
            .into());
        }
        let mut ids = Vec::new();
        for offset in (0..set.member_count).step_by(200) {
            for row in self.material_members(id, offset, 200).await? {
                match row
                    .material()
                    .map_err(|error| DbError::Decode(error.to_string()))?
                {
                    AcquirableMaterial::Vocabulary(word) => ids.push(word),
                    _ => {
                        return Err(
                            DbError::Decode("Unexpected vocabulary membership".into()).into()
                        );
                    }
                }
            }
        }
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }

    pub async fn acquired_members(
        &self,
        personal: &DatabaseService,
        kind: AcquisitionKind,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<MembershipRow>, MaterialAcquisitionError> {
        validate_limit(limit)?;
        let acquired = personal
            .material_acquisitions(AcquisitionOperation::List)
            .await?;
        if acquired.is_empty() {
            return Ok(Vec::new());
        }
        let ids = acquired
            .into_iter()
            .map(|row| row.set_id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let query = format!(
            r#"
SELECT kind, row_number() OVER (ORDER BY material_id)::UINTEGER AS position, material_id
FROM (
    SELECT DISTINCT kind, material_id
    FROM ({}) members
    WHERE kind = ? AND set_id IN (SELECT unnest(string_split(?, ',')))
) owned
ORDER BY material_id
LIMIT ? OFFSET ?
"#,
            world::MEMBERSHIP
        );
        let rows: Vec<MembershipRow> = self
            .0
            .query(
                &query,
                vec![json!(kind), json!(ids), json!(limit), json!(offset)],
            )
            .await?;
        for row in &rows {
            row.material()
                .map_err(|error| DbError::Decode(error.to_string()))?;
        }
        Ok(rows)
    }

    pub async fn world_regions(&self) -> Result<Vec<WorldRegion>, DbError> {
        self.0.query(world::REGIONS, vec![]).await
    }

    pub async fn world_inventory(&self) -> Result<Vec<WorldFeature>, DbError> {
        self.0.query(world::INVENTORY, vec![]).await
    }

    pub async fn world_feature(
        &self,
        id: &WorldFeatureId,
    ) -> Result<Option<WorldFeature>, DbError> {
        let mut rows: Vec<WorldFeature> = self.0.query(world::FEATURE, vec![json!(id)]).await?;
        Ok(rows.pop())
    }

    pub async fn feature_sets(
        &self,
        id: &WorldFeatureId,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<MaterialSet>, DbError> {
        validate_limit(limit)?;
        self.0
            .query(
                world::FEATURE_SET_PAGE,
                vec![json!(id), json!(limit), json!(offset)],
            )
            .await
    }

    pub async fn material_sets(&self) -> Result<Vec<MaterialSet>, DbError> {
        self.0.query(&world::sets_query(false), vec![]).await
    }

    pub async fn material_set(&self, id: &MaterialSetId) -> Result<Option<MaterialSet>, DbError> {
        let mut rows: Vec<MaterialSet> = self.0.query(world::MATERIAL_SET, vec![json!(id)]).await?;
        Ok(rows.pop())
    }

    pub async fn material_members(
        &self,
        id: &MaterialSetId,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<MembershipRow>, DbError> {
        validate_limit(limit)?;
        let rows: Vec<MembershipRow> = self
            .0
            .query(
                &world::members_query(),
                vec![json!(id), json!(limit), json!(offset)],
            )
            .await?;
        for row in &rows {
            row.material()
                .map_err(|error| DbError::Decode(error.to_string()))?;
        }
        Ok(rows)
    }

    pub async fn material_previews(
        &self,
        id: &MaterialSetId,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<MaterialPreview>, DbError> {
        self.search_material_previews(id, "", offset, limit).await
    }

    pub async fn search_material_previews(
        &self,
        id: &MaterialSetId,
        search: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<MaterialPreview>, DbError> {
        validate_limit(limit)?;
        let search = search.trim();
        if search.len() > 512 {
            return Err(DbError::InvalidRequest(
                "Material search is too long".into(),
            ));
        }
        let mut parameters = vec![json!(id)];
        if !search.is_empty() {
            parameters.push(json!(search));
        }
        parameters.extend([json!(limit), json!(offset)]);
        let rows: Vec<MaterialPreview> = self
            .0
            .query(&world::preview_query(!search.is_empty()), parameters)
            .await?;
        for row in &rows {
            row.membership
                .material()
                .map_err(|error| DbError::Decode(error.to_string()))?;
        }
        Ok(rows)
    }

    pub async fn pinyin_examples(&self, id: &PinyinItemId) -> Result<Vec<PinyinExample>, DbError> {
        self.0.query("SELECT position, example_text, explanation FROM pinyin_examples WHERE item_id = ? ORDER BY position", vec![json!(id)]).await
    }
}

impl MaterialRepository {
    pub async fn grammar_teaching(&self, pattern_id: u32) -> Result<Vec<GrammarTeaching>, DbError> {
        self.0.query(
            r#"SELECT e.id, e.label, e.explanation, e.orthography_code, e.example_text,
    (SELECT t.text FROM grammar_example_transcriptions t WHERE t.example_id = e.id ORDER BY t.ordinal, t.system_code LIMIT 1) AS pronunciation,
    (SELECT t.text FROM grammar_example_translations t WHERE t.example_id = e.id ORDER BY t.ordinal, t.language_code LIMIT 1) AS translation
FROM grammar_teaching e WHERE e.pattern_id = ? ORDER BY e.id"#,
            vec![json!(pattern_id)],
        ).await
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct GrammarTeaching {
    pub id: u32,
    pub label: String,
    pub explanation: String,
    pub orthography_code: String,
    pub example_text: String,
    pub pronunciation: Option<String>,
    pub translation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct PinyinExample {
    pub position: u32,
    pub example_text: String,
    pub explanation: String,
}

fn validate_limit(limit: u32) -> Result<(), DbError> {
    if !(1..=200).contains(&limit) {
        return Err(DbError::InvalidRequest(
            "Material page size must be between 1 and 200".into(),
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct WorldSetLink {
    pub feature_id: WorldFeatureId,
    pub set_id: MaterialSetId,
}
impl MaterialRepository {
    pub async fn world_set_links(&self) -> Result<Vec<WorldSetLink>, DbError> {
        self.0.query("SELECT feature_id, set_id FROM world_feature_sets ORDER BY feature_id, display_order", vec![]).await
    }
}
