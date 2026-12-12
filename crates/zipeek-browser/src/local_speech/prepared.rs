use std::rc::Rc;

use js_sys::ArrayBuffer;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Blob;

use super::{operation::rejected, synthesis::synthesize};
use crate::audio::{AudioDecoder, WaveformPeaks};

struct PreparedClip {
    blob: Blob,
    peaks: Vec<f32>,
    duration_seconds: f64,
}

#[derive(Clone)]
pub struct PreparedSpeechAudio(Rc<PreparedClip>);

impl PartialEq for PreparedSpeechAudio {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl PreparedSpeechAudio {
    pub fn peaks(&self) -> &[f32] {
        &self.0.peaks
    }

    pub fn duration_seconds(&self) -> f64 {
        self.0.duration_seconds
    }

    pub(super) fn blob(&self) -> &Blob {
        &self.0.blob
    }

    async fn prepare(text: &str, limit: usize, max_duration: f64) -> Result<Self, JsValue> {
        let blob = synthesize(text, limit).await?;
        let raw: ArrayBuffer = JsFuture::from(blob.array_buffer()).await?.dyn_into()?;
        let mut decoder = AudioDecoder::new()?;
        let decoded = async {
            let audio = decoder.decode(&raw).await?;
            let duration_seconds = audio.duration();
            let channels = audio.number_of_channels();
            if !(0.05..=max_duration).contains(&duration_seconds)
                || !(1..=2).contains(&channels)
                || audio.length() == 0
            {
                return Err(rejected("Invalid decoded pronunciation audio"));
            }
            let pcm = audio.get_channel_data(0)?;
            let peaks = WaveformPeaks::from_samples(&pcm, 32).as_slice().to_vec();
            Ok(Self(Rc::new(PreparedClip {
                blob,
                peaks,
                duration_seconds,
            })))
        }
        .await;
        decoder.close().await;
        decoded
    }
}

pub async fn prepare_matching_audio(text: &str) -> Result<PreparedSpeechAudio, JsValue> {
    PreparedSpeechAudio::prepare(text, 256, 30.0).await
}

pub async fn prepare_record_reference_audio(text: &str) -> Result<PreparedSpeechAudio, JsValue> {
    if text.chars().count() > 200 {
        return Err(rejected("Reference text exceeds 200 characters"));
    }
    PreparedSpeechAudio::prepare(text, 4096, 90.0).await
}
