use std::rc::Rc;
use web_sys::HtmlElement;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::input::SearchField;

use zipeek_plugin_web::presentation::InlineError;
use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, Node};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::hooks::use_filter_catalogue;
use crate::platform::browser::use_browser_document;
use zipeek_services::dictionary::*;

#[derive(Clone, Default, PartialEq, Eq)]
struct PickerState {
    open: bool,
    query: String,
    highlighted: usize,
}

enum PickerAction {
    Toggle,
    Close,
    Search(String),
    Move { forward: bool, count: usize },
    Selected,
}

impl Reducible for PickerState {
    type Action = PickerAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            PickerAction::Toggle => next.open = !next.open,
            PickerAction::Close => next.open = false,
            PickerAction::Search(query) => {
                next.query = query;
                next.highlighted = 0;
            }
            PickerAction::Move { forward, count } => {
                if count > 0 {
                    let index = next.highlighted.min(count - 1);
                    next.highlighted = if forward {
                        (index + 1) % count
                    } else {
                        (index + count - 1) % count
                    };
                }
            }
            PickerAction::Selected => {
                next.query.clear();
                next.highlighted = 0;
            }
        }
        Rc::new(next)
    }
}

#[derive(Properties, PartialEq)]
pub struct LexicalFilterPickerProps {
    pub criteria: LexicalCriteria,
    pub on_change: Callback<LexicalCriteria>,
    #[prop_or_default]
    pub children: Children,
    #[prop_or_default]
    pub disabled: bool,
}

