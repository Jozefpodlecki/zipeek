use crate::courses::MaterialRepository;
use crate::platform::database::queries::DbError;
use std::collections::BTreeSet;
use thiserror::Error;
use zipeek_core::material::AcquisitionKind;
use zipeek_db::acquisition::AcquisitionOperation;
use zipeek_pedagogy::learning::study_sets::{CharacterStudySet, StudyItem, StudyKind};
use zipeek_services::ServiceError;
use zipeek_services::database::DatabaseService;

#[derive(Debug, Error)]
pub enum CharacterSetError {
    #[error(transparent)]
    Dictionary(#[from] DbError),
    #[error(transparent)]
    Storage(#[from] ServiceError),
    #[error("Acquired material membership is incomplete")]
    Incomplete,
}

#[derive(Clone)]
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

    pub async fn read(&self) -> Result<Vec<CharacterStudySet>, CharacterSetError> {
        let acquired = self
            .personal
            .material_acquisitions(AcquisitionOperation::List)
            .await?
            .into_iter()
            .map(|row| row.set_id)
            .collect::<BTreeSet<_>>();
        let mut sets = Vec::new();
        for set in self.materials.material_sets().await? {
            if !acquired.contains(&set.id) {
                continue;
            }
            let kind = match set.kind {
                AcquisitionKind::Character => StudyKind::Character,
                AcquisitionKind::Radical => StudyKind::Radical,
                _ => continue,
            };
            let mut items = Vec::new();
            let mut offset = 0;
            while offset < set.member_count {
                let page = self
                    .materials
                    .material_previews(&set.id, offset, 200)
                    .await?;
                if page.is_empty() {
                    return Err(CharacterSetError::Incomplete);
                }
                offset += u32::try_from(page.len()).map_err(|_| CharacterSetError::Incomplete)?;
                items.extend(page.into_iter().map(|row| {
                    StudyItem {
                        identity: row.membership.material_id,
                        glyph: row.label,
                        answer: [row.pronunciation, row.explanation]
                            .into_iter()
                            .filter(|text| !text.is_empty())
                            .collect::<Vec<_>>()
                            .join(" · "),
                    }
                }));
            }
            if items.is_empty() {
                return Err(CharacterSetError::Incomplete);
            }
            sets.push(CharacterStudySet {
                id: set.id.to_string(),
                title: set.title,
                kind,
                items,
            });
        }
        Ok(sets)
    }
}
