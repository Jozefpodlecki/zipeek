use super::widgets::{ConfigAutocomplete, ConfigSection};
use crate::courses::use_grammar_catalogue;
use crate::platform::browser::use_browser_document;
use crate::practice::grammar_selection::GrammarSelection;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement, Node};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::config::CONFIG_CHOICE_CLASS;

#[derive(Properties, PartialEq)]
pub struct GrammarPatternPickerProps {
    #[prop_or_default]
    pub compact: bool,
    pub selected: GrammarSelection,
    pub on_change: Callback<GrammarSelection>,
}

#[function_component(GrammarPatternPicker)]
pub fn grammar_pattern_picker(props: &GrammarPatternPickerProps) -> Html {
    let (catalogue, retry) = use_grammar_catalogue();
    let query = use_state(String::new);
    let open = use_state(|| false);
    let root = use_node_ref();
    let search_trigger = use_node_ref();
    let cap_document = use_browser_document();
    {
        let document = cap_document.clone();
        let root = root.clone();
        let open = open.clone();
        use_effect_with(*open, move |visible| {
            let listener = if *visible {
                Some(EventListener::new(&document, "pointerdown", move |event| {
                    let inside = root
                        .cast::<Element>()
                        .zip(
                            event
                                .target()
                                .and_then(|target| target.dyn_into::<Node>().ok()),
                        )
                        .is_some_and(|(element, target)| element.contains(Some(&target)));
                    if !inside {
                        open.set(false);
                    }
                }))
            } else {
                None
            };
            move || drop(listener)
        });
    }
    {
        let document = cap_document.clone();
        use_effect_with((props.compact, *open), move |(compact, visible)| {
            if *compact && *visible {
                if let Some(input) = document.get_element_by_id("transformation-pattern")
                    .and_then(|element| element.dyn_into::<HtmlInputElement>().ok())
                {
                    if let Err(error) = input.focus() {
                        log::warn!("Cannot focus grammar search: {error:?}");
                    }
                }
            }
        });
    }
    let page_size = if props.compact { 5 } else { 10 };
    let page = use_state(|| 0_usize);
    let active = use_state(|| 0_usize);
    let on_input = {
        let query = query.clone();
        let open = open.clone();
        let page = page.clone();
        let active = active.clone();
        Callback::from(move |value: String| {
            query.set(value);
            open.set(true);
            page.set(0);
            active.set(0);
        })
    };
    let on_toggle = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(!*open))
    };
    let all = {
        let change = props.on_change.clone();
        Callback::from(move |_: MouseEvent| change.emit(GrammarSelection::default()))
    };
    let entries = match &*catalogue {
        Some(Ok(entries)) => entries,
        Some(Err(error)) => {
            let onclick = {
                let retry = retry.clone();
                Callback::from(move |_: MouseEvent| retry.set(retry.wrapping_add(1)))
            };
            return html! { <div role="alert" class="space-y-2"><p>{"Grammar catalogue unavailable. Rebuild the dictionary if required."}</p><p class="text-xs text-muted">{error}</p><button type="button" class={CONFIG_CHOICE_CLASS} {onclick}>{"Retry"}</button></div> };
        }
        None => {
            return html! { <span role="status" aria-label="Loading grammar patterns" class="inline-flex text-muted"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" class="animate-spin motion-reduce:animate-none" /></span> };
        }
    };
    let effective = || {
        entries
            .iter()
            .filter(|entry| props.selected.all() || props.selected.contains(entry.id))
    };
    let needle = query.trim().to_lowercase();
    let mut matches = entries
        .iter()
        .filter(|entry| entry.matches_query(&needle))
        .collect::<Vec<_>>();
    matches.sort_by_key(|entry| {
        (
            !entry.label.to_lowercase().starts_with(&needle),
            !entry.label.to_lowercase().contains(&needle),
            entry.id,
        )
    });
    let total = matches.len();
    let visible = matches
        .into_iter()
        .skip(*page * page_size)
        .take(page_size)
        .collect::<Vec<_>>();
    let active_id = visible
        .get((*active).min(visible.len().saturating_sub(1)))
        .map(|entry| format!("grammar-option-{}", entry.id));
    let on_key = {
        let open = open.clone();
        let search_trigger = search_trigger.clone();
        let active = active.clone();
        let page = page.clone();
        let change = props.on_change.clone();
        let selected = props.selected;
        let ids = visible.iter().map(|entry| entry.id).collect::<Vec<_>>();
        Callback::from(move |event: KeyboardEvent| {
            let last = ids.len().saturating_sub(1);
            if event.is_composing() { return; }
            match event.key().as_str() {
                "Escape" => {
                    event.prevent_default();
                    open.set(false);
                    if let Some(trigger) = search_trigger.cast::<HtmlElement>() {
                        if let Err(error) = trigger.focus() {
                            log::warn!("Cannot restore grammar search focus: {error:?}");
                        }
                    }
                }
                "Tab" => open.set(false),
                "ArrowDown" => {
                    event.prevent_default();
                    if !*open {
                        open.set(true);
                        active.set(0);
                    } else if *active < last {
                        active.set(*active + 1);
                    } else if (*page + 1) * page_size < total {
                        page.set(*page + 1);
                        active.set(0);
                    }
                }
                "ArrowUp" => {
                    event.prevent_default();
                    if *active > 0 {
                        active.set(*active - 1);
                    } else if *page > 0 {
                        page.set(*page - 1);
                        active.set(page_size - 1);
                    }
                }
                "Enter" if *open => {
                    event.prevent_default();
                    if let Some(id) = ids.get((*active).min(last)) {
                        change.emit(selected.toggle(*id));
                    }
                }
                _ => {}
            }
        })
    };
    let previous = {
        let page = page.clone();
        let active = active.clone();
        Callback::from(move |_: MouseEvent| {
            page.set(page.saturating_sub(1));
            active.set(0);
        })
    };
    let next = {
        let page = page.clone();
        let active = active.clone();
        Callback::from(move |_: MouseEvent| {
            page.set(*page + 1);
            active.set(0);
        })
    };
    let content = html! {
            <div ref={root} class="relative space-y-2">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <span class="flex flex-1 items-center gap-2 text-sm text-muted" data-grammar-effective-count="" title={format!("{} patterns available", entries.len())}>
                    if props.compact { <Icon data={IconData::LUCIDE_BOOK_OPEN} width="17px" /> }
                    {if props.selected.all() { "All patterns".to_owned() } else { format!("{} selected", effective().count()) }}
                </span>
                <button type="button" data-transformation-pattern-all="" aria-label="Use all patterns" title="Use all patterns" aria-pressed={props.selected.all().to_string()} onclick={all} class={classes!(CONFIG_CHOICE_CLASS, "inline-flex", "items-center", "gap-1")}><Icon data={IconData::LUCIDE_CHECK} width="17px" /> if !props.compact { {"Use all patterns"} }</button>
                if props.compact {
                    <button ref={search_trigger} type="button" data-grammar-search-toggle="" aria-label="Search grammar patterns" title="Search grammar patterns" aria-expanded={(*open).to_string()} aria-controls="grammar-pattern-results" onclick={on_toggle.clone()} class={CONFIG_CHOICE_CLASS}>
                        <Icon data={IconData::LUCIDE_SEARCH} width="17px" />
                    </button>
                }
            </div>
            if !props.selected.all() {
                <div class="flex flex-wrap gap-1" aria-label="Selected patterns">
                    {for effective().map(|entry| {
                        let on_change = props.on_change.clone(); let selected = props.selected; let id = entry.id;
                        let onclick = Callback::from(move |_: MouseEvent| on_change.emit(selected.toggle(id)));
                        html! { <button type="button" key={entry.id.to_string()} {onclick} class={classes!("flex", "items-center", "gap-1", "rounded-md", "bg-accent-soft", "px-2", "py-1", "text-xs", "focus-visible:outline-accent")} aria-pressed="true" aria-label={format!("Remove {}",entry.label)}>{&entry.label}<Icon data={IconData::LUCIDE_X} width="14px" height="14px" /></button> }
                    })}
                </div>
            }
            <div class={if props.compact { "" } else { "relative" }}>
            if !props.compact {
            <ConfigAutocomplete id="transformation-pattern" label="Search grammar patterns" placeholder="Search Hanzi, pinyin or English"
                controls="grammar-pattern-options" value={(*query).clone()} open={*open} active_id={active_id.clone().map(AttrValue::from)}
                on_input={on_input.clone()} on_key={on_key.clone()} on_toggle={on_toggle.clone()} grammar_search={true} />
            }
                <div id="grammar-pattern-results" data-open={(*open).to_string()} aria-hidden={(!*open).to_string()} class="suggestion-popup absolute z-30 top-full mt-1 w-full rounded-lg border border-line bg-canvas p-1 shadow-lg" aria-label="Grammar search results">
                    if props.compact && *open {
                        <ConfigAutocomplete id="transformation-pattern" label="Search grammar patterns" placeholder="Search Hanzi, pinyin or English"
                            controls="grammar-pattern-options" value={(*query).clone()} open={*open} active_id={active_id.clone().map(AttrValue::from)}
                            on_input={on_input} on_key={on_key} on_toggle={on_toggle} grammar_search={true} />
                    }
                    if total == 0 { <p class="p-3 text-sm text-muted">{"No matching patterns"}</p> }
                    <div id="grammar-pattern-options" class="space-y-0.5 max-h-[min(22rem,50dvh)] overflow-y-auto" role="listbox" aria-multiselectable="true" aria-label="Matching grammar patterns">
                    {for visible.into_iter().enumerate().map(|(index, entry)| {
                        let selected = props.selected; let on_change = props.on_change.clone(); let id = entry.id;
                        let onclick = Callback::from(move |_: MouseEvent| on_change.emit(selected.toggle(id)));
                        html! { <button type="button" key={entry.id.to_string()} id={format!("grammar-option-{}", entry.id)} role="option" title={entry.explanation.clone()} data-grammar-pattern-id={entry.id.to_string()} aria-selected={selected.contains(entry.id).to_string()} aria-pressed={selected.contains(entry.id).to_string()} disabled={!*open} {onclick} class={classes!("flex", "w-full", "items-center", "gap-2", "text-left", "rounded-md", "px-2", "py-1.5", "hover:bg-raised", "aria-selected:bg-accent-soft", (index == *active).then_some("ring-1 ring-accent"))}>
                            <span class="min-w-0 flex-1"><span class="block font-semibold">{&entry.label}</span> if !entry.pinyin.is_empty() { <span class="block text-sm text-muted">{&entry.pinyin}</span> }</span>
                            if selected.contains(entry.id) { <Icon data={IconData::LUCIDE_CHECK} width="18px" height="18px" /> }
                        </button> }
                    })}
                    </div>
                    <div class="flex items-center justify-between gap-2 p-2 text-xs text-muted">
                        <button type="button" class={CONFIG_CHOICE_CLASS} onclick={previous} disabled={!*open || *page==0}>{"Previous"}</button>
                        <span>{format!("{} results", total)}</span>
                        <button type="button" class={CONFIG_CHOICE_CLASS} onclick={next} disabled={!*open || (*page+1)*page_size>=total}>{"Next"}</button>
                    </div>
                </div>
            </div>
            </div>
    };
    if props.compact {
        html! { <section aria-label="Grammar patterns" class="space-y-2">{content}</section> }
    } else {
        html! { <ConfigSection label="Grammar patterns">{content}</ConfigSection> }
    }
}