#[function_component(LexicalFilterPicker)]
pub fn lexical_filter_picker(props: &LexicalFilterPickerProps) -> Html {
    let picker = use_reducer_eq(PickerState::default);
    let (metadata, retry) = use_filter_catalogue();
    let catalogue = metadata
        .as_ref()
        .and_then(|result| result.as_ref().ok())
        .cloned();
    let selected = props.criteria.selected();
    let selected_keys: Vec<_> = selected
        .iter()
        .cloned()
        .map(BrowseFilter::Lexical)
        .collect();
    let choices = use_memo(
        (catalogue.clone(), picker.query.clone(), selected_keys),
        |(catalogue, query, selected)| {
            catalogue
                .as_ref()
                .map_or_else(Default::default, |catalogue| {
                    catalogue.search_lexical(query, selected)
                })
        },
    );
    let highlight = picker.highlighted.min(choices.len().saturating_sub(1));
    let root = use_node_ref();
    let input = use_node_ref();
    let toggle_ref = use_node_ref();
    let document = use_browser_document();
    {
        let root = root.clone();
        let input = input.clone();
        let dispatch = picker.dispatcher();
        use_effect_with(picker.open, move |open| {
            let outside = (*open).then(|| {
                if let Some(input) = input.cast::<HtmlInputElement>() {
                    let _ = input.focus();
                }
                EventListener::new(&document, "pointerdown", move |event| {
                    let inside = root
                        .get()
                        .zip(
                            event
                                .target()
                                .and_then(|target| target.dyn_into::<Node>().ok()),
                        )
                        .is_some_and(|(element, target)| element.contains(Some(&target)));
                    if !inside {
                        dispatch.dispatch(PickerAction::Close);
                    }
                })
            });
            move || drop(outside)
        });
    }
    {
        let dispatch = picker.dispatcher();
        use_effect_with(props.disabled, move |disabled| {
            if *disabled {
                dispatch.dispatch(PickerAction::Close);
            }
        });
    }
    let choose = {
        let criteria = props.criteria.clone();
        let on_change = props.on_change.clone();
        let dispatch = picker.dispatcher();
        Callback::from(move |filter: LexicalFilter| {
            let mut criteria = criteria.clone();
            criteria.add(filter);
            on_change.emit(criteria);
            dispatch.dispatch(PickerAction::Selected);
        })
    };
    let toggle = {
        let dispatch = picker.dispatcher();
        Callback::from(move |_: MouseEvent| dispatch.dispatch(PickerAction::Toggle))
    };
    let search = {
        let dispatch = picker.dispatcher();
        Callback::from(move |event: InputEvent| {
            dispatch.dispatch(PickerAction::Search(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ));
        })
    };
    let key = {
        let dispatch = picker.dispatcher();
        let choices = choices.clone();
        let choose = choose.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.is_composing() {
                return;
            }
            match event.key().as_str() {
                "ArrowDown" | "ArrowUp" => {
                    event.prevent_default();
                    dispatch.dispatch(PickerAction::Move {
                        forward: event.key() == "ArrowDown",
                        count: choices.len(),
                    });
                }
                "Enter" => {
                    if let Some(filter) = choices
                        .get(highlight)
                        .and_then(|choice| choice.lexical_filter())
                    {
                        event.prevent_default();
                        choose.emit(filter.clone());
                    }
                }
                _ => {}
            }
        })
    };
    let escape = {
        let dispatch = picker.dispatcher();
        let toggle_ref = toggle_ref.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" && !event.is_composing() {
                dispatch.dispatch(PickerAction::Close);
                if let Some(button) = toggle_ref.cast::<HtmlElement>() {
                    let _ = button.focus();
                }
                event.stop_propagation();
            }
        })
    };
    let active = !selected.is_empty();
    html! {
        <div
            ref={root}
            onkeydown={escape}
            class="relative flex min-w-0 flex-wrap items-center gap-2"
            data-lexical-filter-picker=""
        >
            <IconButton
                node_ref={toggle_ref}
                label="Vocabulary filters"
                title="Vocabulary filters"
                expanded={picker.open.to_string()}
                disabled={props.disabled}
                on_click={toggle}
                class={classes!("grid", "size-9", "shrink-0", "place-items-center", "rounded-lg", "border", "disabled:opacity-40", if active { classes!("border-accent", "bg-accent-soft", "text-accent") } else { classes!("border-line", "text-muted", "hover:text-ink") })}
                data={DataAttributes::default().with("data-lexical-filter-toggle", "")}
                icon={IconData::LUCIDE_SLIDERS_HORIZONTAL}
                width="18px"
                height="18px"
            />
            {for selected.iter().map(|filter| {
                let label = catalogue.as_ref().and_then(|catalogue| catalogue.label(&BrowseFilter::Lexical(filter.clone()))).map(str::to_owned).unwrap_or_else(|| filter.fallback_label());
                let remove = {
                    let filter = filter.clone();
                    let mut criteria = props.criteria.clone();
                    criteria.remove(&filter);
                    let on_change = props.on_change.clone();
                    Callback::from(move |_| on_change.emit(criteria.clone()))
                };
                html! {
                    <Button
                        key={format!("{filter:?}")}
                        on_click={remove}
                        disabled={props.disabled}
                        label={format!("Remove {label}")}
                        class="inline-flex items-center gap-1 rounded-full border border-accent bg-accent-soft px-2 py-1 text-xs text-accent disabled:opacity-40"
                        data={DataAttributes::default().with("data-lexical-filter-chip", "")}
                    >
                        {label}<Icon data={IconData::LUCIDE_X} width="12px" height="12px" />
                    </Button>
                }
            })}
            if picker.open && !props.disabled {
                <div
                    data-lexical-filter-panel=""
                    class={classes!("absolute", "top-full", "z-30", "mt-2", "w-[min(24rem,80vw)]", "rounded-xl", "border", "border-line", "bg-canvas", "p-3", "shadow-lg", if props.children.is_empty() { "left-0" } else { "right-0" })}
                >
                    <SearchField
                        node_ref={input}
                        label="Search vocabulary filters"
                        placeholder="Idioms, HSK, categories…"
                        value={picker.query.clone()}
                        on_input={search}
                        on_keydown={key}
                        class="min-h-10 w-full rounded-lg border border-line bg-canvas px-3 text-sm"
                        data={DataAttributes::default().with("data-lexical-filter-search", "")}
                    />
                    {match &metadata {
                        None => html! {
                            <div
                                class="grid place-items-center p-3"
                                role="status"
                                aria-label="Loading vocabulary filters"
                            >
                                <Icon
                                    data={IconData::LUCIDE_REFRESH_CW}
                                    width="18px"
                                    height="18px"
                                    class="animate-spin motion-reduce:animate-none"
                                />
                            </div>
                        },
                        Some(Err(error)) => html! {
                            <InlineError
                                message="Dictionary filters unavailable"
                                code="DICTIONARY_FILTERS"
                                details={error.to_string()}
                                on_retry={Some(retry.clone())}
                            />
                        },
                        Some(Ok(_)) if choices.is_empty() => html! {
                            <p
                                role="status"
                                class="p-2 text-xs text-muted"
                            >
                                {"No matching filters"}
                            </p>
                        },
                        Some(Ok(_)) => html! {
                            <ul
                                class="mt-1 space-y-0.5"
                                aria-label="Vocabulary filter suggestions"
                            >
                                {for choices.iter().enumerate().filter_map(|(index, choice)| {
                                    let filter = choice.lexical_filter()?.clone();
                                    let choose = choose.clone();
                                    Some(html! {
                                        <li key={format!("{filter:?}")}>
                                            <Button
                                                on_click={Callback::from(move |_| choose.emit(filter.clone()))}
                                                class={classes!("w-full", "rounded-lg", "px-2", "py-1.5", "text-left", "text-sm", "hover:bg-raised", (index == highlight).then_some("bg-accent-soft"))}
                                                data={DataAttributes::default().with("data-lexical-filter-choice", "")}
                                            >
                                                <>{choice.label()}</>
                                            </Button>
                                        </li>
                                    })
                                })}
                            </ul>
                        },
                    }}
                    {for props.children.iter()}
                </div>
            }
        </div>
    }
}
