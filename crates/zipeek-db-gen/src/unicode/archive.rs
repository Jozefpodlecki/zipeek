use async_zip::base::read1::seek::ZipArchiveReader;
use futures_util::io::{AsyncReadExt, Cursor};

use super::{UNIHAN_MEMBER_NAME, UNIHAN_MEMBER_SHA256, UNIHAN_MEMBER_SIZE, UnicodeImportError};

pub(super) async fn read_unihan_member(
    archive_bytes: &[u8],
) -> Result<Vec<u8>, UnicodeImportError> {
    let mut archive = ZipArchiveReader::open(Cursor::new(archive_bytes)).await?;
    let index = archive
        .find(UNIHAN_MEMBER_NAME.as_bytes())?
        .next()
        .ok_or(UnicodeImportError::ArchiveMemberMissing(UNIHAN_MEMBER_NAME))?;

    let declared_size = archive.cdrs()[index].uncompressed_size()?;
    verify_size(declared_size)?;

    let mut entry = archive.file(index).await?;
    let mut bytes = Vec::with_capacity(UNIHAN_MEMBER_SIZE as usize);
    (&mut entry)
        .take(UNIHAN_MEMBER_SIZE + 1)
        .read_to_end(&mut bytes)
        .await?;
    verify_size(bytes.len() as u64)?;

    let actual = crate::sha256_hex(&bytes);
    if actual != UNIHAN_MEMBER_SHA256 {
        return Err(UnicodeImportError::ArchiveMemberChecksum {
            name: UNIHAN_MEMBER_NAME,
            actual,
        });
    }

    Ok(bytes)
}

fn verify_size(actual: u64) -> Result<(), UnicodeImportError> {
    if actual != UNIHAN_MEMBER_SIZE {
        return Err(UnicodeImportError::ArchiveMemberSize {
            name: UNIHAN_MEMBER_NAME,
            expected: UNIHAN_MEMBER_SIZE,
            actual,
        });
    }
    Ok(())
}
