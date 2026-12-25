use super::badge::GrammarBadge;
use super::interaction::*;
use super::pagination::GrammarPagination;
use super::state::*;
use super::suggestion::GrammarSuggestion;
use crate::courses::use_grammar_catalogue;
use crate::practice::components::setup::exercise_settings::widgets::ConfigAutocomplete;
use std::rc::Rc;
use yew::{
    AttrValue, Callback, Html, MouseEvent, Properties, classes, function_component, html,
    use_node_ref, use_reducer_eq,
};
use yew_icons::{Icon, IconData};
use zipeek_application::practice::GrammarSelection;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::config::CONFIG_CHOICE_CLASS;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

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
    let state = use_reducer_eq(PickerState::default);
    let root = use_node_ref();
    let search_trigger = use_node_ref();
    use_picker_interaction(root.clone(), state.clone(), props.compact);
    let page_size = if props.compact { 5 } else { 10 };
    let on_input = {
        let state = state.clone();
        Callback::from(move |value: String| state.dispatch(PickerAction::Search(value)))
    };
    let on_toggle = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(PickerAction::Toggle))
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
            return html! {
                <div
                    role="alert"
                    class="space-y-2"
                >
                    <p>{"Grammar catalogue unavailable. Rebuild the dictionary if required."}</p>
                    <p class={Typography::Caption.class()}>{error}</p>
                    <Button
                        class={CONFIG_CHOICE_CLASS}
                        on_click={onclick}
                        label="Retry"
                        title="Retry"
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
                    class="inline-flex text-muted"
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
    let effective = || {
        entries
            .iter()
            .filter(|entry| props.selected.all() || props.selected.contains(entry.id))
    };
    let needle = state.query.trim().to_lowercase();
    let mut matches = entries
        .iter()
        .filter(|entry| entry.matches_query(&needle))
        .collect::<Vec<_>>();
    matches.sort_by_key(|entry| {
        (
            !entry
                .short_label
                .as_deref()
                .unwrap_or(&entry.label)
                .to_lowercase()
                .starts_with(&needle)
                && !entry.label.to_lowercase().starts_with(&needle),
            !entry.label.to_lowercase().contains(&needle),
            entry.id,
        )
    });
    let ids = Rc::new(matches.iter().map(|entry| entry.id).collect::<Vec<_>>());
    let total = ids.len();
    let position = state.position(&ids);
    let page = position / page_size;
    let highlighted = ids.get(position).copied();
    let visible = matches.into_iter().skip(page * page_size).take(page_size);
    let active_id = highlighted.map(|id| format!("grammar-option-{id}"));
    let navigate = {
        let state = state.clone();
        let ids = ids.clone();
        Callback::from(move |navigation| {
            state.dispatch(PickerAction::Navigate {
                ids: ids.clone(),
                navigation,
                page_size,
            });
        })
    };
    let on_key = keyboard_handler(
        state.clone(),
        search_trigger.clone(),
        props.on_change.clone(),
        props.selected.clone(),
        navigate.clone(),
        highlighted,
    );
    let previous = navigate.reform(|_: MouseEvent| Navigation::PreviousPage);
    let next = navigate.reform(|_: MouseEvent| Navigation::NextPage);
    let on_highlight = {
        let state = state.clone();
        Callback::from(move |id| state.dispatch(PickerAction::Highlight(id)))
    };
    let on_select = {
        let change = props.on_change.clone();
        let selected = props.selected.clone();
        Callback::from(move |id| change.emit(selected.toggle(id)))
    };
    let on_suggestion_select = {
        let select = on_select.clone();
        let root = root.clone();
        Callback::from(move |id| {
            select.emit(id);
            focus_search(&root);
        })
    };
    let count = effective().count();
    let count_description = if props.selected.all() {
        format!("All {count} patterns")
    } else {
        format!("{count} selected patterns")
    };
    let content = html! {
            <div
                ref={root}
                class="relative space-y-2"
            >
            <div class="flex flex-wrap items-center justify-between gap-2">
                <span
                    class="flex flex-1 items-center gap-2 text-sm text-muted"
                    data-grammar-effective-count=""
                    role="status"
                    aria-label={count_description.clone()}
                    title={count_description}
                >
                    <Icon
                        data={IconData::LUCIDE_BOOK_OPEN}
                        width="17px"
                    />
                    {count}
                </span>
                <Button
                    label="Use all patterns"
                    title="Use all patterns"
                    pressed={props.selected.all().to_string()}
                    on_click={all}
                    class={classes!(CONFIG_CHOICE_CLASS, "inline-flex", "items-center", "gap-1")}
                    data={DataAttributes::default().with("data-transformation-pattern-all", "")}
                >
                    <Icon
                        data={IconData::LUCIDE_CHECK}
                        width="17px"
                    />
                </Button>
                if props.compact {
                    <Button
                        node_ref={search_trigger}
                        label="Search grammar patterns"
                        title="Search grammar patterns"
                        expanded={state.open.to_string()}
                        controls="grammar-pattern-results"
                        on_click={on_toggle.clone()}
                        class={CONFIG_CHOICE_CLASS}
                        data={DataAttributes::default().with("data-grammar-search-toggle", "")}
                    >
                        <Icon
                            data={IconData::LUCIDE_SEARCH}
                            width="17px"
                        />
                    </Button>
                }
            </div>
            if !props.selected.all() {
                <div
                    class="flex flex-wrap gap-1"
                    aria-label="Selected patterns"
                >
                    {for effective().map(|entry| html! {
                        <GrammarBadge
                            key={entry.id.to_string()}
                            entry={entry.clone()}
                            on_remove={on_select.clone()}
                        />
                    })}
                </div>
            }
            <div class={if props.compact { "" } else { "relative" }}>
            if !props.compact {
            <ConfigAutocomplete
                id="transformation-pattern"
                label="Search grammar patterns"
                placeholder="Search grammar patterns"
                controls="grammar-pattern-options"
                value={state.query.clone()}
                open={state.open}
                active_id={active_id.clone().map(AttrValue::from)}
                on_input={on_input.clone()}
                on_key={on_key.clone()}
                on_toggle={on_toggle.clone()}
                grammar_search={true}
            />
            }
                <div
                    id="grammar-pattern-results"
                    data-open={state.open.to_string()}
                    aria-hidden={(!state.open).to_string()}
                    class="suggestion-popup absolute z-30 top-full mt-1 w-full rounded-lg border border-line bg-canvas p-1 shadow-lg"
                    aria-label="Grammar search results"
                >
                    if props.compact && state.open {
                        <ConfigAutocomplete
                            id="transformation-pattern"
                            label="Search grammar patterns"
                            placeholder="Search grammar patterns"
                            controls="grammar-pattern-options"
                            value={state.query.clone()}
                            open={state.open}
                            active_id={active_id.clone().map(AttrValue::from)}
                            on_input={on_input}
                            on_key={on_key}
                            on_toggle={on_toggle}
                            grammar_search={true}
                        />
                    }
                    if total == 0 { <p class="p-3 text-sm text-muted">{"No matching patterns"}</p> }
                    <OptionList id="grammar-pattern-options" class="space-y-1 max-h-[min(28rem,55dvh)] overflow-y-auto p-1" kind={OptionListKind::Block} multiple=true label="Matching grammar patterns">
                    {for visible.map(|entry| html! {
                        <GrammarSuggestion
                            key={entry.id.to_string()}
                            entry={entry.clone()}
                            selected={props.selected.contains(entry.id)}
                            active={highlighted == Some(entry.id)}
                            disabled={!state.open}
                            on_highlight={on_highlight.clone()}
                            on_select={on_suggestion_select.clone()}
                        />
                    })}
                    </OptionList>
                    <GrammarPagination
                        {page}
                        {page_size}
                        {total}
                        open={state.open}
                        on_previous={previous}
                        on_next={next}
                    />
                </div>
            </div>
            </div>
    };
    content
}
