use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Blob;
use zipeek_tts_stt_client::pronunciation_protocol::*;
pub use zipeek_tts_stt_client::pronunciation_protocol::{
    AssessmentResult, SyllableComparison, UnavailableReason,
};

use super::{
    browser_api::decode_audio, error::SpeechError, lifecycle::OperationGuard, operation::*,
    recording_pcm,
};

pub async fn assess_recording(
    url: &str,
    references: &[(String, Blob)],
) -> Result<AssessmentResult, JsValue> {
    if !(1..=MAX_SYLLABLES).contains(&references.len()) {
        return Err(rejected(
            "A reading-specific reference of one to eight syllables is required",
        ));
    }
    let (generation, abort) = begin(OperationKind::Recording)?;
    let _operation = OperationGuard::new(generation);
    let learner_wav = recording_pcm(url).await?;
    let mut clips = Vec::new();
    for (reading, blob) in references {
        if !active(generation) {
            return Err(SpeechError::Cancelled.into());
        }
        if !(1.0..=8_000_000.0).contains(&blob.size()) {
            return Err(rejected("Reference audio is too large"));
        }
        let data = JsFuture::from(blob.array_buffer())
            .await?
            .dyn_into::<ArrayBuffer>()?;
        let wav = decode_audio(data).await?;
        clips.push(ReferenceSyllable {
            reading: reading.clone(),
            wav,
        });
    }
    let request = AssessmentRequest {
        learner_wav,
        references: clips,
    };
    if !request.is_valid() {
        return Err(rejected("Recording or reference exceeds assessment limits"));
    }
    let bytes = postcard::to_allocvec(&request)
        .map_err(|_| rejected("Could not encode pronunciation request"))?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(rejected("Pronunciation request is too large"));
    }
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    let response = speech_environment()?
        .http
        .fetch(
            ASSESSMENT_PATH,
            "POST",
            Some(ASSESSMENT_CONTENT_TYPE),
            Some(&Uint8Array::from(bytes.as_slice()).into()),
            Some(&abort),
        )
        .await?;
    if response.headers().get("Content-Type")?.as_deref() != Some(ASSESSMENT_CONTENT_TYPE) {
        return Err(rejected("Unexpected pronunciation response type"));
    }
    let data = JsFuture::from(response.array_buffer()?)
        .await?
        .dyn_into::<ArrayBuffer>()?;
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    if data.byte_length() as usize > MAX_RESULT_BYTES {
        return Err(rejected("Pronunciation response is too large"));
    }
    let result = AssessmentResult::decode(&Uint8Array::new(&data).to_vec())
        .ok_or_else(|| rejected("Invalid pronunciation response"))?;
    if let AssessmentResult::Compared(syllables) = &result {
        if syllables.len() != references.len()
            || syllables
                .iter()
                .zip(references)
                .any(|(syllable, (reading, _))| syllable.reading != *reading)
        {
            return Err(rejected(
                "Pronunciation reference did not match the request",
            ));
        }
    }
    Ok(result)
}
