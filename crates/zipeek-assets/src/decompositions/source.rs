use serde::{Deserialize, Serialize};
use std::str;

use crate::inputs::{SourceFile, VerifiedInputs};

use super::DecompositionSourceError;

pub const REPOSITORY: &str = "https://github.com/amake/cjk-decomp.git";
pub const SOURCE_NAME: &str = "cjk-decomposition";
pub const DATA_FILE: &str = "cjk-decomp.txt";
pub const LICENSE_FILE: &str = "CJK-DECOMP-LICENSE.txt";
pub const README_FILE: &str = "CJK-DECOMP-README.md";

#[derive(Debug, Deserialize, Serialize)]
pub struct DecompositionSourceIndex {
    pub repository: String,
    pub revision: String,
    pub files: Vec<SourceFile>,
    pub license: SourceFile,
    pub readme: SourceFile,
}

impl DecompositionSourceIndex {
    pub fn new(
        revision: String,
        corpus: &[u8],
        license: &[u8],
        readme: &[u8],
    ) -> Result<Self, DecompositionSourceError> {
        validate_notices(license, readme)?;
        let index = Self {
            repository: REPOSITORY.to_owned(),
            revision,
            files: vec![SourceFile::from_bytes(DATA_FILE, corpus)],
            license: SourceFile::from_bytes(LICENSE_FILE, license),
            readme: SourceFile::from_bytes(README_FILE, readme),
        };
        index.validate()?;
        Ok(index)
    }

    pub fn validate(&self) -> Result<(), DecompositionSourceError> {
        if self.repository != REPOSITORY
            || self.revision.len() != 40
            || !self.revision.bytes().all(|byte| byte.is_ascii_hexdigit())
            || self.files.len() != 1
            || self.files[0].path != DATA_FILE
            || self.license.path != LICENSE_FILE
            || self.readme.path != README_FILE
            || self
                .files
                .iter()
                .chain([&self.license, &self.readme])
                .any(|file| {
                    file.size_bytes == 0
                        || file.sha256.len() != 64
                        || !file.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
        {
            return Err(DecompositionSourceError::InvalidSource(
                "Invalid CJK Decomposition source index".into(),
            ));
        }
        Ok(())
    }

    pub fn source_id(&self) -> String {
        format!("cjk-decomposition-{}", self.revision)
    }

    pub fn provenance_url(&self) -> String {
        format!("https://github.com/amake/cjk-decomp/tree/{}", self.revision)
    }

    pub fn verified_corpus<'a>(
        &self,
        inputs: &'a VerifiedInputs,
    ) -> Result<&'a [u8], DecompositionSourceError> {
        self.validate()?;
        let source = inputs
            .source(SOURCE_NAME)
            .ok_or(DecompositionSourceError::MissingSource)?;
        let [corpus] = source.members() else {
            return Err(DecompositionSourceError::InvalidSource(
                "Expected exactly one verified decomposition corpus file".into(),
            ));
        };
        if !corpus.path().ends_with(DATA_FILE) || !self.files[0].matches(corpus.bytes()) {
            return Err(DecompositionSourceError::InvalidSource(
                "Decomposition corpus does not match the pinned index".into(),
            ));
        }
        let notice = |file: &SourceFile| {
            inputs
                .notices()
                .iter()
                .find(|notice| {
                    notice.path().ends_with(file.path.as_str()) && file.matches(notice.bytes())
                })
                .map(|notice| notice.bytes())
                .ok_or_else(|| {
                    DecompositionSourceError::InvalidSource(format!(
                        "Missing verified decomposition notice {}",
                        file.path
                    ))
                })
        };
        validate_notices(notice(&self.license)?, notice(&self.readme)?)?;
        Ok(corpus.bytes())
    }
}

fn validate_notices(license: &[u8], readme: &[u8]) -> Result<(), DecompositionSourceError> {
    let license = str::from_utf8(license)?;
    let readme = str::from_utf8(readme)?;
    if !license.contains("Apache License")
        || !license.contains("Version 2.0")
        || !readme.contains("Gavin Grover")
        || !readme.contains("Apache Licence")
    {
        return Err(DecompositionSourceError::InvalidSource(
            "Expected the upstream Apache 2.0 licence and attribution README".into(),
        ));
    }
    Ok(())
}
