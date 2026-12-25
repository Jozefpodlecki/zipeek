use wasm_bindgen::JsValue;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::button::IconButton;

#[derive(Properties, PartialEq)]
pub struct StoragePathProps {
    pub path: AttrValue,
    pub action: Callback<MouseEvent>,
    pub icon: IconData,
    pub label: AttrValue,
}

#[function_component(StoragePath)]
pub fn storage_path(props: &StoragePathProps) -> Html {
    html! {
        <div class="flex min-w-0 items-center gap-2">
            <span class="min-w-0 break-all font-mono text-xs select-text">{&props.path}</span>
            <IconButton
                on_click={props.action.clone()}
                label={props.label.clone()}
                title={props.label.clone()}
                class="inline-flex size-8 shrink-0 items-center justify-center rounded-lg border border-line hover:bg-surface"
                icon={props.icon}
                width="16"
                height="16"
            />
        </div>
    }
}

pub fn format_size(bytes: Option<u64>) -> String {
    bytes
        .map(|bytes| format!("{bytes} bytes ({:.2} MiB)", bytes as f64 / 1_048_576.0))
        .unwrap_or_else(|| "Not available".into())
}

pub fn format_modified(seconds: u64) -> String {
    let date = js_sys::Date::new(&JsValue::from_f64(seconds as f64 * 1000.0));
    if date.get_time().is_finite() {
        date.to_iso_string()
            .as_string()
            .unwrap_or_else(|| "Not available".into())
    } else {
        "Not available".into()
    }
}
