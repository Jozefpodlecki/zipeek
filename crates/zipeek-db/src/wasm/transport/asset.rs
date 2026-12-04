use js_sys::Uint8Array;
use wasm_bindgen_futures::JsFuture;
use web_sys::Window;

use super::super::{JsInteropError, manifest::DictionaryAsset};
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
        window: &Window,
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
        let crypto = window
            .crypto()
            .map_err(|error| JsInteropError::new("Accessing browser crypto", error))?;
        let digest = JsFuture::from(
            crypto
                .subtle()
                .digest_with_str_and_u8_array("SHA-256", &self.bytes)
                .map_err(|error| JsInteropError::new("Hashing dictionary asset", error))?,
        )
        .await
        .map_err(|error| JsInteropError::new("Hashing dictionary asset", error))?;
        let actual = Uint8Array::new(&digest)
            .to_vec()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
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
