use crate::contracts::validate_learning_snapshot_size;

use super::super::personal_storage::PERSONAL_DATABASE_FILENAME;
use zipeek_browser::storage::PrivateStorage;
use super::SnapshotError;

pub(super) async fn read_snapshot_bytes(
    storage: &PrivateStorage,
) -> Result<Vec<u8>, SnapshotError> {
    let file = storage.open_file(PERSONAL_DATABASE_FILENAME).await?;
    let size = file.size()?;
    validate_learning_snapshot_size(size).map_err(SnapshotError::SizeLimit)?;
    let bytes = file.read_bytes().await?;
    if bytes.len() as u64 != size {
        return Err(SnapshotError::Changed);
    }
    Ok(bytes)
}
