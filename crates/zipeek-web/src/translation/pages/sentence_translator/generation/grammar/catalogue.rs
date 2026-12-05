use super::card::GrammarCard;
use super::state::{CatalogueAction, CatalogueState};
use crate::courses::{GrammarPatternRow, grammar_function_icon};
use crate::practice::GrammarSelection;
use std::rc::Rc;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

const PAGE_SIZE: usize = 12;

#[derive(Properties, PartialEq)]
pub struct GrammarCatalogueProps {
    pub selected: GrammarSelection,
    pub busy: bool,
    pub on_select: Callback<u16>,
    pub on_clear: Callback<MouseEvent>,
    pub catalogue: Rc<Option<Result<Vec<GrammarPatternRow>, String>>>,
    pub on_retry: Callback<MouseEvent>,
}

#[function_component(GrammarCatalogue)]
pub fn grammar_catalogue(props: &GrammarCatalogueProps) -> Html {
    let state = use_reducer_eq(CatalogueState::default);
    let oninput = {
        let dispatch = state.dispatcher();
        Callback::from(move |event: InputEvent| {
            dispatch.dispatch(CatalogueAction::Search(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ))
        })
    };
    let toggle_filter = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatch.dispatch(CatalogueAction::ToggleSelected))
    };
    let clear = props.on_clear.clone();
    let on_select = props.on_select.clone();
    let entries = match &*props.catalogue {
        Some(Ok(entries)) => entries,
        Some(Err(error)) => {
            let onclick = props.on_retry.clone();
            return html! { <div role="alert" class="flex items-center gap-2"><span class="flex-1 text-sm">{error}</span><button type="button" {onclick} aria-label="Retry grammar catalogue" title="Retry grammar catalogue"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" /></button></div> };
        }
        None => {
            return html! { <span role="status" aria-label="Loading grammar patterns"><Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" class="animate-spin motion-reduce:animate-none" /></span> };
        }
    };
    let needle = state.query.trim().to_lowercase();
    let matches = entries
        .iter()
        .filter(|entry| {
            (!state.selected_only || props.selected.contains(entry.id))
                && entry.matches_query(&needle)
        })
        .collect::<Vec<_>>();
    let total = matches.len();
    let page = state.page.min(total.saturating_sub(1) / PAGE_SIZE);
    let previous = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: MouseEvent| {
            dispatch.dispatch(CatalogueAction::Page(page.saturating_sub(1)))
        })
    };
    let next = {
        let dispatch = state.dispatcher();
        Callback::from(move |_: MouseEvent| dispatch.dispatch(CatalogueAction::Page(page + 1)))
    };
    html! {
        <section class="space-y-2" aria-label="Grammar selection">
            if !props.selected.all() {
                <div class="flex max-h-24 flex-wrap gap-1 overflow-y-auto" aria-label="Selected patterns">
                    {for entries.iter().filter(|entry| props.selected.contains(entry.id)).map(|entry| {
                        let id = entry.id;
                        let onclick = on_select.reform(move |_: MouseEvent| id);
                        html! { <button type="button" data-grammar-selected-id={id.to_string()} disabled={props.busy} {onclick}
                            aria-label={format!("Remove {}", entry.label)} title={entry.label.clone()}
                            class="inline-flex items-center gap-1 rounded-md bg-accent-soft px-2 py-1 text-xs focus-visible:outline-accent">
                            <Icon data={grammar_function_icon(entry.function)} width="15px" />
                            {entry.short_label.as_deref().unwrap_or(&entry.label)}<Icon data={IconData::LUCIDE_X} width="14px" />
                        </button> }
                    })}
                </div>
            }
            <div class="flex items-center gap-2">
                <div class="flex min-w-0 flex-1 items-center gap-2 rounded-lg border border-line bg-raised px-3 focus-within:border-accent">
                    <Icon data={IconData::LUCIDE_BOOK_OPEN} width="17px" />
                    <input id="sentence-grammar" type="search" maxlength="128" aria-label="Search grammar patterns" placeholder="Search grammar patterns"
                        value={state.query.clone()} {oninput} disabled={props.busy} class="min-h-10 min-w-0 flex-1 bg-transparent text-sm" />
                </div>
                <button type="button" onclick={toggle_filter} aria-pressed={state.selected_only.to_string()} aria-label="Show selected patterns only" title="Show selected patterns only" class={classes!("rounded-md", "border", "border-line", "p-2", state.selected_only.then_some("bg-accent-soft"))}><Icon data={IconData::LUCIDE_CHECK} width="18px" /></button>
                <button type="button" data-transformation-pattern-all="" onclick={clear} disabled={props.busy || props.selected.all()} aria-label="Use all patterns" title="Use all patterns" class="rounded-md border border-line p-2 disabled:opacity-40"><Icon data={IconData::LUCIDE_X} width="18px" /></button>
            </div>
            <div data-sentence-grammar-results="" class="max-h-[min(28rem,48dvh)] overflow-y-auto p-1">
                if total == 0 { <p class="p-3 text-sm text-muted">{"No matching patterns"}</p> }
                <div class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                    {for matches.into_iter().skip(page * PAGE_SIZE).take(PAGE_SIZE).map(|entry| html! {
                        <GrammarCard key={entry.id.to_string()} entry={entry.clone()} selected={props.selected.contains(entry.id)} busy={props.busy} on_select={on_select.clone()} />
                    })}
                </div>
            </div>
            <div class="flex items-center justify-between border-t border-line pt-2">
                <button type="button" onclick={previous} disabled={page == 0} aria-label="Previous page" title="Previous page" class="rounded-md border border-line p-2 disabled:opacity-40"><Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="16px" /></button>
                <span class="text-xs text-muted">{if total == 0 { "0".to_owned() } else { format!("{}–{} / {}", page * PAGE_SIZE + 1, ((page + 1) * PAGE_SIZE).min(total), total) }}</span>
                <button type="button" onclick={next} disabled={(page + 1) * PAGE_SIZE >= total} aria-label="Next page" title="Next page" class="rounded-md border border-line p-2 disabled:opacity-40"><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="16px" /></button>
            </div>
        </section>
    }
}
