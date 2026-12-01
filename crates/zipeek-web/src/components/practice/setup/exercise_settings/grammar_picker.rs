use super::widgets::{ConfigAutocomplete, ConfigSelect, SelectOption, ConfigSection};
use crate::{models::grammar_selection::GrammarSelection, hooks::use_grammar_catalogue};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub(super) struct GrammarPatternPickerProps {
    pub selected: GrammarSelection,
    pub on_change: Callback<GrammarSelection>,
}

#[function_component(GrammarPatternPicker)]
pub(super) fn grammar_pattern_picker(props: &GrammarPatternPickerProps) -> Html {
    let (catalogue, retry) = use_grammar_catalogue();
    let query = use_state(String::new);
    let open = use_state(|| false);
    let page = use_state(|| 0_usize);
    let region = use_state(|| 0_usize);
    let active = use_state(|| 0_usize);
    let on_region = {
        let region = region.clone(); let page = page.clone(); let open = open.clone(); let active = active.clone();
        Callback::from(move |value: AttrValue| {
            if let Ok(value) = value.parse::<usize>() {
                region.set(value); page.set(0); active.set(0); open.set(true);
            }
        })
    };
    let on_input = {
        let query = query.clone(); let open = open.clone(); let page = page.clone(); let active = active.clone();
        Callback::from(move |value: String| {
            query.set(value);
            open.set(true); page.set(0); active.set(0);
        })
    };
    let on_toggle = { let open = open.clone(); Callback::from(move |_: MouseEvent| open.set(!*open)) };
    let all = { let change = props.on_change.clone(); Callback::from(move |_: MouseEvent| change.emit(GrammarSelection::default())) };
    let entries = match &*catalogue {
        Some(Ok(entries)) => entries,
        Some(Err(error)) => {
            let onclick = { let retry = retry.clone(); Callback::from(move |_: MouseEvent| retry.set(retry.wrapping_add(1))) };
            return html! { <div role="alert" class="space-y-2"><p>{"Grammar catalogue unavailable. Rebuild the dictionary if required."}</p><p class="text-xs text-muted">{error}</p><button type="button" class="config-choice" {onclick}>{"Retry"}</button></div> };
        }
        None => return html! { <p role="status" class="text-sm text-muted">{"Loading grammar patterns…"}</p> },
    };
    let effective = || entries.iter().filter(|entry| props.selected.all() || props.selected.contains(entry.id));
    let needle = query.trim().to_lowercase();
    let mut matches = entries.iter().filter(|entry| {
        (*region == 0 || entry.region == *region) && entry.matches_query(&needle)
    }).collect::<Vec<_>>();
    matches.sort_by_key(|entry| (!entry.label.to_lowercase().starts_with(&needle), !entry.label.to_lowercase().contains(&needle), entry.id));
    let total = matches.len();
    let visible = matches.into_iter().skip(*page * 20).take(20).collect::<Vec<_>>();
    let active_id = visible.get((*active).min(visible.len().saturating_sub(1))).map(|entry| format!("grammar-option-{}", entry.id));
    let on_key = {
        let open = open.clone(); let active = active.clone();
        let page = page.clone(); let change = props.on_change.clone(); let selected = props.selected;
        let ids = visible.iter().map(|entry| entry.id).collect::<Vec<_>>();
        Callback::from(move |event: KeyboardEvent| {
            let last = ids.len().saturating_sub(1);
            match event.key().as_str() {
                "Escape" => { event.prevent_default(); open.set(false); }
                "ArrowDown" => { event.prevent_default(); if !*open { open.set(true); active.set(0); } else if *active < last { active.set(*active + 1); } else if (*page + 1) * 20 < total { page.set(*page + 1); active.set(0); } }
                "ArrowUp" => { event.prevent_default(); if *active > 0 { active.set(*active - 1); } else if *page > 0 { page.set(*page - 1); active.set(19); } }
                "Enter" if *open => { event.prevent_default(); if let Some(id) = ids.get((*active).min(last)) { change.emit(selected.toggle(*id)); } }
                _ => {}
            }
        })
    };
    let previous = { let page = page.clone(); let active = active.clone(); Callback::from(move |_: MouseEvent| { page.set(page.saturating_sub(1)); active.set(0); }) };
    let next = { let page = page.clone(); let active = active.clone(); Callback::from(move |_: MouseEvent| { page.set(*page + 1); active.set(0); }) };
    html! {
        <ConfigSection label="Grammar patterns">
            <div class="flex flex-wrap items-center gap-2">
                <span class="text-sm text-muted" data-grammar-effective-count="">{format!("{} patterns selected", effective().count())}</span>
                <button type="button" data-transformation-pattern-all="" aria-pressed={props.selected.all().to_string()} onclick={all} class="config-choice" >{"Use all patterns"}</button>
            </div>
            if !props.selected.all() {
                <div class="flex flex-wrap gap-2 max-h-32 overflow-y-auto" aria-label="Selected patterns">
                    {for effective().map(|entry| {
                        let on_change = props.on_change.clone(); let selected = props.selected; let id = entry.id;
                        let onclick = Callback::from(move |_: MouseEvent| on_change.emit(selected.toggle(id)));
                        html! { <button type="button" key={entry.id.to_string()} {onclick} class="config-choice config-selected flex items-center gap-2" aria-label={format!("Remove {}",entry.label)}>{&entry.label}<Icon data={IconData::LUCIDE_X} width="14px" height="14px" /></button> }
                    })}
                </div>
            }
            <ConfigAutocomplete id="transformation-pattern" label="Search grammar patterns" placeholder="Search Hanzi, pinyin or English"
                controls="grammar-pattern-options" value={(*query).clone()} open={*open} active_id={active_id.map(AttrValue::from)}
                on_input={on_input} on_key={on_key} on_toggle={on_toggle} grammar_search={true} />
            if *open {
                <ConfigSelect label="Curriculum topic" selected={(*region).to_string()} on_change={on_region}
                    options={std::iter::once(SelectOption { value: "0".into(), label: "All topics".into() })
                        .chain(entries.iter().map(|entry| (entry.region, entry.topic.as_str())).collect::<std::collections::BTreeMap<_,_>>().into_iter()
                        .map(|(id, topic)| SelectOption { value: id.to_string().into(), label: AttrValue::from(topic.to_owned()) })).collect::<Vec<_>>()} />
                <div id="grammar-pattern-results" class="rounded-xl border border-line bg-raised p-2 space-y-1" aria-label="Grammar search results">
                    if total == 0 { <p class="p-3 text-sm text-muted">{"No matching patterns"}</p> }
                    <div id="grammar-pattern-options" role="listbox" aria-multiselectable="true" aria-label="Matching grammar patterns">
                    {for visible.into_iter().enumerate().map(|(index, entry)| {
                        let selected = props.selected; let on_change = props.on_change.clone(); let id = entry.id;
                        let onclick = Callback::from(move |_: MouseEvent| on_change.emit(selected.toggle(id)));
                        html! { <button type="button" key={entry.id.to_string()} id={format!("grammar-option-{}", entry.id)} role="option" data-grammar-pattern-id={entry.id.to_string()} aria-selected={selected.contains(entry.id).to_string()} aria-pressed={selected.contains(entry.id).to_string()} {onclick} class={classes!("config-choice flex w-full items-center gap-3 text-left", (index == *active).then_some("ring-1 ring-accent"))}>
                            <span class="min-w-0 flex-1"><span class="block font-semibold">{&entry.label}</span> if !entry.pinyin.is_empty() { <span class="block text-sm text-muted">{&entry.pinyin}</span> } <span class="block text-xs text-muted">{format!("{} · Region {}",entry.topic,entry.region)}</span><span class="block text-sm">{&entry.explanation}</span></span>
                            if selected.contains(entry.id) { <Icon data={IconData::LUCIDE_CHECK} width="18px" height="18px" /> }
                        </button> }
                    })}
                    </div>
                    <div class="flex items-center justify-between gap-2 p-2 text-xs text-muted">
                        <button type="button" class="config-choice" onclick={previous} disabled={*page==0}>{"Previous"}</button>
                        <span>{format!("{} results", total)}</span>
                        <button type="button" class="config-choice" onclick={next} disabled={(*page+1)*20>=total}>{"Next"}</button>
                    </div>
                </div>
            }
            <p class="text-xs text-muted">{"Select one or more patterns, or use the entire catalogue. AI receives one seeded pattern per question."}</p>
        </ConfigSection>
    }
}
