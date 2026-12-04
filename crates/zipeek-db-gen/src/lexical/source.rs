use super::LexicalImportError;
use crate::sha256_hex;
use zipeek_assets::inputs::VerifiedInputs;
use std::{fs, path::Path};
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
        for (name, expected) in [
            (
                "vocabulary-categories",
                &self.dictionary.category_catalogue_sha256,
            ),
            (
                "grammar-patterns",
                &self.dictionary.grammar_catalogue_sha256,
            ),
        ] {
            let source = inputs
                .source(name)
                .ok_or(LexicalImportError::Catalogue(name))?;
            if sha256_hex(source.file().bytes()) != *expected {
                return Err(LexicalImportError::Catalogue(name));
            }
        }
        if self.dictionary.taxonomy_version != crate::reference_data::TAXONOMY_VERSION {
            return Err(LexicalImportError::Catalogue("taxonomy version"));
        }
        Ok(())
    }
}
