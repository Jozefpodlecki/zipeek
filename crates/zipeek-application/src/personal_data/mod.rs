pub mod backup;

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("Invalid backup: {0}")]
    InvalidBackup(String),
    #[error("Unsupported personal-data category: {0}")]
    UnknownCategory(String),
}
