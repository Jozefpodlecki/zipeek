use js_sys::Array;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, ResizeObserver};

pub struct ElementResizeObserver {
    observer: ResizeObserver,
    _callback: Closure<dyn FnMut(Array, ResizeObserver)>,
}

impl ElementResizeObserver {
    pub fn new(mut on_resize: impl FnMut() + 'static) -> Result<Self, JsValue> {
        let callback = Closure::new(move |_: Array, _: ResizeObserver| on_resize());
        let observer = ResizeObserver::new(callback.as_ref().unchecked_ref())?;
        Ok(Self {
            observer,
            _callback: callback,
        })
    }

    pub fn observe(&self, element: &Element) {
        self.observer.observe(element);
    }
}

impl Drop for ElementResizeObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
