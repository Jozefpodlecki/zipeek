use js_sys::Uint8Array;
use wasm_bindgen::JsValue;
use zipeek_tts_stt_client::live_protocol::LiveServerFrame;

use super::LiveEvent;

pub(super) fn message(data: &JsValue) -> Result<LiveEvent, JsValue> {
    let bytes = Uint8Array::new(data).to_vec();
    if bytes.len() > 8_256 {
        return Err(JsValue::from_str(
            "Live speech response exceeds frame limit",
        ));
    }
    let frame: LiveServerFrame = postcard::from_bytes(&bytes)
        .map_err(|_| JsValue::from_str("Invalid live speech response"))?;
    Ok(match frame {
        LiveServerFrame::Connected {
            sample_rate: 16_000,
            max_seconds: 30,
            channels: 1,
        } => LiveEvent::Connected,
        LiveServerFrame::Ready => LiveEvent::Ready,
        LiveServerFrame::Partial { text, .. } => LiveEvent::Partial(text),
        LiveServerFrame::Final { text, .. } => LiveEvent::Final(text),
        LiveServerFrame::Error { code } => LiveEvent::Error(
            match code {
                1 => "No speech detected",
                2 => "Recognition unavailable",
                3 => "Recognition worker failed",
                4 => "Live session timed out",
                5 => "Invalid session transition",
                6 => "Unexpected protocol message",
                7 => "Recording is too long",
                8 => "Invalid audio frame",
                _ => "Live recognition failed",
            }
            .into(),
        ),
        LiveServerFrame::Connected { .. } => {
            return Err(JsValue::from_str("Unsupported live speech configuration"));
        }
    })
}
