use zipeek_core::cedict::normalize_pronunciation;
use super::LexicalImportError;
use crate::reference_data;
use crate::sha256_hex;
use std::{fs, path::Path};
use zipeek_assets::inputs::VerifiedInputs;
use zipeek_data_protocol::{Dictionary, decode_dictionary};

#[derive(Debug)]
pub struct CompiledDictionary {
    pub(crate) dictionary: Dictionary,
    pub(crate) sha256: String,
    pub(crate) size_bytes: usize,
}

impl CompiledDictionary {
    pub fn read(path: &Path) -> Result<Self, LexicalImportError> {
        let bytes = fs::read(path).map_err(|source| LexicalImportError::Read {
            path: path.to_owned(),
            source,
        })?;
        let dictionary = decode_dictionary(&bytes)?;
        if let Some(visual) = &dictionary.visual {
            visual.verify_fingerprints(&dictionary.entries, sha256_hex, normalize_pronunciation)
                .map_err(|error| LexicalImportError::Source(error.to_string()))?;
        }
        for entry in &dictionary.entries {
            if entry.id.get() > i32::MAX as u32 {
                return Err(LexicalImportError::EntryId(entry.id.get()));
            }
        }
        Ok(Self {
            dictionary,
            sha256: sha256_hex(&bytes),
            size_bytes: bytes.len(),
        })
    }

    pub(super) fn verify_catalogues(
        &self,
        inputs: &VerifiedInputs,
    ) -> Result<(), LexicalImportError> {
        let name = "vocabulary-categories";
        let source = inputs
            .source(name)
            .ok_or(LexicalImportError::Catalogue(name))?;
        if sha256_hex(source.file().bytes()) != self.dictionary.category_catalogue_sha256 {
            return Err(LexicalImportError::Catalogue(name));
        }
        if self.dictionary.taxonomy_version != reference_data::TAXONOMY_VERSION {
            return Err(LexicalImportError::Catalogue("taxonomy version"));
        }
        Ok(())
    }
}
