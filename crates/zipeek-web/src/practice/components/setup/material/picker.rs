use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use web_sys::{Element, FocusEvent, HtmlInputElement, InputEvent, KeyboardEvent, MouseEvent, Node};
use yew::{AttrValue, Callback, Html, Properties, TargetCast, classes, function_component, html};
use yew::functional::{use_effect_with, use_node_ref, use_state_eq};
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

use crate::platform::browser::use_browser_document;

const PAGE_SIZE: usize = 8;

#[derive(Clone, PartialEq)]
pub struct PickerRow {
    pub id: String,
    pub label: String,
    pub detail: String,
    pub group: String,
    pub icon: IconData,
    pub selected: bool,
    pub disabled: bool,
}

#[derive(Properties, PartialEq)]
pub struct MaterialPickerProps {
    pub id: AttrValue,
    pub label: AttrValue,
    pub placeholder: AttrValue,
    pub rows: Vec<PickerRow>,
    pub selected: Vec<PickerRow>,
    pub query: String,
    pub on_query: Callback<String>,
    pub on_select: Callback<String>,
    #[prop_or(true)]
    pub multiple: bool,
    #[prop_or(true)]
    pub local_filter: bool,
    #[prop_or_default]
    pub loading: bool,
    #[prop_or_default]
    pub error: Option<String>,
    #[prop_or_default]
    pub hint: Option<AttrValue>,
    #[prop_or_default]
    pub embedded_heading: bool,
}

