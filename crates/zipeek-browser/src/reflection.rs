use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

pub fn property(object: &JsValue, key: &str) -> Result<JsValue, JsValue> {
    Reflect::get(object, &JsValue::from_str(key))
}

pub fn method(object: &JsValue, name: &str) -> Result<Function, JsValue> {
    property(object, name)?
        .dyn_into::<Function>()
        .map_err(|_| JsValue::from_str(&format!("Browser method unavailable: {name}")))
}

