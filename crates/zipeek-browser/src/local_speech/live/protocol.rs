use std::str::from_utf8;

use js_sys::Uint8Array;
use wasm_bindgen::JsValue;

use super::LiveEvent;

pub(super) fn message(data: &JsValue) -> Result<LiveEvent, JsValue> {
    let bytes = Uint8Array::new(data).to_vec();
    match bytes.as_slice() {
        [0x81, 0x80, 0x3e, 0, 0, 30, 0, 1] => Ok(LiveEvent::Connected),
        [0x82] => Ok(LiveEvent::Ready),
        [kind @ (0x83 | 0x84), _, _, _, _, text @ ..] if text.len() <= 8192 => {
            let text = from_utf8(text)
                .map_err(|_| JsValue::from_str("Invalid live transcript UTF-8"))?
                .to_owned();
            if *kind == 0x83 {
                Ok(LiveEvent::Partial(text))
            } else {
                Ok(LiveEvent::Final(text))
            }
        }
        [0x85, error] => Ok(LiveEvent::Error(
            match error {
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
        )),
        _ => Err(JsValue::from_str("Unexpected live speech response")),
    }
}
