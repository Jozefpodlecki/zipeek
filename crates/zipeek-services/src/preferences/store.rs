use super::PreferencesError;
use web_sys::Storage;
use zipeek_application::preferences::{KEY, Preferences};
use zipeek_browser::storage::StorageGeneration;

#[derive(Clone, Debug, PartialEq)]
pub struct PreferencesStore {
    storage: Storage,
    generation: Option<StorageGeneration>,
}

impl PreferencesStore {
    pub fn new(storage: &Storage, generation: Option<StorageGeneration>) -> Self {
        Self {
            storage: storage.clone(),
            generation,
        }
    }

    pub fn read(&self) -> Preferences {
        match self.read_document() {
            Ok(settings) => settings,
            Err(PreferencesError::Invalid(error)) => {
                log::warn!("Invalid preferences JSON, using defaults: {error}");
                Preferences::default()
            }
            Err(PreferencesError::Read(error)) => {
                log::warn!("Cannot read browser preferences: {error:?}");
                Preferences::default()
            }
            Err(error) => {
                log::warn!("{error}");
                Preferences::default()
            }
        }
    }

    pub fn read_checked(&self) -> Result<Preferences, PreferencesError> {
        self.ensure_current()?;
        self.read_document()
    }

    fn read_document(&self) -> Result<Preferences, PreferencesError> {
        let raw = self.storage.get_item(KEY).map_err(PreferencesError::Read)?;
        match raw {
            Some(raw) => Preferences::parse(&raw).map_err(PreferencesError::Invalid),
            None => Ok(Preferences::default()),
        }
    }

    pub fn ensure_initialized(&self) -> Result<(), PreferencesError> {
        self.ensure_current()?;
        match self.storage.get_item(KEY) {
            Ok(Some(_)) => Ok(()),
            Ok(None) => self.write(&Preferences::default()),
            Err(error) => Err(PreferencesError::Read(error)),
        }
    }

    pub fn update(&self, change: impl FnOnce(&mut Preferences)) -> Result<(), PreferencesError> {
        let mut settings = self.read_checked()?;
        change(&mut settings);
        self.write(&settings)
    }

    pub fn recording_enabled(&self) -> Result<bool, PreferencesError> {
        Ok(self.read_checked()?.learning_history_enabled)
    }

    pub fn set_recording_enabled(&self, enabled: bool) -> Result<(), PreferencesError> {
        self.update(|settings| settings.learning_history_enabled = enabled)
    }

    pub fn ensure_current(&self) -> Result<(), PreferencesError> {
        if let Some(generation) = &self.generation {
            generation.ensure_current()?;
        }
        Ok(())
    }

    fn write(&self, settings: &Preferences) -> Result<(), PreferencesError> {
        self.ensure_current()?;
        let json = serde_json::to_string(settings).map_err(PreferencesError::Serialize)?;
        self.storage
            .set_item(KEY, &json)
            .map_err(PreferencesError::Write)
    }
}
