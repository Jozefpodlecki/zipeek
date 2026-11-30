use std::io::{Cursor, Read};

use zip::ZipArchive;

use super::{
    UnicodeImportError, UNIHAN_MEMBER_NAME, UNIHAN_MEMBER_SHA256,
    UNIHAN_MEMBER_SIZE,
};

pub(super) fn read_unihan_member(archive_bytes: &[u8]) -> Result<Vec<u8>, UnicodeImportError> {
    let mut archive = ZipArchive::new(Cursor::new(archive_bytes))?;
    let mut member = archive.by_name(UNIHAN_MEMBER_NAME)?;
    if member.size() != UNIHAN_MEMBER_SIZE {
        return Err(UnicodeImportError::ArchiveMemberSize {
            name: UNIHAN_MEMBER_NAME,
            expected: UNIHAN_MEMBER_SIZE,
            actual: member.size(),
        });
    }
    let mut bytes = Vec::with_capacity(UNIHAN_MEMBER_SIZE as usize);
    member.read_to_end(&mut bytes)?;
    if bytes.len() as u64 != UNIHAN_MEMBER_SIZE {
        return Err(UnicodeImportError::ArchiveMemberSize {
            name: UNIHAN_MEMBER_NAME,
            expected: UNIHAN_MEMBER_SIZE,
            actual: bytes.len() as u64,
        });
    }
    let actual = crate::sha256_hex(&bytes);
    if actual != UNIHAN_MEMBER_SHA256 {
        return Err(UnicodeImportError::ArchiveMemberChecksum {
            name: UNIHAN_MEMBER_NAME,
            actual,
        });
    }
    Ok(bytes)
}


