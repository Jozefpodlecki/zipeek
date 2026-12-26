use crate::preferences::{PreferencesError, PreferencesStore};
use zipeek_application::notifications::Subscription;
use zipeek_application::practice::*;

#[derive(Debug, thiserror::Error)]
pub enum PracticeProfilesStoreError {
    #[error(transparent)]
    Profile(#[from] PracticeProfileError),
    #[error(transparent)]
    Preferences(#[from] PreferencesError),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PracticeProfilesStore(PreferencesStore);

impl PracticeProfilesStore {
    pub fn new(preferences: PreferencesStore) -> Self {
        Self(preferences)
    }

    pub fn read(&self) -> Result<Vec<PracticeProfile>, PracticeProfilesStoreError> {
        let preferences = self.0.read_checked()?;
        let json = format!(
            "[{}]",
            preferences
                .practice_profiles
                .values()
                .cloned()
                .collect::<Vec<_>>()
                .join(",")
        );
        Ok(decode_profiles(&json)?)
    }

    pub fn subscribe(&self, listener: impl Fn() + 'static) -> Subscription {
        self.0.subscribe(listener)
    }

    async fn change(
        &self,
        change: impl FnOnce(&mut Vec<PracticeProfile>) -> Result<(), PracticeProfileError>,
    ) -> Result<(), PracticeProfilesStoreError> {
        let mut validation: Result<(), PracticeProfileError> = Ok(());
        self.0
            .update(|preferences| {
                validation = (|| {
                    let json = format!(
                        "[{}]",
                        preferences
                            .practice_profiles
                            .values()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(",")
                    );
                    let mut profiles = decode_profiles(&json)?;
                    change(&mut profiles)?;
                    let encoded = encode_profiles(&profiles)?;
                    let profiles = decode_profiles(&encoded)?;
                    preferences.practice_profiles = profiles
                        .into_iter()
                        .map(|profile| {
                            let encoded = serde_json::to_string(&profile)?;
                            Ok::<_, PracticeProfileError>((profile.name.clone(), encoded))
                        })
                        .collect::<Result<_, PracticeProfileError>>()?;
                    Ok(())
                })();
            })
            .await?;
        validation?;
        Ok(())
    }

    pub async fn save(&self, profile: PracticeProfile) -> Result<(), PracticeProfilesStoreError> {
        self.change(move |profiles| save_profile(profiles, profile))
            .await
    }

    pub async fn remove(&self, name: &str) -> Result<(), PracticeProfilesStoreError> {
        self.change(|profiles| remove_profile(profiles, name)).await
    }
}
