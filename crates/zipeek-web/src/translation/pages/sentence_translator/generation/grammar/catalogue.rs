use super::card::GrammarCard;
use super::state::*;
use crate::courses::*;
use crate::practice::GrammarSelection;
use std::rc::Rc;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::input::SearchField;
use zipeek_ui::layout::GridStyle;
use zipeek_ui::typography::Typography;

const PAGE_SIZE: usize = 12;

#[derive(Properties, PartialEq)]
pub struct GrammarCatalogueProps {
    pub selected: GrammarSelection,
    pub busy: bool,
    pub on_select: Callback<u32>,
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
            return html! {
                <div
                    role="alert"
                    class="flex items-center gap-2"
                >
                    <span class="flex-1 text-sm">
                        {error}
                    </span>
                    <Button
                        on_click={onclick}
                        label="Retry grammar catalogue"
                        title="Retry grammar catalogue"
                    >
                        <Icon
                            data={IconData::LUCIDE_REFRESH_CW}
                            width="18px"
                        />
                    </Button>
                </div>
            };
        }
        None => {
            return html! {
                <span
                    role="status"
                    aria-label="Loading grammar patterns"
                >
                    <Icon
                        data={IconData::LUCIDE_REFRESH_CW}
                        width="18px"
                        class="animate-spin motion-reduce:animate-none"
                    />
                </span>
            };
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
        <section
            class="space-y-2"
            aria-label="Grammar selection"
        >
            if !props.selected.all() {
                <div
                    class="flex max-h-24 flex-wrap gap-1 overflow-y-auto"
                    aria-label="Selected patterns"
                >
                    {for entries.iter().filter(|entry| props.selected.contains(entry.id)).map(|entry| {
                        let id = entry.id;
                        let onclick = on_select.reform(move |_: MouseEvent| id);
                        html! { <Button disabled={props.busy} on_click={onclick} label={format!("Remove {}", entry.label)} title={entry.label.clone()} class="inline-flex items-center gap-1 rounded-md bg-accent-soft px-2 py-1 text-xs focus-visible:outline-accent" data={DataAttributes::default().with("data-grammar-selected-id", id.to_string())}>
                            <Icon
                                data={grammar_function_icon(entry.icon_key.as_deref())}
                                width="15px"
                            />
                            {entry.short_label.as_deref().unwrap_or(&entry.label)}<Icon data={IconData::LUCIDE_X} width="14px" />
                        </Button> }
                    })}
                </div>
            }
            <div class="flex items-center gap-2">
                <div class="flex min-w-0 flex-1 items-center gap-2 rounded-lg border border-line bg-raised px-3 focus-within:border-accent">
                    <Icon
                        data={IconData::LUCIDE_BOOK_OPEN}
                        width="17px"
                    />
                    <SearchField
                        id="sentence-grammar"
                        maxlength="128"
                        label="Search grammar patterns"
                        placeholder="Search grammar patterns"
                        value={state.query.clone()}
                        on_input={oninput}
                        disabled={props.busy}
                        class="min-h-10 min-w-0 flex-1 bg-transparent text-sm"
                    />
                </div>
                <Button
                    on_click={toggle_filter}
                    pressed={state.selected_only.to_string()}
                    label="Show selected patterns only"
                    title="Show selected patterns only"
                    class={classes!("rounded-md", "border", "border-line", "p-2", state.selected_only.then_some("bg-accent-soft"))}
                >
                    <Icon
                        data={IconData::LUCIDE_CHECK}
                        width="18px"
                    />
                </Button>
                <Button
                    on_click={clear}
                    disabled={props.busy || props.selected.all()}
                    label="Use all patterns"
                    title="Use all patterns"
                    class="rounded-md border border-line p-2 disabled:opacity-40"
                    data={DataAttributes::default().with("data-transformation-pattern-all", "")}
                >
                    <Icon
                        data={IconData::LUCIDE_X}
                        width="18px"
                    />
                </Button>
            </div>
            <div
                data-sentence-grammar-results=""
                class="max-h-[min(28rem,48dvh)] overflow-y-auto p-1"
            >
                if total == 0 { <p class="p-3 text-sm text-muted">{"No matching patterns"}</p> }
                <div class={GridStyle::Catalogue.class()}>
                    {for matches.into_iter().skip(page * PAGE_SIZE).take(PAGE_SIZE).map(|entry| html! {
                        <GrammarCard
                            key={entry.id.to_string()}
                            entry={entry.clone()}
                            selected={props.selected.contains(entry.id)}
                            busy={props.busy}
                            on_select={on_select.clone()}
                        />
                    })}
                </div>
            </div>
            <div class="flex items-center justify-between border-t border-line pt-2">
                <Button
                    on_click={previous}
                    disabled={page == 0}
                    label="Previous page"
                    title="Previous page"
                    class="rounded-md border border-line p-2 disabled:opacity-40"
                >
                    <Icon
                        data={IconData::LUCIDE_CHEVRON_LEFT}
                        width="16px"
                    />
                </Button>
                <span class={Typography::Caption.class()}>
                    {if total == 0 { "0".to_owned() } else { format!("{}–{} / {}", page * PAGE_SIZE + 1, ((page + 1) * PAGE_SIZE).min(total), total) }}
                </span>
                <Button
                    on_click={next}
                    disabled={(page + 1) * PAGE_SIZE >= total}
                    label="Next page"
                    title="Next page"
                    class="rounded-md border border-line p-2 disabled:opacity-40"
                >
                    <Icon
                        data={IconData::LUCIDE_CHEVRON_RIGHT}
                        width="16px"
                    />
                </Button>
            </div>
        </section>
    }
}
