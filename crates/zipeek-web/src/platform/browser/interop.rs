use js_sys::{Array, Function, Object, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use zipeek_services::message;

pub fn js_property(target: &JsValue, key: &str) -> Result<JsValue, String> {
    Reflect::get(target, &JsValue::from_str(key)).map_err(message)
}

pub fn js_call(target: &JsValue, name: &str, values: &[JsValue]) -> Result<JsValue, String> {
    let function = js_property(target, name)?
        .dyn_into::<Function>()
        .map_err(|_| format!("Browser storage does not support {name}"))?;
    let args = Array::new();
    for value in values {
        args.push(value);
    }
    function.apply(target, &args).map_err(message)
}

pub async fn await_js(value: JsValue) -> Result<JsValue, String> {
    JsFuture::from(Promise::resolve(&value))
        .await
        .map_err(message)
}

pub fn js_options(key: &str, value: &JsValue) -> Result<JsValue, String> {
    let options = Object::new();
    Reflect::set(&options, &JsValue::from_str(key), value).map_err(message)?;
    Ok(options.into())
}
