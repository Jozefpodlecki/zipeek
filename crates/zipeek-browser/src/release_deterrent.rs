use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = r#"
    export function trigger_debugger() {
        debugger;
    }
"#)]
unsafe extern "C" {
    fn trigger_debugger();
}

pub fn checkpoint() {
    trigger_debugger();
}
