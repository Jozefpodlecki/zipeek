use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::clipboard::copy_hanzi;
use zipeek_ui::feedback::TechnicalDetailsView;

use crate::contexts::browser::use_browser_navigator;
use crate::contexts::notifications::use_notification_service;

#[hook]
pub fn use_copy_diagnostics(text: String) -> Callback<()> {
    let clipboard = use_browser_navigator().clipboard();
    let notifications = use_notification_service();
    Callback::from(move |()| {
        let clipboard = clipboard.clone();
        let notifications = notifications.clone();
        let text = text.clone();
        spawn_local(async move {
            match copy_hanzi(&clipboard, &text).await {
                Ok(()) => notifications.success("Diagnostics copied"),
                Err(_) => notifications.error("Could not copy diagnostics"),
            }
        });
    })
}

#[derive(Properties, PartialEq)]
pub struct TechnicalDetailsProps {
    pub code: &'static str,
    pub details: String,
}

#[function_component(TechnicalDetails)]
pub fn technical_details(props: &TechnicalDetailsProps) -> Html {
    let on_copy = use_copy_diagnostics(format!("{}\n{}", props.code, props.details))
        .reform(|_: MouseEvent| ());
    html! {
        <TechnicalDetailsView
            code={props.code}
            details={props.details.clone()}
            {on_copy}
        />
    }
}
