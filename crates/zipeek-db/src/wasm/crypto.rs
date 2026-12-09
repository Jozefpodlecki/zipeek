use std::fmt::{self, Display, Formatter};

use js_sys::{ArrayBuffer, Uint8Array};
use thiserror::Error;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Crypto, SubtleCrypto};

use zipeek_browser::js_interop::JsInteropError;

#[derive(Clone)]
pub struct CryptoService(Crypto);

impl CryptoService {
    pub fn new(crypto: Crypto) -> Self {
        Self(crypto)
    }

    pub fn subtle(&self) -> SubtleCryptoService {
        SubtleCryptoService::new(self.0.subtle())
    }
}

#[derive(Clone)]
pub struct SubtleCryptoService(SubtleCrypto);

impl SubtleCryptoService {
    pub fn new(crypto: SubtleCrypto) -> Self {
        Self(crypto)
    }

    pub async fn sha256(&self, bytes: &[u8]) -> Result<Sha256Digest, CryptoError> {
        let pending = self
            .0
            .digest_with_str_and_u8_array("SHA-256", bytes)
            .map_err(|error| JsInteropError::new("Starting SHA-256 digest", error))?;
        let buffer = JsFuture::from(pending)
            .await
            .map_err(|error| JsInteropError::new("Computing SHA-256 digest", error))?
            .dyn_into::<ArrayBuffer>()
            .map_err(|_| CryptoError::InvalidBuffer)?;
        let bytes = Uint8Array::new(&buffer).to_vec();
        Sha256Digest::try_from(bytes.as_slice())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sha256Digest([u8; 32]);

impl TryFrom<&[u8]> for Sha256Digest {
    type Error = CryptoError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        let digest = bytes
            .try_into()
            .map_err(|_| CryptoError::InvalidLength(bytes.len()))?;
        Ok(Self(digest))
    }
}

impl Display for Sha256Digest {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error(transparent)]
    Browser(#[from] JsInteropError),
    #[error("SHA-256 did not return an ArrayBuffer")]
    InvalidBuffer,
    #[error("Expected a 32-byte SHA-256 digest, received {0} bytes")]
    InvalidLength(usize),
}
