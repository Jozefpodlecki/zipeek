use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, KeyboardEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::{attributes::DataAttributes, navigation::TabButton};

#[derive(Clone, PartialEq)]
pub struct NavigationItem {
    pub key: &'static str,
    pub label: &'static str,
    pub icon: IconData,
}

#[derive(Properties, PartialEq)]
pub struct NavigationRowProps {
    pub items: Vec<NavigationItem>,
    pub selected: &'static str,
    pub primary: bool,
    pub on_select: Callback<&'static str>,
}

#[function_component(NavigationRow)]
pub fn navigation_row(props: &NavigationRowProps) -> Html {
    let (prefix, panel, label, row_class) = if props.primary {
        (
            "profile-section",
            "profile-section-panel",
            "Profile sections",
            "flex flex-wrap gap-1 rounded-xl border border-line bg-surface p-1",
        )
    } else {
        (
            "profile-tab",
            "profile-tab-panel",
            "Profile subsections",
            "flex flex-wrap gap-1 border-b border-line pb-2",
        )
    };
    html! {
        <div
            role="tablist"
            aria-label={label}
            id={format!("{prefix}-list")}
            class={row_class}
        >
            {for props.items.iter().enumerate().map(|(index, item)| {
                let selected = props.selected == item.key;
                let key = item.key;
                let on_click = props.on_select.reform(move |_: MouseEvent| key);
                let on_keydown = {
                    let items = props.items.clone();
                    let select = props.on_select.clone();
                    Callback::from(move |event: KeyboardEvent| {
                        let (next, movement) = match event.key().as_str() {
                            "ArrowRight" => ((index + 1) % items.len(), TabFocusMovement::Next),
                            "ArrowLeft" => ((index + items.len() - 1) % items.len(), TabFocusMovement::Previous),
                            "Home" => (0, TabFocusMovement::First),
                            "End" => (items.len() - 1, TabFocusMovement::Last),
                            _ => return,
                        };
                        event.prevent_default();
                        select.emit(items[next].key);
                        focus_profile_tab(&event, movement);
                    })
                };
                let selected_class = match (selected, props.primary) {
                    (true, true) => "bg-brand-action text-white",
                    (true, false) => "bg-accent-soft text-accent",
                    (false, _) => "text-muted hover:bg-raised",
                };
                let class = classes!(
                    "inline-flex", "items-center", "justify-center", "gap-2",
                    "rounded-lg", "px-3", "py-2", "text-sm", "whitespace-nowrap",
                    "focus-visible:outline-2", "focus-visible:outline-accent",
                    props.primary.then_some("flex-1"),
                    props.primary.then_some("font-semibold"),
                    selected_class,
                );
                html! {
                    <TabButton
                        key={item.key}
                        id={format!("{prefix}-{}", item.key)}
                        controls={panel}
                        tab_index={if selected { "0" } else { "-1" }}
                        {selected}
                        {class}
                        on_select={on_click}
                        {on_keydown}
                        data={DataAttributes::default().with("data-tab", item.key)}
                    >
                        <Icon data={item.icon} width="16px" height="16px" />{item.label}
                    </TabButton>
                }
            })}
        </div>
    }
}

enum TabFocusMovement {
    Next,
    Previous,
    First,
    Last,
}

fn focus_profile_tab(event: &KeyboardEvent, movement: TabFocusMovement) {
    let Some(current) = event
        .current_target()
        .and_then(|target| target.dyn_into::<Element>().ok())
    else {
        return;
    };
    let Some(parent) = current.parent_element() else {
        return;
    };
    let destination = match movement {
        TabFocusMovement::Next => current
            .next_element_sibling()
            .or_else(|| parent.first_element_child()),
        TabFocusMovement::Previous => current
            .previous_element_sibling()
            .or_else(|| parent.last_element_child()),
        TabFocusMovement::First => parent.first_element_child(),
        TabFocusMovement::Last => parent.last_element_child(),
    };
    if let Some(button) = destination.and_then(|element| element.dyn_into::<HtmlElement>().ok()) {
        let _ = button.focus();
    }
}

