use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};
use tauri::{
    AppHandle, Emitter, Manager, Wry,
    plugin::{Builder, TauriPlugin},
};
use zipeek_application::{
    preferences::{PreferenceChange, PreferenceSnapshot},
    service_providers::{AiProvider, PairedServiceIdentity, RemoteHost},
    speech::TtsProvider,
};
use zipeek_native::{
    pairing::PairingBundle,
    preferences::NativePreferences,
    services::speech::{NativeSpeech, SpeechError, SpeechReply},
};

mod store;
use store::CredentialStore;

struct ConnectionState {
    app: AppHandle,
    store: CredentialStore,
    edits: Mutex<()>,
    epoch: AtomicU64,
}

#[derive(Clone)]
pub struct AndroidSpeechConnection(Arc<ConnectionState>);

impl ConnectionState {
    fn preferences(&self) -> Result<PreferenceSnapshot, String> {
        self.app.state::<NativePreferences>().read()
    }

    fn identity(profile: &PairingBundle) -> Result<PairedServiceIdentity, String> {
        let endpoint = profile.endpoint();
        Ok(PairedServiceIdentity {
            host: RemoteHost::new(*endpoint.ip(), endpoint.port())
                .map_err(|error| error.to_string())?,
            device: profile.device().to_owned(),
            certificate_fingerprint: profile.certificate_fingerprint(),
        })
    }

    fn commit(
        &self,
        material: Option<&str>,
        expected: &PreferenceSnapshot,
        provider: AiProvider,
        tts: TtsProvider,
    ) -> Result<(), String> {
        let _edit = self
            .edits
            .lock()
            .map_err(|_| "Paired connection state is busy")?;
        let changes = [
            PreferenceChange {
                path: vec!["ai_provider_preference".into()],
                expected: serde_json::to_value(&expected.preferences.ai_provider_preference)
                    .map_err(|error| error.to_string())?,
                value: serde_json::to_value(provider).map_err(|error| error.to_string())?,
            },
            PreferenceChange {
                path: vec!["tts_provider".into()],
                expected: serde_json::to_value(expected.preferences.tts_provider)
                    .map_err(|error| error.to_string())?,
                value: serde_json::to_value(tts).map_err(|error| error.to_string())?,
            },
        ];
        let previous = match self.store.read() {
            Ok(value) => value,
            Err(_) if material.is_none() => None,
            Err(error) => return Err(format!("{error}; disconnect before pairing again")),
        };
        self.epoch.fetch_add(1, Ordering::SeqCst);
        self.store.write(material)?;
        let result = self.app.state::<NativePreferences>().update(&changes);
        let commit = match result {
            Ok(commit) if commit.error.is_none() => commit,
            result => {
                self.store.write(previous.as_deref()).map_err(
                    |_| "Preference update failed and paired credential restoration failed",
                )?;
                return Err(match result {
                    Ok(commit) => commit
                        .error
                        .unwrap_or_else(|| "Pairing preference update failed".into()),
                    Err(error) => error,
                });
            }
        };
        if commit.changed
            && let Err(error) = self
                .app
                .emit("zipeek-preferences-changed", commit.snapshot.revision)
        {
            tracing::error!(event = "preference_notification_failed", %error);
        }
        Ok(())
    }
}

impl AndroidSpeechConnection {
    pub async fn identity(&self) -> Result<Option<PairedServiceIdentity>, String> {
        let state = self.0.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let _edit = state
                .edits
                .lock()
                .map_err(|_| "Paired connection state is busy")?;
            state
                .store
                .read()?
                .map(|value| {
                    PairingBundle::decode(value.as_bytes())
                        .and_then(|profile| ConnectionState::identity(&profile))
                })
                .transpose()
        })
        .await
        .map_err(|_| "Paired connection status stopped")?
    }

    pub async fn import(&self, provisioned: bool) -> Result<PairedServiceIdentity, String> {
        let state = self.0.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let expected = state.preferences()?;
            let result = (|| {
                let material = state.store.import(provisioned)?;
                let profile = PairingBundle::decode(material.as_bytes())?;
                let identity = ConnectionState::identity(&profile)?;
                state.commit(
                    Some(&material),
                    &expected,
                    AiProvider::Remote {
                        host: identity.host.clone(),
                    },
                    TtsProvider::Local,
                )?;
                Ok(identity)
            })();
            if provisioned {
                state.store.consume_provisioned()?;
            }
            result
        })
        .await
        .map_err(|_| "Pairing import stopped")?
    }

    pub async fn disconnect(&self) -> Result<(), String> {
        let state = self.0.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let expected = state.preferences()?;
            state.commit(
                None,
                &expected,
                AiProvider::Disabled,
                TtsProvider::Automatic,
            )
        })
        .await
        .map_err(|_| "Paired connection removal stopped")?
    }

    pub async fn request(
        &self,
        operation: String,
        bytes: Vec<u8>,
    ) -> Result<SpeechReply, SpeechError> {
        let state = self.0.clone();
        let (profile, selected, epoch) = tauri::async_runtime::spawn_blocking(move || {
            let _edit = state
                .edits
                .lock()
                .map_err(|_| "Paired connection state is busy")?;
            let selected = state.preferences()?.preferences.ai_provider_preference;
            let Some(AiProvider::Remote { host }) = &selected else {
                return Err("Select and pair a remote speech service".to_owned());
            };
            let material = state
                .store
                .read()?
                .ok_or("Import a trusted pairing document before connecting")?;
            let profile = PairingBundle::decode(material.as_bytes())?;
            let identity = ConnectionState::identity(&profile)?;
            if &identity.host != host {
                return Err("Saved host does not match the paired server; pair again".into());
            }
            Ok::<_, String>((profile, selected, state.epoch.load(Ordering::SeqCst)))
        })
        .await
        .map_err(|_| SpeechError::TaskFailed)?
        .map_err(SpeechError::Transport)?;
        let result = NativeSpeech::new()
            .request_paired(&profile, operation, bytes)
            .await;
        let state = self.0.clone();
        let current = tauri::async_runtime::spawn_blocking(move || {
            state.epoch.load(Ordering::SeqCst) == epoch
                && state
                    .preferences()
                    .is_ok_and(|value| value.preferences.ai_provider_preference == selected)
        })
        .await
        .map_err(|_| SpeechError::TaskFailed)?;
        if !current {
            return Err(SpeechError::Transport(
                "Speech connection changed; request cancelled".into(),
            ));
        }
        result
    }
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("paired-speech-store")
        .setup(|app, api| {
            let handle =
                api.register_android_plugin("com.jozef.zipeek", "PairedSpeechStorePlugin")?;
            app.manage(AndroidSpeechConnection(Arc::new(ConnectionState {
                app: app.clone(),
                store: CredentialStore::new(handle),
                edits: Mutex::new(()),
                epoch: AtomicU64::new(0),
            })));
            Ok(())
        })
        .build()
}
