use web_sys::Storage;
use zipeek_application::practice::{
    PracticeProfile, PracticeProfileError, decode_profiles, encode_profiles, remove_profile,
    save_profile,
};
use zipeek_browser::js_interop::JsInteropError;

const KEY: &str = "zipeek.practice.profiles.v1";

#[derive(Debug, thiserror::Error)]
pub enum PracticeProfilesStoreError {
    #[error(transparent)]
    Profile(#[from] PracticeProfileError),
    #[error(transparent)]
    Storage(#[from] JsInteropError),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PracticeProfilesStore(Storage);

impl PracticeProfilesStore {
    pub fn new(storage: Storage) -> Self {
        Self(storage)
    }

    pub fn read(&self) -> Result<Vec<PracticeProfile>, PracticeProfilesStoreError> {
        match self.0.get_item(KEY).map_err(|error| {
            JsInteropError::new("read Practice profiles", error)
        })? {
            Some(raw) => Ok(decode_profiles(&raw)?),
            None => Ok(Vec::new()),
        }
    }

    fn write(&self, profiles: &[PracticeProfile]) -> Result<(), PracticeProfilesStoreError> {
        let data = encode_profiles(profiles)?;
        self.0.set_item(KEY, &data).map_err(|error| {
            JsInteropError::new("save Practice profiles", error)
        })?;
        Ok(())
    }

    pub fn save(&self, profile: PracticeProfile) -> Result<(), PracticeProfilesStoreError> {
        let mut profiles = self.read()?;
        save_profile(&mut profiles, profile)?;
        self.write(&profiles)
    }

    pub fn remove(&self, name: &str) -> Result<(), PracticeProfilesStoreError> {
        let mut profiles = self.read()?;
        remove_profile(&mut profiles, name)?;
        self.write(&profiles)
    }
}
