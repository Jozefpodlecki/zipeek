use serde::{Deserialize, Serialize};

use crate::sha256_hex;

#[derive(Debug, Deserialize, Serialize)]
pub struct SourceFile {
    pub path: String,
    pub size_bytes: usize,
    pub sha256: String,
}

impl SourceFile {
    pub fn from_bytes(path: impl Into<String>, bytes: &[u8]) -> Self {
        Self {
            path: path.into(),
            size_bytes: bytes.len(),
            sha256: sha256_hex(bytes),
        }
    }

    pub fn matches(&self, bytes: &[u8]) -> bool {
        bytes.len() == self.size_bytes && sha256_hex(bytes).eq_ignore_ascii_case(&self.sha256)
    }
}
