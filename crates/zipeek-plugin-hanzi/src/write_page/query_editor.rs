use gloo::events::EventListener;
use web_sys::{HtmlTextAreaElement, wasm_bindgen::JsCast};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::dictionary::vocabulary_query_suggestions;
use zipeek_plugin_web::presentation::SearchActions;
use zipeek_ui::{
    button::{ButtonVariant, IconButton},
    input::*,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum CompletionRequest {
    Closed,
    Typing,
    Explicit,
}

#[derive(Properties, PartialEq)]
pub struct QueryEditorProps {
    pub query: String,
    pub structured: bool,
    pub loading: bool,
    pub active_word_id: Option<i32>,
    pub on_change: Callback<String>,
    pub on_keydown: Callback<KeyboardEvent>,
    pub on_focus: Callback<FocusEvent>,
    pub on_refresh: Callback<MouseEvent>,
}

fn byte_offset(value: &str, utf16: u32) -> usize {
    let mut offset = 0;
    for (index, character) in value.char_indices() {
        if offset >= utf16 as usize {
            return index;
        }
        offset += character.len_utf16();
    }
    value.len()
}

#[function_component(QueryEditor)]
pub fn query_editor(props: &QueryEditorProps) -> Html {
    let input = use_node_ref();
    let dropdown = use_dropdown(false, input.clone());
    let caret = use_state_eq(|| Some(props.query.len()));
    let request = use_state_eq(|| CompletionRequest::Closed);
    let draft = use_state_eq(|| None::<String>);
    let composing = use_mut_ref(|| false);
    let pending_caret = use_mut_ref(|| None::<(String, usize)>);
    let refresh_caret = {
        let input = input.clone();
        let caret = caret.clone();
        Callback::from(move |_: ()| {
            if let Some(input) = input.cast::<HtmlTextAreaElement>() {
                let start = input.selection_start().ok().flatten();
                let end = input.selection_end().ok().flatten();
                caret.set(
                    start
                        .filter(|_| start == end)
                        .map(|position| byte_offset(&input.value(), position)),
                );
            }
        })
    };
    let publish = {
        let change = props.on_change.clone();
        let draft = draft.clone();
        let composing = composing.clone();
        let refresh = refresh_caret.clone();
        let request = request.clone();
        Callback::from(move |value: String| {
            *composing.borrow_mut() = false;
            draft.set(None);
            change.emit(value);
            refresh.emit(());
            request.set(CompletionRequest::Typing);
        })
    };
    let current_publish = use_mut_ref(|| publish.clone());
    *current_publish.borrow_mut() = publish.clone();
    {
        let input = input.clone();
        let current_publish = current_publish.clone();
        let composing = composing.clone();
        let dropdown = dropdown.clone();
        let request = request.clone();
        use_effect_with((), move |_| {
            let listeners = input.cast::<HtmlTextAreaElement>().map(|input| {
                let start = EventListener::new(&input, "compositionstart", move |_| {
                    *composing.borrow_mut() = true;
                    request.set(CompletionRequest::Closed);
                    dropdown.close();
                });
                let end = EventListener::new(&input, "compositionend", move |event| {
                    if let Some(input) = event
                        .target()
                        .and_then(|target| target.dyn_into::<HtmlTextAreaElement>().ok())
                    {
                        current_publish.borrow().emit(input.value());
                    }
                });
                (start, end)
            });
            move || drop(listeners)
        });
    }
    {
        let input = input.clone();
        let pending = pending_caret.clone();
        let caret = caret.clone();
        use_effect_with(props.query.clone(), move |query| {
            if let Some((expected, position)) = pending.borrow_mut().take() {
                if expected == *query
                    && let Some(input) = input.cast::<HtmlTextAreaElement>()
                {
                    let position = if query.is_char_boundary(position) {
                        position
                    } else {
                        query.len()
                    };
                    let offset = query[..position].encode_utf16().count() as u32;
                    let _ = input.set_selection_range(offset, offset);
                    caret.set(Some(position));
                }
            }
        });
    }
    let suggestions = if props.structured && draft.is_none() {
        caret
            .map(|caret| vocabulary_query_suggestions(&props.query, caret))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let options = suggestions
        .iter()
        .map(|suggestion| {
            let mut option = SelectOption::new(&suggestion.token, &suggestion.token);
            option.description = Some(suggestion.description.into());
            option
        })
        .collect::<Vec<_>>();
    let fragment = caret
        .and_then(|caret| props.query.get(..caret))
        .and_then(|prefix| prefix.chars().next_back())
        .is_some_and(|character| !character.is_whitespace());
    {
        let dropdown = dropdown.clone();
        let eligible = !options.is_empty()
            && (*request == CompletionRequest::Explicit
                || (*request == CompletionRequest::Typing && fragment));
        use_effect_with(
            (
                props.query.clone(),
                *caret,
                *request,
                eligible,
                draft.clone(),
            ),
            move |(_, _, _, eligible, _)| {
                if *eligible && dropdown.anchor_focused() {
                    dropdown.open(None);
                } else {
                    dropdown.close();
                }
            },
        );
    }
    let commit = {
        let suggestions = suggestions.clone();
        let change = props.on_change.clone();
        let input = input.clone();
        let pending = pending_caret.clone();
        let dropdown = dropdown.clone();
        let request = request.clone();
        Callback::from(move |value: AttrValue| {
            if let Some(suggestion) = suggestions
                .iter()
                .find(|suggestion| suggestion.token == value.as_str())
            {
                *pending.borrow_mut() = Some((suggestion.query.clone(), suggestion.caret));
                change.emit(suggestion.query.clone());
                request.set(CompletionRequest::Closed);
                dropdown.close();
                if let Some(input) = input.cast::<HtmlTextAreaElement>() {
                    let _ = input.focus();
                }
            }
        })
    };
    let on_input = {
        let draft = draft.clone();
        let composing = composing.clone();
        let dropdown = dropdown.clone();
        Callback::from(move |event: InputEvent| {
            let value = event.target_unchecked_into::<HtmlTextAreaElement>().value();
            if event.is_composing() || *composing.borrow() {
                draft.set(Some(value));
                dropdown.close();
            } else {
                publish.emit(value);
            }
        })
    };
    let on_keydown = {
        let dropdown = dropdown.clone();
        let options = options.clone();
        let request = request.clone();
        let fallback = props.on_keydown.clone();
        let commit = commit.clone();
        let composing = composing.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.is_composing() || event.key_code() == 229 || *composing.borrow() {
                return;
            }
            if event.ctrl_key() && event.key() == " " {
                event.prevent_default();
                request.set(CompletionRequest::Explicit);
                return;
            }
            if event.ctrl_key() || event.meta_key() {
                return;
            }
            match event.key().as_str() {
                "ArrowDown" | "ArrowUp" if dropdown.is_open() && !event.shift_key() => {
                    event.prevent_default();
                    let direction = if event.key() == "ArrowDown" {
                        OptionDirection::Next
                    } else {
                        OptionDirection::Previous
                    };
                    dropdown.highlight(next_enabled(
                        &options,
                        dropdown.active(&options),
                        direction,
                    ));
                }
                "Enter" if dropdown.is_open() && dropdown.active(&options).is_some() => {
                    event.prevent_default();
                    if let Some(value) = dropdown.active(&options) {
                        commit.emit(value.clone());
                    }
                }
                "Escape" => {
                    event.prevent_default();
                    dropdown.close();
                    request.set(CompletionRequest::Closed);
                }
                "Tab" => {
                    dropdown.close();
                    request.set(CompletionRequest::Closed);
                }
                "Enter" if event.shift_key() => (),
                "ArrowDown" | "ArrowUp" if event.alt_key() => fallback.emit(event),
                "Enter" => fallback.emit(event),
                _ => (),
            }
        })
    };
    let on_blur = {
        let request = request.clone();
        let close = dropdown.on_blur();
        Callback::from(move |event: FocusEvent| {
            request.set(CompletionRequest::Closed);
            close.emit(event);
        })
    };
    let show_filters = {
        let input = input.clone();
        let request = request.clone();
        let caret = caret.clone();
        let pending = pending_caret.clone();
        let query = props.query.clone();
        let change = props.on_change.clone();
        Callback::from(move |_: MouseEvent| {
            let value = if query.is_empty() || query.ends_with(char::is_whitespace) {
                query.clone()
            } else {
                format!("{query} ")
            };
            *pending.borrow_mut() = (value != query).then(|| (value.clone(), value.len()));
            caret.set(Some(value.len()));
            if value != query {
                change.emit(value.clone());
            }
            if let Some(input) = input.cast::<HtmlTextAreaElement>() {
                let _ = input.focus();
                let end = value.encode_utf16().count() as u32;
                let _ = input.set_selection_range(end, end);
            }
            request.set(CompletionRequest::Explicit);
        })
    };
    let controls = if dropdown.expanded() {
        Some(dropdown.list_id())
    } else {
        props
            .active_word_id
            .map(|_| AttrValue::from("write-hanzi-suggestions"))
    };
    let active = dropdown.active_id(&options).or_else(|| {
        (!dropdown.expanded())
            .then(|| {
                props
                    .active_word_id
                    .map(|id| AttrValue::from(format!("write-hanzi-suggestion-{id}")))
            })
            .flatten()
    });
    let on_select = refresh_caret.clone().reform(|_: Event| ());
    let on_keyup = refresh_caret.clone().reform(|_: KeyboardEvent| ());
    let on_click = refresh_caret.reform(|_: MouseEvent| ());
    html! {
        <SearchFrame class="studio-query-editor flex flex-col gap-0 rounded-lg border border-line bg-raised px-2 focus-within:border-accent/60">
            <Combobox
                multiline=true
                node_ref={input.clone()}
                id="write-hanzi-search"
                label="Find a Chinese word"
                class="studio-query-input w-full min-w-0 border-0 bg-transparent px-2 py-2 text-sm outline-none shadow-none write-hanzi-combobox"
                value={draft.as_ref().unwrap_or(&props.query).clone()}
                maxlength={if props.structured { "512" } else { "128" }}
                expanded={dropdown.expanded() || props.active_word_id.is_some()}
                {controls}
                active_id={active}
                autocomplete="off"
                spellcheck="false"
                placeholder={if props.structured { "Search words or add a filter" } else { "Find in this set" }}
                {on_input}
                {on_keydown}
                on_focus={props.on_focus.clone()}
                {on_blur}
                {on_select}
                {on_keyup}
                {on_click}
            />
            <div class="flex w-full shrink-0 items-center justify-end py-1">
                <span class="inline-flex size-4 shrink-0 items-center justify-center">
                    if props.loading {
                        <span
                            role="status"
                            aria-label="Loading vocabulary"
                            class="h-4 w-4 animate-spin rounded-full border-2 border-accent border-t-transparent"
                        />
                    }
                </span>
                if props.structured {
                    <IconButton
                        label="Search filters"
                        title="Search filters (Ctrl+Space)"
                        variant={ButtonVariant::SearchAction}
                        icon={IconData::LUCIDE_FILTER}
                        on_click={show_filters}
                    />
                }
                if props.structured {
                    <IconButton
                        label="Refresh search"
                        title="Refresh search"
                        variant={ButtonVariant::SearchAction}
                        icon={IconData::LUCIDE_REFRESH_CW}
                        on_click={props.on_refresh.clone()}
                        disabled={props.loading || props.query.trim().is_empty()}
                    />
                }
                <SearchActions
                    value={props.query.clone()}
                    input={input}
                    on_change={props.on_change.clone()}
                    max_length={if props.structured { 512 } else { 128 }}
                />
            </div>
            <DropdownPopup
                dropdown={dropdown}
                contents={DropdownContents::Options(options)}
                label={Some(AttrValue::from("Search filters"))}
                on_select={commit}
            />
        </SearchFrame>
    }
}
