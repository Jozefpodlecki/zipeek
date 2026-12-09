use crate::platform::browser::use_browser_navigator;
use crate::shared::notifications::use_notification_service;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::clipboard::read_text;

#[derive(Properties, PartialEq)]
pub struct SearchActionsProps {
    pub value: String,
    pub input: NodeRef,
    pub on_change: Callback<String>,
    #[prop_or(128)]
    pub max_length: usize,
}

#[function_component(SearchActions)]
pub fn search_actions(props: &SearchActionsProps) -> Html {
    let clipboard = use_browser_navigator().clipboard();
    let notifications = use_notification_service();
    let generation = use_mut_ref(|| Rc::new(Cell::new(0_u64))).borrow().clone();
    {
        let generation = generation.clone();
        use_effect_with(props.value.clone(), move |_| move || generation.set(generation.get().wrapping_add(1)));
    }
    let clear = {
        let change = props.on_change.clone();
        let input = props.input.clone();
        let generation = generation.clone();
        Callback::from(move |_| {
            generation.set(generation.get().wrapping_add(1));
            change.emit(String::new());
            if let Some(input) = input.cast::<HtmlInputElement>() { let _ = input.focus(); }
        })
    };
    let paste = {
        let change = props.on_change.clone();
        let input = props.input.clone();
        let max_length = props.max_length;
        Callback::from(move |_| {
            let request = generation.get().wrapping_add(1);
            generation.set(request);
            let generation = generation.clone();
            let clipboard = clipboard.clone();
            let change = change.clone();
            let input = input.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                let result = read_text(&clipboard).await;
                if generation.get() != request { return; }
                match result {
                    Ok(text) if !text.trim().is_empty() => {
                        change.emit(text.trim().chars().take(max_length).collect());
                        if let Some(input) = input.cast::<HtmlInputElement>() { let _ = input.focus(); }
                    }
                    Ok(_) => notifications.error("Clipboard contains no text"),
                    Err(_) => notifications.error("Could not read clipboard"),
                }
            });
        })
    };
    let style = "grid size-8 shrink-0 place-items-center rounded-md text-muted hover:bg-surface hover:text-ink focus-visible:outline-2 focus-visible:outline-accent";
    html! {
        <>
            <button type="button" title="Paste from clipboard" aria-label="Paste from clipboard" class={style} onclick={paste}><Icon data={IconData::LUCIDE_CLIPBOARD_PASTE} width="16px" height="16px" /></button>
            if !props.value.is_empty() {
                <button type="button" title="Clear search" aria-label="Clear search" class={style} onclick={clear}><Icon data={IconData::LUCIDE_X} width="16px" height="16px" /></button>
            }
        </>
    }
}
