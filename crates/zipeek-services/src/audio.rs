use crate::{
    AppServices, ServiceError,
    tauri::{EventSubscription, TauriClient, TauriEvents},
};
use futures::future::LocalBoxFuture;
use serde::Serialize;
use std::rc::Rc;
use wasm_bindgen::JsValue;
use zipeek_browser::audio::*;

struct NativePlaybackOwnership {
    client: Rc<TauriClient>,
    _subscription: EventSubscription,
}

#[derive(Serialize)]
struct PlaybackSequence {
    sequence: u64,
}

impl PlaybackOwnership for NativePlaybackOwnership {
    fn reserve(&self) -> LocalBoxFuture<'static, Result<u64, JsValue>> {
        let client = self.client.clone();
        Box::pin(async move {
            match client.invoke::<_, Option<u64>>("audio_reserve", &()).await {
                Ok(Some(sequence)) => Ok(sequence),
                Ok(None) => Err(playback_cancelled()),
                Err(error) => {
                    let failure = js_sys::Error::new(&error.to_string());
                    failure.set_name("PlaybackCoordinationError");
                    Err(failure.into())
                }
            }
        })
    }
    fn validate(&self, sequence: u64) -> LocalBoxFuture<'static, Result<bool, JsValue>> {
        let client = self.client.clone();
        Box::pin(async move {
            client
                .invoke("audio_validate", &PlaybackSequence { sequence })
                .await
                .map_err(|error| JsValue::from_str(&error.to_string()))
        })
    }
}

impl AppServices {
    pub async fn connect_audio_ownership(&self) -> Result<(), ServiceError> {
        if !self.runtime().supports_desktop_controls() {
            return Ok(());
        }
        let client = self.native()?;
        let acknowledgement = client.clone();
        let subscription = TauriEvents::new(&client)?
            .listen::<u64, _>("zipeek-audio-superseded", move |event| match event {
                Ok(sequence) => {
                    stop_before(sequence);
                    let client = acknowledgement.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        if let Err(error) = client
                            .invoke::<_, ()>("audio_acknowledge", &PlaybackSequence { sequence })
                            .await
                        {
                            log::error!("Cannot acknowledge playback replacement: {error}");
                        }
                    });
                }
                Err(error) => log::error!("Invalid playback replacement event: {error}"),
            })
            .await?;
        client.invoke::<_, ()>("audio_connect", &()).await?;
        configure_playback_ownership(Rc::new(NativePlaybackOwnership {
            client,
            _subscription: subscription,
        }));
        Ok(())
    }
}
