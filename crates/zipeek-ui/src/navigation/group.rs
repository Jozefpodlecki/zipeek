use std::sync::atomic::{AtomicUsize, Ordering};
use web_sys::HtmlElement;
use web_sys::wasm_bindgen::JsCast;
use yew::prelude::*;

use crate::attributes::DataAttributes;

static NEXT_GROUP: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, PartialEq)]
pub struct NavigationOption {
    pub value: AttrValue,
    pub label: AttrValue,
    pub content: Option<Html>,
    pub disabled: bool,
    pub data: DataAttributes,
}

impl NavigationOption {
    pub fn new(value: impl Into<AttrValue>, label: impl Into<AttrValue>) -> Self {
        Self { value: value.into(), label: label.into(), content: None, disabled: false, data: DataAttributes::default() }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum NavigationStyle {
    #[default]
    Pills,
    Underline,
    Accent,
    Outline,
}

impl NavigationStyle {
    fn item_class(self) -> &'static str {
        match self {
            Self::Pills => "rounded-lg text-muted hover:bg-raised data-[selected=true]:bg-brand-action data-[selected=true]:text-white",
            Self::Underline => "border-b-2 border-transparent text-muted hover:text-ink data-[selected=true]:border-accent data-[selected=true]:text-ink",
            Self::Accent => "rounded-lg text-muted hover:bg-raised data-[selected=true]:bg-accent-soft data-[selected=true]:text-accent",
            Self::Outline => "rounded-lg border border-line text-muted hover:bg-raised data-[selected=true]:border-accent data-[selected=true]:bg-accent-soft data-[selected=true]:text-accent",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TabActivation {
    #[default]
    Automatic,
    Manual,
}

#[derive(Clone, Properties, PartialEq)]
pub struct NavigationGroupProps {
    pub label: AttrValue,
    pub options: Vec<NavigationOption>,
    pub value: AttrValue,
    pub on_change: Callback<AttrValue>,
    #[prop_or_default]
    pub style: NavigationStyle,
    #[prop_or_default]
    pub activation: TabActivation,
    #[prop_or_default]
    pub scrollable: bool,
    #[prop_or_default]
    pub id_prefix: Option<AttrValue>,
    #[prop_or_default]
    pub panel_id: Option<AttrValue>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub item_class: Classes,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GroupKind { Tabs, Segments }

#[derive(Properties, PartialEq)]
struct SelectionGroupProps {
    group: NavigationGroupProps,
    kind: GroupKind,
}

#[function_component(TabList)]
pub fn tab_list(props: &NavigationGroupProps) -> Html {
    html! {
        <SelectionGroup
            group={(*props).clone()}
            kind={GroupKind::Tabs}
        />
    }
}

#[function_component(SegmentedControl)]
pub fn segmented_control(props: &NavigationGroupProps) -> Html {
    html! {
        <SelectionGroup
            group={(*props).clone()}
            kind={GroupKind::Segments}
        />
    }
}

pub fn destination(count: usize, index: usize, key: &str, enabled: impl Fn(usize) -> bool) -> Option<usize> {
    if count == 0 || index >= count { return None; }
    match key {
        "Home" => (0..count).find(|&i| enabled(i)),
        "End" => (0..count).rev().find(|&i| enabled(i)),
        "ArrowRight" | "ArrowDown" => (1..=count).map(|offset| (index + offset) % count).find(|&i| enabled(i)),
        "ArrowLeft" | "ArrowUp" => (1..=count).map(|offset| (index + count - offset) % count).find(|&i| enabled(i)),
        _ => None,
    }
}

/// Stable DOM ID for an option, including values with spaces or non-ASCII text.
/// Explicit prefixes belong to the consumer and must be unique per mounted list.
pub fn navigation_item_id(prefix: &str, value: &str) -> String {
    let mut id = format!("{prefix}-");
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' {
            id.push(char::from(byte));
        } else {
            id.push_str(&format!("_{byte:02x}"));
        }
    }
    id
}

#[function_component(SelectionGroup)]
fn selection_group(props: &SelectionGroupProps) -> Html {
    let group = &props.group;
    let tabs = props.kind == GroupKind::Tabs;
    let instance = use_state(|| format!("zipeek-navigation-{}", NEXT_GROUP.fetch_add(1, Ordering::Relaxed)));
    let prefix = group.id_prefix.as_ref().map_or(instance.as_str(), |id| id.as_str());
    let root = use_node_ref();
    let focused = use_state_eq(|| None::<AttrValue>);
    let enabled = |value: &AttrValue| group.options.iter().position(|option| !option.disabled && &option.value == value);
    let focus_index = (*focused).as_ref().and_then(enabled).or_else(|| enabled(&group.value)).or_else(|| group.options.iter().position(|option| !option.disabled));
    {
        let enabled_values = group.options.iter().filter(|option| !option.disabled).map(|option| option.value.clone()).collect::<Vec<_>>();
        let focused = focused.clone();
        use_effect_with(enabled_values, move |enabled| {
            if (*focused).as_ref().is_some_and(|value| !enabled.contains(value)) { focused.set(None); }
        });
    }
    let onblur = {
        let root = root.clone();
        let focused = focused.clone();
        Callback::from(move |event: FocusEvent| {
            let inside = root.cast::<HtmlElement>().zip(event.related_target()).is_some_and(|(root, target)| {
                target.dyn_into::<web_sys::Node>().ok().is_some_and(|node| root.contains(Some(&node)))
            });
            if !inside { focused.set(None); }
        })
    };
    group.data.apply(html! {
        <div
            ref={root.clone()}
            id={format!("{prefix}-list")}
            role={if tabs { "tablist" } else { "group" }}
            aria-label={group.label.clone()}
            data-ui={if tabs { "tab-list" } else { "segmented-control" }}
            data-value={group.value.clone()}
            class={classes!("flex", "min-w-0", "items-center", "gap-1", if group.scrollable { "flex-nowrap overflow-x-auto overscroll-x-contain" } else { "flex-wrap" }, group.class.clone())}
        >
            {for group.options.iter().enumerate().map(|(index, option)| {
                let selected = option.value == group.value;
                let value = option.value.clone();
                let onfocus = { let focused = focused.clone(); let value = value.clone(); Callback::from(move |_: FocusEvent| focused.set(Some(value.clone()))) };
                let onclick = { let callback = group.on_change.clone(); let value = value.clone(); Callback::from(move |_: MouseEvent| callback.emit(value.clone())) };
                let onkeydown = {
                    let options = group.options.clone();
                    let root = root.clone();
                    let callback = group.on_change.clone();
                    let automatic = !tabs || group.activation == TabActivation::Automatic;
                    Callback::from(move |event: KeyboardEvent| {
                        if event.alt_key() || event.ctrl_key() || event.meta_key() { return; }
                        let key = event.key();
                        if key == "ArrowUp" || key == "ArrowDown" { return; }
                        let Some(next) = destination(options.len(), index, &key, |i| !options[i].disabled) else { return; };
                        event.prevent_default();
                        if let Some(button) = root.cast::<HtmlElement>().and_then(|root| root.query_selector(&format!("[data-navigation-index='{next}']")).ok().flatten()).and_then(|element| {
                            element.dyn_into::<HtmlElement>().ok()
                        }) { let _ = button.focus(); }
                        if automatic { callback.emit(options[next].value.clone()); }
                    })
                };
                option.data.apply(html! {
                    <button
                        key={value.to_string()}
                        type="button"
                        id={navigation_item_id(prefix, option.value.as_str())}
                        role={tabs.then_some("tab")}
                        aria-selected={tabs.then(|| selected.to_string())}
                        aria-pressed={(!tabs).then(|| selected.to_string())}
                        aria-label={option.label.clone()}
                        aria-controls={if tabs { group.panel_id.clone() } else { None }}
                        tabindex={if focus_index == Some(index) { "0" } else { "-1" }}
                        disabled={option.disabled}
                        data-part="option"
                        data-navigation-index={index.to_string()}
                        data-selected={selected.to_string()}
                        data-disabled={option.disabled.to_string()}
                        {onfocus}
                        onblur={onblur.clone()}
                        {onclick}
                        {onkeydown}
                        class={classes!("inline-flex", "min-h-10", "min-w-0", "items-center", "justify-center", "gap-2", "px-3", "py-2", "text-sm", "font-medium", "focus-visible:outline-2", "focus-visible:outline-accent", "disabled:opacity-50", "max-sm:min-h-12", group.scrollable.then_some("shrink-0"), group.style.item_class(), group.item_class.clone())}
                    >
                        {option.content.clone().unwrap_or_else(|| html! { {option.label.clone()} })}
                    </button>
                })
            })}
        </div>
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_wraps_and_skips_disabled_options() {
        let enabled = |i| i != 1;
        assert_eq!(destination(3, 0, "ArrowRight", enabled), Some(2));
        assert_eq!(destination(3, 2, "ArrowRight", enabled), Some(0));
        assert_eq!(destination(3, 0, "ArrowLeft", enabled), Some(2));
        assert_eq!(destination(3, 2, "Home", enabled), Some(0));
        assert_eq!(destination(3, 0, "End", enabled), Some(2));
        assert_eq!(destination(3, 0, "ArrowDown", enabled), Some(2));
        assert_eq!(destination(1, 0, "Home", |_| false), None);
        assert_eq!(destination(0, 0, "ArrowRight", |_| true), None);
    }

    #[test]
    fn accessibility_ids_encode_arbitrary_option_keys() {
        assert_eq!(navigation_item_id("profile", "word-sets"), "profile-word-sets");
        assert_ne!(navigation_item_id("group", "a b"), navigation_item_id("group", "a_20b"));
        assert!(!navigation_item_id("group", "词语 test").contains(' '));
    }
}