#[function_component(MaterialPicker)]
pub fn material_picker(props: &MaterialPickerProps) -> Html {
    let open = use_state_eq(|| false);
    let page = use_state_eq(|| 0usize);
    let active = use_state_eq(|| None::<String>);
    let root = use_node_ref();
    let field = use_node_ref();
    let document = use_browser_document();
    {
        let root = root.clone();
        let open = open.clone();
        use_effect_with(*open, move |visible| {
            let listener = (*visible).then(|| EventListener::new(&document, "pointerdown", move |event| {
                let inside = root.cast::<Element>().zip(event.target().and_then(|target| target.dyn_into::<Node>().ok()))
                    .is_some_and(|(element, target)| element.contains(Some(&target)));
                if !inside { open.set(false); }
            }));
            move || drop(listener)
        });
    }
    let needle = props.query.trim().to_lowercase();
    let matches = props.rows.iter().filter(|row| {
        !props.local_filter || needle.is_empty() || [&row.label, &row.detail, &row.group, &row.id].iter().any(|value| value.to_lowercase().contains(&needle))
    }).cloned().collect::<Vec<_>>();
    let total = matches.len();
    let current_page = (*page).min(total.saturating_sub(1) / PAGE_SIZE);
    let visible = matches.iter().skip(current_page * PAGE_SIZE).take(PAGE_SIZE).collect::<Vec<_>>();
    let active_id = (*active).as_ref().and_then(|id| visible.iter().position(|row| &row.id == id))
        .map(|index| AttrValue::from(format!("{}-option-{index}", props.id)));
    let results_id = format!("{}-results", props.id);
    let on_input = {
        let open = open.clone();
        let page = page.clone();
        let active = active.clone();
        let on_query = props.on_query.clone();
        Callback::from(move |event: InputEvent| {
            page.set(0);
            active.set(None);
            open.set(true);
            on_query.emit(event.target_unchecked_into::<HtmlInputElement>().value());
        })
    };
    let show = {
        let open = open.clone();
        Callback::from(move |_: FocusEvent| open.set(true))
    };
    let toggle = {
        let open = open.clone();
        let field = field.clone();
        Callback::from(move |_: MouseEvent| {
            if *open { open.set(false); } else {
                open.set(true);
                if let Some(input) = field.cast::<HtmlInputElement>() { let _ = input.focus(); }
            }
        })
    };
    let select = {
        let open = open.clone();
        let field = field.clone();
        let on_select = props.on_select.clone();
        let multiple = props.multiple;
        Callback::from(move |id: String| {
            on_select.emit(id);
            if multiple {
                if let Some(input) = field.cast::<HtmlInputElement>() { let _ = input.focus(); }
            } else { open.set(false); }
        })
    };
    let on_key = {
        let open = open.clone();
        let active = active.clone();
        let page = page.clone();
        let select = select.clone();
        let matches = matches.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.is_composing() { return; }
            match event.key().as_str() {
                "Escape" => { event.prevent_default(); open.set(false); }
                "Tab" => open.set(false),
                "ArrowDown" | "ArrowUp" => {
                    event.prevent_default();
                    open.set(true);
                    let choices = matches.iter().enumerate().filter(|(_, row)| !row.disabled).collect::<Vec<_>>();
                    if choices.is_empty() { return; }
                    let position = choices.iter().position(|(_, row)| (*active).as_ref() == Some(&row.id));
                    let next = if event.key() == "ArrowDown" {
                        position.map_or(0, |index| (index + 1) % choices.len())
                    } else { position.map_or(choices.len() - 1, |index| (index + choices.len() - 1) % choices.len()) };
                    let (index, row) = choices[next];
                    page.set(index / PAGE_SIZE);
                    active.set(Some(row.id.clone()));
                }
                "Enter" if *open => {
                    event.prevent_default();
                    let row = matches.iter().find(|row| !row.disabled && (*active).as_ref() == Some(&row.id))
                        .or_else(|| matches.iter().skip(current_page * PAGE_SIZE).take(PAGE_SIZE).find(|row| !row.disabled));
                    if let Some(row) = row { select.emit(row.id.clone()); }
                }
                _ => {}
            }
        })
    };
    let previous = {
        let page = page.clone();
        let active = active.clone();
        Callback::from(move |_| { active.set(None); page.set(current_page.saturating_sub(1)); })
    };
    let next = {
        let page = page.clone();
        let active = active.clone();
        Callback::from(move |_| { active.set(None); page.set(current_page + 1); })
    };
    html! {
        <div
            ref={root}
            class="min-w-0 space-y-2"
            data-material-picker={props.id.clone()}
        >
            <div class={classes!("flex", "flex-wrap", "items-center", "justify-between", "gap-2", props.embedded_heading.then_some("sr-only"))}>
                <label
                    for={props.id.clone()}
                    class={Typography::SmallHeading.class()}
                >
                    {props.label.clone()}
                </label>
                if props.multiple && !props.selected.is_empty() {
                    <span class={Typography::Caption.class()}>
                        {format!("{} selected", props.selected.len())}
                    </span>
                }
            </div>
            if !props.selected.is_empty() {
                <div
                    class="flex flex-wrap gap-1.5"
                    aria-label="Selected material"
                >
                    {for props.selected.iter().map(|row| {
                        let callback = props.on_select.reform({ let id = row.id.clone(); move |_: MouseEvent| id.clone() });
                        if props.multiple {
                            html! { <Button key={row.id.clone()} class="inline-flex max-w-full min-h-9 items-center gap-1.5 rounded-lg border border-line bg-accent-soft px-2.5 text-sm focus-visible:outline-2 focus-visible:outline-accent" label={format!("Remove {}", row.label)} on_click={callback} data={DataAttributes::default().with("data-material-selected", row.id.clone()).with("data-material-remove", row.id.clone())}>
                                <Icon
                                    data={row.icon}
                                    width="15px"
                                    class="shrink-0"
                                />
                                <span class="truncate">
                                    {&row.label}
                                </span>
                                <Icon
                                    data={IconData::LUCIDE_X}
                                    width="14px"
                                    class="shrink-0 text-muted"
                                />
                            </Button> }
                        } else {
                            html! {
                                <span
                                    key={row.id.clone()}
                                    class="inline-flex max-w-full items-center gap-2 rounded-lg border border-line bg-accent-soft px-3 py-2 text-sm"
                                    data-material-selected={row.id.clone()}
                                >
                                    <Icon
                                        data={row.icon}
                                        width="16px"
                                    />
                                    <span class="truncate">
                                        {&row.label}
                                    </span>
                                    <Icon
                                        data={IconData::LUCIDE_CHECK}
                                        width="14px"
                                    />
                                </span>
                            }
                        }
                    })}
                </div>
            }
            <div class="flex items-center gap-2 rounded-lg border border-line bg-raised px-3 focus-within:border-accent [&>svg]:shrink-0">
                <Icon
                    data={IconData::LUCIDE_SEARCH}
                    width="17px"
                    class="text-muted"
                />
                <Combobox id={props.id.clone()} label={props.label.clone()} controls={results_id.clone()} active_id={if *open { active_id } else { None }} expanded={*open}
                    class="min-h-11 min-w-0 flex-1 bg-transparent text-sm" value={props.query.clone()} placeholder={props.placeholder.clone()} search=true autocomplete="off" maxlength="128" node_ref={field} {on_input} on_keydown={on_key} on_focus={show} />
                <IconButton
                    class="min-h-11 min-w-10 text-muted"
                    icon={if *open {IconData::LUCIDE_CHEVRON_UP} else {IconData::LUCIDE_CHEVRON_DOWN}}
                    label="Toggle search results"
                    title="Toggle search results"
                    expanded={(*open).to_string()}
                    controls={results_id.clone()}
                    on_click={toggle}
                />
            </div>
            if let Some(error) = &props.error {
                <p
                    role="alert"
                    class="text-sm text-danger"
                >
                    {error}
                </p>
            }
            if *open {
                <div
                    class="rounded-xl border border-line bg-surface p-1.5"
                    data-material-picker-results={props.id.clone()}
                >
                    if props.loading { <p class="flex items-center gap-2 p-3 text-sm text-muted" role="status"><Icon data={IconData::LUCIDE_REFRESH_CW} width="16px" class="animate-spin motion-reduce:animate-none" />{"Loading…"}</p> }
                    else if total == 0 && props.error.is_none() { <p class="p-3 text-sm text-muted" role="status">{if props.query.trim().is_empty() { "No available choices. Enter a search if applicable." } else { "No matching results." }}</p> }
                    <OptionList
                        id={results_id}
                        kind={OptionListKind::Block}
                        multiple={props.multiple}
                        class="space-y-1"
                        label={props.label.clone()}
                    >
                        {for visible.iter().enumerate().map(|(index, row)| {
                            let onclick = select.reform({let id = row.id.clone(); move |_: MouseEvent| id.clone()});
                            html! { <ListOption key={row.id.clone()} id={format!("{}-option-{index}", props.id)} class={classes!("flex", "w-full", "min-h-12", "items-center", "gap-3", "rounded-lg", "px-3", "py-2", "text-left", "hover:bg-raised", "disabled:opacity-50", row.selected.then_some("bg-accent-soft"), ((*active).as_ref() == Some(&row.id)).then_some("ring-1 ring-accent"))} selected={row.selected} disabled={row.disabled} preserve_focus=true on_select={onclick} data={DataAttributes::default().with("data-material-option", row.id.clone())}>
                                <Icon
                                    data={row.icon}
                                    width="19px"
                                    class="shrink-0 text-muted"
                                />
                                <span class="min-w-0 flex-1">
                                    <span class="block break-words text-sm font-medium">
                                        {&row.label}
                                    </span>
                                    <span class="block break-words text-xs text-muted">
                                        {[row.group.as_str(), row.detail.as_str()].into_iter().filter(|v| !v.is_empty()).collect::<Vec<_>>().join(" · ")}
                                    </span>
                                </span>
                                <Icon
                                    data={if row.selected {IconData::LUCIDE_CHECK} else {IconData::LUCIDE_PLUS}}
                                    width="17px"
                                    class="shrink-0 text-muted"
                                />
                            </ListOption> }
                        })}
                    </OptionList>
                    if total > PAGE_SIZE {
                        <div class="flex items-center justify-between gap-2 border-t border-line pt-1 text-xs text-muted">
                            <IconButton
                                class="min-h-10 min-w-10"
                                label="Previous results"
                                title="Previous results"
                                icon={IconData::LUCIDE_CHEVRON_LEFT}
                                disabled={current_page == 0}
                                on_click={previous}
                            />
                            <span>
                                {format!("{}–{} / {total}", current_page * PAGE_SIZE + 1, ((current_page + 1) * PAGE_SIZE).min(total))}
                            </span>
                            <IconButton
                                class="min-h-10 min-w-10"
                                label="Next results"
                                title="Next results"
                                icon={IconData::LUCIDE_CHEVRON_RIGHT}
                                disabled={(current_page + 1) * PAGE_SIZE >= total}
                                on_click={next}
                            />
                        </div>
                    }
                </div>
            }
            if let Some(hint) = &props.hint { <p class={Typography::Caption.class()}>{hint.clone()}</p> }
        </div>
    }
}
