use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_ui::button::Button;

use crate::platform::browser::use_clipboard;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub code: &'static str,
    pub details: String,
}

#[function_component(TechnicalDetails)]
pub fn technical_details(props: &Props) -> Html {
    let clipboard_handle = use_clipboard();
    let result = use_state_eq(|| None::<String>);
    let copy = {
        let result = result.clone();
        let details = format!("{}\n{}", props.code, props.details);
        Callback::from(move |_: MouseEvent| {
            let clipboard = clipboard_handle.clone();
            let details = details.clone();
            let result = result.clone();
            spawn_local(async move {
                let message = match clipboard.write_nonempty_text(&details).await {
                    Ok(_) => "Diagnostics copied",
                    Err(_) => "Could not copy diagnostics",
                };
                result.set(Some(message.into()));
            });
        })
    };

    html! {
        <details
            data-component="technical-details"
            class="text-sm"
        >
            <summary>{props.code}</summary>
            <Button
                on_click={copy}
                class="mt-2 rounded-lg border border-white/40 px-4 py-2"
            >
                {"Copy details"}
            </Button>
            if let Some(message) = &*result {
                <p role="status">{message}</p>
            }
            <pre class="mt-2 max-h-40 overflow-auto whitespace-pre-wrap break-words">
                {&props.details}
            </pre>
        </details>
    }
}
