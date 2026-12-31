use crate::speech_wav::encode_mono_pcm16;
use zipeek_local_tls::SPEECH_URL;
use zipeek_tts_stt_client::acoustic_protocol::ANALYSIS_PATH;
use zipeek_tts_stt_client::cache_protocol::*;
use zipeek_tts_stt_client::pronunciation_protocol::ASSESSMENT_PATH;

use js_sys::global;

use web_sys::Window;

use crate::audio::AudioDecoder;

use super::error::SpeechError;
use js_sys::{Array, ArrayBuffer, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AbortController, Headers, RequestCache, RequestCredentials, RequestInit, RequestMode, Response,
    ResponseInit,
};

pub(super) fn property(target: &JsValue, name: &str) -> Result<JsValue, JsValue> {
    Reflect::get(target, &JsValue::from_str(name))
}

pub(super) fn assign(target: &JsValue, name: &str, value: &JsValue) -> Result<(), JsValue> {
    Reflect::set(target, &JsValue::from_str(name), value).map(|_| ())
}

pub(super) fn invoke(
    target: &JsValue,
    method: &str,
    values: &[JsValue],
) -> Result<JsValue, JsValue> {
    let function = property(target, method)?
        .dyn_into::<Function>()
        .map_err(|_| JsValue::from_str(&format!("Missing browser method: {method}")))?;
    let arguments = Array::new();
    for value in values {
        arguments.push(value);
    }
    function.apply(target, &arguments)
}

pub(super) async fn wait(value: JsValue) -> Result<JsValue, JsValue> {
    JsFuture::from(Promise::resolve(&value)).await
}

#[derive(Clone)]
pub(super) struct SpeechHttp {
    window: Window,
}

impl SpeechHttp {
    pub fn new(window: Window) -> Self {
        Self { window }
    }
    pub(super) async fn fetch(
        &self,
        path: &str,
        method: &str,
        kind: Option<&str>,
        data: Option<&JsValue>,
        controller: Option<&AbortController>,
    ) -> Result<Response, JsValue> {
        if tauri_available() {
            return native_speech_response(path, method, data).await;
        }
        let options = RequestInit::new();
        options.set_method(method);
        options.set_mode(RequestMode::Cors);
        options.set_cache(RequestCache::NoStore);
        options.set_credentials(RequestCredentials::Omit);
        if let Some(data) = data {
            options.set_body(data);
        }
        if let Some(kind) = kind {
            let headers = Headers::new()?;
            headers.set("Content-Type", kind)?;
            options.set_headers(headers.as_ref());
        }
        if let Some(controller) = controller {
            options.set_signal(Some(&controller.signal()));
        }
        let window = &self.window;
        let response = JsFuture::from(
            window.fetch_with_str_and_init(&format!("{SPEECH_URL}{path}"), &options),
        )
        .await
        .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?
        .dyn_into::<Response>()?;
        if !response.ok() && !matches!(path, CACHE_PATH | CACHE_PAGE_PATH | CACHE_AUDIO_PATH) {
            let status = response.status();
            let detail = JsFuture::from(response.text()?)
                .await?
                .as_string()
                .unwrap_or_default();
            return Err(JsValue::from_str(&format!(
                "Local speech service {status}: {}",
                detail.chars().take(300).collect::<String>()
            )));
        }
        Ok(response)
    }

    pub(super) async fn object_url_response(&self, url: &str) -> Result<Response, JsValue> {
        let window = &self.window;
        JsFuture::from(window.fetch_with_str(url))
            .await?
            .dyn_into::<Response>()
    }
}

pub(super) async fn decode_audio(data: ArrayBuffer) -> Result<Vec<u8>, JsValue> {
    let mut decoder = AudioDecoder::new()?;
    let result = async {
        let buffer = decoder
            .decode(&data)
            .await
            .map_err(|_| JsValue::from(SpeechError::DecodeFailed))?;
        let sample_rate = buffer.sample_rate() as u32;
        let duration = buffer.duration();
        let length = buffer.length() as usize;
        let channels = buffer.number_of_channels() as usize;
        if duration <= 0.0
            || duration > 30.0
            || !(1..=2).contains(&channels)
            || !(8000..=192000).contains(&sample_rate)
            || length == 0
            || length > sample_rate as usize * 30
        {
            return Err(SpeechError::InvalidAudio.into());
        }
        let mut mono = vec![0.0_f32; length];
        for channel in 0..channels {
            let samples = buffer.get_channel_data(channel as u32)?;
            if samples.len() != length {
                return Err(SpeechError::InvalidAudio.into());
            }
            for (index, sample) in mono.iter_mut().enumerate() {
                *sample += samples[index] / channels as f32;
            }
        }
        encode_mono_pcm16(&mono, sample_rate).map_err(|_| JsValue::from(SpeechError::InvalidAudio))
    }
    .await;
    decoder.close().await;
    result
}

