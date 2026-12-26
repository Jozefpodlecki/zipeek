mod ownership;
pub use ownership::{
    PlaybackOwnership, PlaybackRegistration, configure_playback_ownership, playback_cancelled,
    playback_is_current, playback_was_cancelled, register_playback, reserve_playback, stop_before,
};
mod listeners;
pub use listeners::PlaybackListeners;
mod decoder;
mod playback;
mod waveform;

pub use decoder::{AudioDecoder, DecodedAudioMetadata};
pub use playback::AudioService;
#[cfg(feature = "local-speech")]
pub(crate) use playback::{PlaybackCompletion, PlaybackMedia};
pub use waveform::WaveformPeaks;

use std::rc::Rc;

use js_sys::ArrayBuffer;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Blob;

#[derive(Clone, Debug)]
pub struct AudioClips(Rc<[Blob]>);

impl PartialEq for AudioClips {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl AudioClips {
    pub fn new(clips: Vec<Blob>) -> Result<Self, JsValue> {
        if clips.is_empty() || clips.iter().any(|clip| clip.size() <= 0.0) {
            return Err(JsValue::from_str("No playable audio clips"));
        }
        Ok(Self(clips.into()))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Blob> {
        self.0.iter()
    }

    pub async fn waveform(&self) -> Result<WaveformPeaks, JsValue> {
        let mut decoder = AudioDecoder::new()?;
        let result = async {
            let mut samples = Vec::new();
            for clip in self.iter() {
                let buffer: ArrayBuffer = JsFuture::from(clip.array_buffer()).await?.dyn_into()?;
                let decoded = decoder.decode(&buffer).await?;
                let length = decoded.length() as usize;
                if decoded.number_of_channels() == 0
                    || length == 0
                    || length > 4_000_000usize.saturating_sub(samples.len())
                {
                    return Err(JsValue::from_str("Invalid pronunciation audio duration"));
                }
                let channel = decoded.get_channel_data(0)?;
                samples.extend(channel);
            }
            Ok(WaveformPeaks::from_samples(&samples, 40))
        }
        .await;
        decoder.close().await;
        result
    }
}
