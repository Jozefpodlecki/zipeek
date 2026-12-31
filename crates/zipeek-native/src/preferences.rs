use std::{path::Path, sync::Mutex};
use zipeek_application::preferences::*;

use crate::atomic_file::AtomicFile;

pub struct NativePreferences {
    file: AtomicFile,
    snapshot: Mutex<PreferenceSnapshot>,
}

impl NativePreferences {
    pub fn open(root: &Path) -> Result<Self, String> {
        let file = AtomicFile::new(root.join("preferences.json"))?;
        let preferences: Preferences = match file.read()? {
            Some(bytes) => serde_json::from_slice(&bytes)
                .map_err(|error| format!("Read native preferences: {error}"))?,
            None => Preferences::default(),
        };
        preferences.validate().map_err(|error| error.to_string())?;
        Ok(Self {
            file,
            snapshot: Mutex::new(PreferenceSnapshot {
                revision: 0,
                preferences,
            }),
        })
    }

    pub fn read(&self) -> Result<PreferenceSnapshot, String> {
        self.snapshot
            .lock()
            .map(|snapshot| snapshot.clone())
            .map_err(|_| "Native preference state unavailable".into())
    }

    pub fn update(&self, changes: &[PreferenceChange]) -> Result<PreferenceCommit, String> {
        let mut snapshot = self
            .snapshot
            .lock()
            .map_err(|_| "Native preference state unavailable")?;
        let preferences = match apply_preference_changes(&snapshot.preferences, changes) {
            Ok(preferences) => preferences,
            Err(error) => {
                return Ok(PreferenceCommit {
                    snapshot: snapshot.clone(),
                    error: Some(error.to_string()),
                    changed: false,
                });
            }
        };
        if preferences == snapshot.preferences {
            return Ok(PreferenceCommit {
                snapshot: snapshot.clone(),
                error: None,
                changed: false,
            });
        }
        let revision = snapshot
            .revision
            .checked_add(1)
            .ok_or("Preference revision exhausted")?;
        let bytes = serde_json::to_vec_pretty(&preferences).map_err(|error| error.to_string())?;
        if let Err(error) = self.file.replace(&bytes) {
            return Ok(PreferenceCommit {
                snapshot: snapshot.clone(),
                error: Some(error),
                changed: false,
            });
        }
        *snapshot = PreferenceSnapshot {
            revision,
            preferences,
        };
        Ok(PreferenceCommit {
            snapshot: snapshot.clone(),
            error: None,
            changed: true,
        })
    }
}
