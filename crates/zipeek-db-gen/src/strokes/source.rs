use std::{collections::BTreeMap, fs, path::Path};

use super::{
    StrokeImportError,
    domain::{HanziCharacter, SourceIndex, StrokeRecord},
    git::{GitBlobReader, GitObjectCache, GitObjectId},
};
use crate::inputs::SourceFile;

struct StrokeInventory<'a> {
    characters: BTreeMap<HanziCharacter, (&'a SourceFile, GitObjectId)>,
    license: GitObjectId,
}

pub(super) struct StrokeSource {
    pub(super) identity: SourceIndex,
    cache: GitObjectCache,
}

impl StrokeSource {
    pub(super) fn open(path: &Path, bytes: &[u8]) -> Result<Self, StrokeImportError> {
        let identity: SourceIndex = serde_json::from_slice(bytes)?;
        identity.validate()?;
        let notice = path.with_file_name(&identity.license.path);
        let license = fs::read(&notice).map_err(|source| StrokeImportError::NoticeRead { path: notice, source })?;
        if !identity.license.matches(&license) {
            return Err(StrokeImportError::Checksum { path: identity.license.path.clone() });
        }
        let cache = GitObjectCache::new(path);
        Ok(Self { identity, cache })
    }

    fn inventory(&self) -> Result<StrokeInventory<'_>, StrokeImportError> {
        let mut objects = self.cache.inventory(&self.identity.revision)?;
        let mut characters = BTreeMap::new();
        for file in &self.identity.files {
            let character = HanziCharacter::from_path(Path::new(&file.path))?;
            let id = objects.remove(&file.path).ok_or_else(|| StrokeImportError::Invalid(format!("Missing pinned path {}", file.path)))?;
            if characters.insert(character, (file, id)).is_some() {
                return Err(StrokeImportError::Invalid(format!("Duplicate character {}", character.as_char())));
            }
        }
        let license = objects.remove(&self.identity.license.path)
            .ok_or_else(|| StrokeImportError::Invalid("Missing pinned Arphic licence".into()))?;
        Ok(StrokeInventory { characters, license })
    }

    fn verify_blob(reader: &mut GitBlobReader, file: &SourceFile, id: &GitObjectId) -> Result<Vec<u8>, StrokeImportError> {
        let bytes = reader.read(id, file.size_bytes)?;
        if !file.matches(&bytes) {
            return Err(StrokeImportError::Checksum { path: file.path.clone() });
        }
        Ok(bytes)
    }

    pub(super) fn acquire(&self) -> Result<usize, StrokeImportError> {
        self.cache.initialize(&self.identity.repository, &self.identity.revision)?;
        let inventory = self.inventory()?;
        let mut ids: Vec<_> = inventory.characters.values().map(|(_, id)| id.clone()).collect();
        ids.push(inventory.license.clone());
        let fetched = self.cache.acquire(&ids)?;
        let fetched_characters = inventory.characters.values().filter(|(_, id)| fetched.contains(id)).count();
        let mut reader = self.cache.reader()?;
        Self::verify_blob(&mut reader, &self.identity.license, &inventory.license)?;
        for (file, id) in inventory.characters.values() {
            Self::verify_blob(&mut reader, file, id)?;
        }
        reader.finish()?;
        println!(
            "Hanzi Writer characters: {} cached, {} missing and fetched, {} verified",
            inventory.characters.len() - fetched_characters,
            fetched_characters,
            inventory.characters.len()
        );
        Ok(inventory.characters.len())
    }

    pub(super) fn records(&self) -> Result<impl Iterator<Item = Result<StrokeRecord, StrokeImportError>> + '_, StrokeImportError> {
        let inventory = self.inventory()?;
        let mut reader = self.cache.reader()?;
        Self::verify_blob(&mut reader, &self.identity.license, &inventory.license)?;
        let mut reader = Some(reader);
        let mut entries = inventory.characters.into_iter();
        Ok(std::iter::from_fn(move || {
            if let Some((character, (file, id))) = entries.next() {
                let result = reader.as_mut().ok_or_else(|| StrokeImportError::Invalid("Closed stroke reader".into()))
                    .and_then(|reader| Self::verify_blob(reader, file, &id))
                    .and_then(|bytes| StrokeRecord::parse(character, &bytes));
                Some(result)
            } else {
                reader.take().and_then(|reader| reader.finish().err()).map(|error| Err(error.into()))
            }
        }))
    }
}
