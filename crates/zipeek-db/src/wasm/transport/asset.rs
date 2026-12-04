use js_sys::Uint8Array;

use super::super::{SubtleCryptoService, manifest::DictionaryAsset};
use super::{AssetIntegrityError, DecompressionError, compression::GzipDecoder};

pub(super) struct DownloadedAsset {
    bytes: Vec<u8>,
    expected: DictionaryAsset,
}

pub(super) struct VerifiedAsset(DownloadedAsset);

impl DownloadedAsset {
    pub fn new(bytes: Vec<u8>, expected: DictionaryAsset) -> Self {
        Self { bytes, expected }
    }

    pub async fn verify_integrity(
        self,
        crypto: &SubtleCryptoService,
        operation: &'static str,
    ) -> Result<VerifiedAsset, AssetIntegrityError> {
        if self.bytes.len() as u64 != self.expected.size_bytes {
            return Err(AssetIntegrityError::SizeMismatch {
                operation,
                path: self.expected.path.clone(),
                expected: self.expected.size_bytes,
                actual: self.bytes.len() as u64,
            });
        }
        let actual = crypto.sha256(&self.bytes).await?.to_string();
        if !actual.eq_ignore_ascii_case(&self.expected.sha256) {
            return Err(AssetIntegrityError::ChecksumMismatch {
                operation,
                path: self.expected.path.clone(),
            });
        }
        Ok(VerifiedAsset(self))
    }
}

impl VerifiedAsset {
    pub async fn decompress(
        self,
        expected: DictionaryAsset,
    ) -> Result<DownloadedAsset, DecompressionError> {
        let bytes = GzipDecoder::decode(&self.0.bytes).await?;
        Ok(DownloadedAsset::new(bytes, expected))
    }

    pub fn into_bytes(self) -> Uint8Array {
        Uint8Array::from(self.0.bytes.as_slice())
    }
}
