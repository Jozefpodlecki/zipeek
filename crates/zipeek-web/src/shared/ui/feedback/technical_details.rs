use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_ui::feedback::TechnicalDetailsView;
use zipeek_browser::clipboard::copy_hanzi;

use crate::platform::browser::use_browser_navigator;
use crate::shared::notifications::use_notification_service;

#[derive(Properties, PartialEq)]
pub struct TechnicalDetailsProps {
    pub code: &'static str,
    pub details: String,
}

#[function_component(TechnicalDetails)]
pub fn technical_details(props: &TechnicalDetailsProps) -> Html {
    let clipboard = use_browser_navigator().clipboard();
    let notifications = use_notification_service();
    let on_copy = {
        let text = format!("{}\n{}", props.code, props.details);
        Callback::from(move |_: MouseEvent| {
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
    };
    html! { <TechnicalDetailsView code={props.code} details={props.details.clone()} {on_copy} /> }
}
