use std::{collections::BTreeSet, slice};

pub use zipeek_core::material::{MaterialAcquisition, MaterialSetId};

pub const INITIALIZE: &str = r#"
CREATE TABLE IF NOT EXISTS material_acquisitions (
    set_id VARCHAR PRIMARY KEY CHECK (
        regexp_full_match(set_id, '[a-z][a-z0-9]*(-[a-z0-9]+)*') AND length(set_id) <= 96
    )
);
"#;

pub const READ: &str = "SELECT set_id FROM material_acquisitions ORDER BY set_id";
pub const ACQUIRE: &str =
    "INSERT INTO material_acquisitions (set_id) VALUES (?) ON CONFLICT (set_id) DO NOTHING";
pub const REMOVE: &str = "DELETE FROM material_acquisitions WHERE set_id = ?";
pub const FIND: &str = "SELECT set_id FROM material_acquisitions WHERE set_id = ?";

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AcquisitionOperation {
    List,
    Acquire { set_id: MaterialSetId },
    Remove { set_id: MaterialSetId },
    Merge { set_ids: Vec<MaterialSetId> },
}

pub const MAX_ACQUISITIONS: usize = 1024;
const MAX_BACKUP_BYTES: usize = 128 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum AcquisitionBatchError {
    #[error("Too many acquired material sets")]
    TooMany,
    #[error("Duplicate acquired material identity")]
    Duplicate,
}

pub fn validate_set_ids(ids: &[MaterialSetId]) -> Result<(), AcquisitionBatchError> {
    if ids.len() > MAX_ACQUISITIONS {
        return Err(AcquisitionBatchError::TooMany);
    }
    let unique = ids.iter().collect::<BTreeSet<_>>();
    if unique.len() != ids.len() {
        return Err(AcquisitionBatchError::Duplicate);
    }
    Ok(())
}

impl AcquisitionOperation {
    pub fn requested_sets(&self) -> &[MaterialSetId] {
        match self {
            Self::List => &[],
            Self::Acquire { set_id } | Self::Remove { set_id } => slice::from_ref(set_id),
            Self::Merge { set_ids } => set_ids,
        }
    }

    pub fn mutation_sql(&self) -> &'static str {
        match self {
            Self::Remove { .. } => REMOVE,
            _ => ACQUIRE,
        }
    }

    pub fn validate(&self) -> Result<(), AcquisitionBatchError> {
        validate_set_ids(self.requested_sets())
    }

    pub fn satisfied_by(&self, rows: &[MaterialAcquisition]) -> bool {
        match self {
            Self::Remove { set_id } => !rows.iter().any(|row| &row.set_id == set_id),
            _ => self
                .requested_sets()
                .iter()
                .all(|id| rows.iter().any(|row| &row.set_id == id)),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AcquisitionBackupError {
    #[error("Acquisition backup is too large")]
    TooLarge,
    #[error("Unsupported acquisition backup format")]
    Format,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Batch(#[from] AcquisitionBatchError),
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AcquisitionBackup {
    format: String,
    version: u32,
    set_ids: Vec<MaterialSetId>,
}

impl AcquisitionBackup {
    const FORMAT: &'static str = "zipeek-material-acquisitions";
    const VERSION: u32 = 1;
}

pub fn encode_backup(rows: &[MaterialAcquisition]) -> Result<String, AcquisitionBackupError> {
    let set_ids = rows
        .iter()
        .map(|row| row.set_id.clone())
        .collect::<Vec<_>>();
    validate_set_ids(&set_ids)?;
    Ok(serde_json::to_string_pretty(&AcquisitionBackup {
        format: AcquisitionBackup::FORMAT.into(),
        version: AcquisitionBackup::VERSION,
        set_ids,
    })?)
}

pub fn decode_backup(text: &str) -> Result<Vec<MaterialSetId>, AcquisitionBackupError> {
    if text.len() > MAX_BACKUP_BYTES {
        return Err(AcquisitionBackupError::TooLarge);
    }
    let backup: AcquisitionBackup = serde_json::from_str(text)?;
    if backup.format != AcquisitionBackup::FORMAT || backup.version != AcquisitionBackup::VERSION {
        return Err(AcquisitionBackupError::Format);
    }
    validate_set_ids(&backup.set_ids)?;
    Ok(backup.set_ids)
}

#[cfg(test)]
mod tests {
    use std::error::Error as ErrorError;

    use super::{AcquisitionOperation, MaterialAcquisition, decode_backup, encode_backup};

    #[test]
    fn backup_round_trip_and_duplicate_rejection() -> Result<(), Box<dyn ErrorError>> {
        let row = MaterialAcquisition {
            set_id: "grammar-direction".parse()?,
        };
        let backup = encode_backup(&[row.clone()])?;
        assert_eq!(decode_backup(&backup)?, vec![row.set_id.clone()]);
        assert!(encode_backup(&[row.clone(), row.clone()]).is_err());
        assert!(
            AcquisitionOperation::Merge {
                set_ids: vec![row.set_id.clone(), row.set_id]
            }
            .validate()
            .is_err()
        );
        assert!(
            decode_backup(
                r#"{"format":"zipeek-material-acquisitions","version":1,"set_ids":["INVALID"]}"#
            )
            .is_err()
        );
        Ok(())
    }
}
