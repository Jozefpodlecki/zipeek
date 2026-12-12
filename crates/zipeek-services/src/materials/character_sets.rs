use super::{MaterialAcquisitionError, MaterialRepository};
use crate::database::DatabaseService;
use crate::dictionary::DbError;
use thiserror::Error;
use zipeek_core::material::{AcquisitionKind, MaterialSetId};
use zipeek_pedagogy::learning::study_sets::{CharacterStudySet, StudyItem, StudyKind};

#[derive(Debug, Error)]
pub enum CharacterSetError {
    #[error(transparent)]
    Dictionary(#[from] DbError),
    #[error(transparent)]
    Acquisition(#[from] MaterialAcquisitionError),
    #[error("Character or radical collection is not acquired")]
    Unavailable,
    #[error("Acquired material membership is incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq)]
pub struct CharacterSetRepository {
    personal: DatabaseService,
    materials: MaterialRepository,
}

impl CharacterSetRepository {
    pub fn new(personal: DatabaseService, materials: MaterialRepository) -> Self {
        Self {
            personal,
            materials,
        }
    }

    pub async fn read_set(
        &self,
        id: &MaterialSetId,
    ) -> Result<CharacterStudySet, CharacterSetError> {
        let set = self
            .materials
            .acquired_sets(&self.personal)
            .await?
            .into_iter()
            .find(|set| &set.id == id)
            .ok_or(CharacterSetError::Unavailable)?;
        let kind = match set.kind {
            AcquisitionKind::Character => StudyKind::Character,
            AcquisitionKind::Radical => StudyKind::Radical,
            _ => return Err(CharacterSetError::Unavailable),
        };
        let mut items = Vec::new();
        for offset in (0..set.member_count).step_by(200) {
            let page = self.materials.material_previews(id, offset, 200).await?;
            for row in page {
                if row.membership.kind != set.kind {
                    return Err(CharacterSetError::Incomplete);
                }
                let answer = [row.pronunciation, row.explanation]
                    .into_iter()
                    .filter(|text| !text.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
                items.push(StudyItem {
                    identity: row.membership.material_id,
                    glyph: row.label,
                    answer,
                });
            }
        }
        if items.is_empty() || items.len() != set.member_count as usize {
            return Err(CharacterSetError::Incomplete);
        }
        Ok(CharacterStudySet {
            id: set.id.to_string(),
            title: set.title,
            kind,
            items,
        })
    }
}
