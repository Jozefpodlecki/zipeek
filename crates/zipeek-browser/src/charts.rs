use web_sys::Document;

use js_sys::{Array, Function, Reflect};
use wasm_bindgen::{JsCast, JsValue, prelude::*};
use web_sys::{HtmlCanvasElement, Url};

#[wasm_bindgen(inline_js = r#"
    export async function loadChartModule(url) {
        return import(url);
    }
"#)]
unsafe extern "C" {
    #[wasm_bindgen(catch, js_name = loadChartModule)]
    async fn load_chart_module(url: &str) -> Result<JsValue, JsValue>;
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "Chart")]
    type RawChart;

    #[wasm_bindgen(method, catch, js_name = destroy)]
    fn destroy_chart(this: &RawChart) -> Result<(), JsValue>;
}

pub struct ChartInstance(Option<RawChart>);

impl ChartInstance {
    pub async fn create(
        canvas: &HtmlCanvasElement,
        configuration: &JsValue,
    ) -> Result<Self, JsValue> {
        let document = canvas
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Chart canvas has no owner document"))?;
        let module_url = chart_module_url(&document)?;
        let module = unsafe { load_chart_module(&module_url).await? };
        let constructor =
            Reflect::get(&module, &JsValue::from_str("Chart"))?.dyn_into::<Function>()?;
        let register = Reflect::get(constructor.as_ref(), &JsValue::from_str("register"))?
            .dyn_into::<Function>()?;
        let components = Array::new();
        for name in [
            "DoughnutController",
            "ArcElement",
            "BarController",
            "BarElement",
            "CategoryScale",
            "LinearScale",
        ] {
            let component = Reflect::get(&module, &JsValue::from_str(name))?;
            if component.is_null() || component.is_undefined() {
                return Err(JsValue::from_str(&format!(
                    "Chart.js component {name} is unavailable"
                )));
            }
            components.push(&component);
        }
        register.apply(constructor.as_ref(), &components)?;
        let arguments = Array::new();
        arguments.push(canvas.as_ref());
        arguments.push(configuration);
        let chart = Reflect::construct(&constructor, &arguments)?;
        Ok(Self(Some(chart.unchecked_into())))
    }

    pub fn destroy(&mut self) -> Result<(), JsValue> {
        if let Some(chart) = &self.0 {
            chart.destroy_chart()?;
            self.0 = None;
        }
        Ok(())
    }
}

impl Drop for ChartInstance {
    fn drop(&mut self) {
        let _ = self.destroy();
    }
}

fn chart_module_url(document: &Document) -> Result<String, JsValue> {
    let base_uri = document
        .base_uri()?
        .ok_or_else(|| JsValue::from_str("Document baseURI is unavailable"))?;
    Ok(Url::new_with_base("vendor/summary/summary.mjs", &base_uri)?.href())
}
