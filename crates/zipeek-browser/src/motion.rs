use wasm_bindgen::JsValue;
use web_sys::{MediaQueryList, Window};

pub fn motion_preference(window: &Window) -> Result<Option<MediaQueryList>, JsValue> {
    window.match_media("(prefers-reduced-motion: reduce)")
}

pub fn reduced_motion_query(window: &Window) -> Option<MediaQueryList> {
    motion_preference(window).ok().flatten()
}

pub fn prefers_reduced_motion(window: &Window) -> bool {
    reduced_motion_query(window).is_some_and(|query| query.matches())
}