pub(super) fn tauri_available() -> bool {
    property(&global(), "__TAURI__")
        .ok()
        .is_some_and(|value| value.is_object() && !value.is_null())
}

async fn native_speech_response(
    path: &str,
    method: &str,
    data: Option<&JsValue>,
) -> Result<Response, JsValue> {
    let (path, query) = path
        .split_once('?')
        .map_or((path, None), |(path, query)| (path, Some(query)));
    let operation = match (method, path) {
        ("GET", "/v1/capabilities") => "capabilities",
        ("POST", "/v1/tts") => "tts",
        ("POST", "/v1/tts/test") => "tts-test",
        ("POST", "/v1/tts/regenerate") => "tts-regenerate",
        ("POST", "/v1/tts/expressive") => "tts-expressive",
        ("POST", "/v1/tts/expressive/test") => "tts-expressive-test",
        ("POST", "/v1/stt") => "stt",
        ("POST", ANALYSIS_PATH) => "analyze",
        ("POST", ASSESSMENT_PATH) => "assess-pronunciation",
        ("POST", CACHE_PATH) => "tts-cache",
        ("POST", CACHE_AUDIO_PATH) => "tts-cache-audio",
        ("POST", CACHE_PAGE_PATH) => "tts-cache-page",
        _ => return Err(JsValue::from_str("Unsupported native speech operation")),
    };
    let bytes = match (operation, data) {
        ("capabilities", _) => Array::new(),
        (
            "tts" | "tts-regenerate" | "tts-test" | "tts-expressive" | "tts-expressive-test",
            Some(value),
        ) => {
            let text = value
                .as_string()
                .ok_or_else(|| JsValue::from_str("TTS text expected"))?;
            {
                let result = Array::new();
                for byte in text.as_bytes() {
                    result.push(&JsValue::from_f64(f64::from(*byte)));
                }
                result
            }
        }
        (
            "stt"
            | "analyze"
            | "assess-pronunciation"
            | "tts-cache"
            | "tts-cache-audio"
            | "tts-cache-page",
            Some(value),
        ) => Array::from(&Uint8Array::new(value)),
        _ => return Err(JsValue::from_str("Speech body missing")),
    };
    let args = Object::new();
    let wire_operation = match query {
        Some(query) => format!(
            "{operation}:{}",
            query
                .strip_prefix("speaker=")
                .ok_or_else(|| JsValue::from_str("Invalid speech query"))?
        ),
        None => operation.to_owned(),
    };
    assign(&args, "operation", &JsValue::from_str(&wire_operation))?;
    assign(&args, "bytes", &bytes.into())?;
    let tauri = property(&global(), "__TAURI__")?;
    let core = property(&tauri, "core")?;
    let reply = wait(invoke(
        &core,
        "invoke",
        &[JsValue::from_str("speech_request"), args.into()],
    )?)
    .await?;
    let response_bytes = property(&reply, "bytes")?;
    let mut body = Uint8Array::new(&response_bytes).to_vec();
    let headers = Headers::new()?;
    let content_type = property(&reply, "content_type")?
        .as_string()
        .ok_or_else(|| JsValue::from(SpeechError::TransportFailed))?;
    headers.set("Content-Type", &content_type)?;
    let options = ResponseInit::new();
    options.set_status(
        if matches!(
            operation,
            "tts-cache" | "tts-cache-audio" | "tts-cache-page"
        ) {
            property(&reply, "status")?
                .as_f64()
                .ok_or_else(|| JsValue::from(SpeechError::TransportFailed))? as u16
        } else {
            200
        },
    );
    options.set_headers(headers.as_ref());
    Response::new_with_opt_u8_array_and_init(Some(&mut body), &options)
}
