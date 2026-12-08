use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::platform::browser::use_browser_navigator;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub code: &'static str,
    pub details: String,
}

#[function_component(TechnicalDetails)]
pub fn technical_details(props: &Props) -> Html {
    let navigator = use_browser_navigator();
    let result = use_state_eq(|| None::<String>);
    let copy = {
        let result = result.clone();
        let details = format!("{}\n{}", props.code, props.details);
        Callback::from(move |_: MouseEvent| {
            let clipboard = navigator.clipboard();
            let details = details.clone();
            let result = result.clone();
            spawn_local(async move {
                let message =
                    match zipeek_browser::clipboard::copy_hanzi(&clipboard, &details).await {
                        Ok(_) => "Diagnostics copied",
                        Err(_) => "Could not copy diagnostics",
                    };
                result.set(Some(message.into()));
            });
        })
    };

    html! {
        <details data-component="technical-details" class="text-sm">
            <summary>{props.code}</summary>
            <button
                type="button"
                onclick={copy}
                class="mt-2 rounded-lg border border-white/40 px-4 py-2"
            >
                {"Copy details"}
            </button>
            if let Some(message) = &*result {
                <p role="status">{message}</p>
            }
            <pre class="mt-2 max-h-40 overflow-auto whitespace-pre-wrap break-words">
                {&props.details}
            </pre>
        </details>
    }
}
