use super::SelectOption;
use crate::listener::ScopedListener;
use super::state::*;
use crate::attributes::DataAttributes;
use crate::feedback::*;
use crate::input::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use web_sys::wasm_bindgen::JsCast;
use web_sys::{EventTarget, HtmlElement, Node, ShowPopoverOptions, console, window};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, PartialEq)]
pub struct Dropdown {
    pub(in crate::input) anchor: NodeRef,
    popup: NodeRef,
    id: AttrValue,
    interaction: UseReducerHandle<DropdownState>,
}

impl Dropdown {
    pub fn popup_id(&self) -> AttrValue {
        format!("{}-popup", self.id).into()
    }

    pub fn list_id(&self) -> AttrValue {
        format!("{}-list", self.id).into()
    }

    fn option_id(&self, index: usize) -> AttrValue {
        format!("{}-option-{index}", self.id).into()
    }

    pub fn expanded(&self) -> bool {
        self.interaction.expanded()
    }

    pub fn is_open(&self) -> bool {
        self.popup.cast::<HtmlElement>().is_some_and(|popup| {
            popup.matches(":popover-open").unwrap_or(false)
        })
    }

    pub fn state(&self) -> &'static str {
        if self.expanded() { "open" } else { "closed" }
    }

    pub fn active(&self, options: &[SelectOption]) -> Option<&AttrValue> {
        self.interaction.active().filter(|value| {
            options.iter().any(|option| !option.disabled && &option.value == *value)
        })
    }

    pub fn active_id(&self, options: &[SelectOption]) -> Option<AttrValue> {
        if !self.expanded() {
            return None;
        }
        let active = self.active(options)?;
        options.iter().position(|option| &option.value == active).map(|index| self.option_id(index))
    }

    pub fn highlight(&self, value: Option<AttrValue>) {
        self.interaction.dispatch(DropdownAction::Highlight(value));
    }

    pub fn open(&self, active: Option<AttrValue>) {
        let (Some(anchor), Some(popup)) = (
            self.anchor.cast::<HtmlElement>(),
            self.popup.cast::<HtmlElement>(),
        ) else {
            return;
        };
        self.place(&anchor, &popup);
        if !self.is_open() {
            let options = ShowPopoverOptions::new();
            options.set_source(&anchor);
            if let Err(error) = popup.show_popover_with_options(&options) {
                console::error_1(&error);
                self.interaction.dispatch(DropdownAction::Close);
                return;
            }
        }
        self.interaction.dispatch(DropdownAction::Open(active));
    }

    pub fn close(&self) {
        if self.is_open()
            && let Some(popup) = self.popup.cast::<HtmlElement>()
            && let Err(error) = popup.hide_popover()
        {
            console::error_1(&error);
        }
        if self.is_open() {
            self.sync_toggle();
        } else {
            self.interaction.dispatch(DropdownAction::Close);
        }
    }

    pub fn anchor_focused(&self) -> bool {
        self.anchor.cast::<HtmlElement>().is_some_and(|anchor| {
            anchor.matches(":focus").unwrap_or(false)
        })
    }

    fn contains_node(&self, node: &Node) -> bool {
        [&self.anchor, &self.popup].iter().any(|reference| {
            reference.cast::<Node>().is_some_and(|element| element.contains(Some(node)))
        })
    }

    pub fn on_blur(&self) -> Callback<FocusEvent> {
        let dropdown = self.clone();
        Callback::from(move |event: FocusEvent| {
            if let Some(next) = event.related_target().and_then(|target| target.dyn_into::<Node>().ok())
                && !dropdown.contains_node(&next)
            {
                dropdown.close();
            }
        })
    }

    fn sync_toggle(&self) {
        self.interaction.dispatch(DropdownAction::VisibilityChanged(self.is_open()));
    }

    fn retain_enabled(&self, enabled: Vec<AttrValue>) {
        self.interaction.dispatch(DropdownAction::RetainEnabled(enabled));
    }

    fn place(&self, anchor: &HtmlElement, popup: &HtmlElement) {
        let Some(window) = window() else {
            return;
        };
        let Some(layout_height) = window.inner_height().ok().and_then(|value| value.as_f64()) else {
            return;
        };
        let Some(layout_width) = window.inner_width().ok().and_then(|value| value.as_f64()) else {
            return;
        };
        let (left, top, width, height) = window.visual_viewport().map_or(
            (0.0, 0.0, layout_width, layout_height),
            |viewport| (viewport.offset_left(), viewport.offset_top(), viewport.width(), viewport.height()),
        );
        let rect = anchor.get_bounding_client_rect();
        let minimum = if popup.get_attribute("data-sizing").as_deref() == Some("compact") {
            72.0
        } else {
            176.0
        };
        let popup_width = rect.width().max(minimum).min((width - 16.0).max(1.0));
        let popup_left = rect.left().max(left + 8.0).min(left + width - popup_width - 8.0);
        let above = (rect.top() - top - 12.0).max(0.0);
        let below = (top + height - rect.bottom() - 12.0).max(0.0);
        let upward = below < 200.0 && above > below;
        let popup_height = (if upward { above } else { below }).min(320.0);
        let anchor_name = format!("--{}", self.id);
        if let Err(error) = anchor.style().set_property("anchor-name", &anchor_name) {
            console::error_1(&error);
        }
        let style = format!(
            "--dropdown-anchor:{anchor_name};--dropdown-left:{popup_left}px;--dropdown-top:{}px;--dropdown-bottom:{}px;--dropdown-width:{popup_width}px;--dropdown-height:{popup_height}px;--dropdown-x-offset:{}px",
            rect.bottom() + 4.0,
            layout_height - rect.top() + 4.0,
            popup_left - rect.left(),
        );
        if let Err(error) = popup.set_attribute("style", &style) {
            console::error_1(&error);
        }
        if let Err(error) = popup.set_attribute("data-placement", if upward { "top" } else { "bottom" }) {
            console::error_1(&error);
        }
    }

    fn refresh_position(&self) {
        if !self.is_open() {
            return;
        }
        if let (Some(anchor), Some(popup)) = (
            self.anchor.cast::<HtmlElement>(),
            self.popup.cast::<HtmlElement>(),
        ) {
            self.place(&anchor, &popup);
        }
    }

    fn scroll_highlight_into_view(&self) {
        if !self.is_open() {
            return;
        }
        let Some(popup) = self.popup.cast::<HtmlElement>() else {
            return;
        };
        if let Ok(Some(option)) = popup.query_selector("[data-highlighted='true']") {
            let bounds = popup.get_bounding_client_rect();
            let option = option.get_bounding_client_rect();
            let offset = if option.top() < bounds.top() {
                option.top() - bounds.top()
            } else if option.bottom() > bounds.bottom() {
                option.bottom() - bounds.bottom()
            } else {
                0.0
            };
            if offset != 0.0 {
                popup.set_scroll_top(popup.scroll_top().saturating_add(offset.round() as i32));
            }
        }
    }

    fn open_listeners(&self) -> Vec<ScopedListener> {
        let Some(window) = window() else {
            return Vec::new();
        };
        let mut targets = vec![
            (window.clone().unchecked_into::<EventTarget>(), "resize", false),
            (window.clone().unchecked_into::<EventTarget>(), "scroll", true),
            (window.clone().unchecked_into::<EventTarget>(), "focusin", true),
            (window.clone().unchecked_into::<EventTarget>(), "blur", false),
        ];
        if let Some(viewport) = window.visual_viewport() {
            targets.push((viewport.clone().unchecked_into::<EventTarget>(), "resize", false));
            targets.push((viewport.unchecked_into::<EventTarget>(), "scroll", false));
        }
        targets.into_iter().filter_map(|(target, name, capture)| {
            let dropdown = self.clone();
            ScopedListener::new(target, name, capture, move |event| {
                match event.type_().as_str() {
                    "focusin" => {
                        if let Some(node) = event.target().and_then(|target| target.dyn_into::<Node>().ok())
                            && !dropdown.contains_node(&node)
                        {
                            dropdown.close();
                        }
                    }
                    "blur" => dropdown.close(),
                    "scroll" if event.target().and_then(|target| target.dyn_into::<Node>().ok())
                        .is_some_and(|target| dropdown.popup.cast::<Node>()
                            .is_some_and(|popup| popup.contains(Some(&target)))) => (),
                    _ => dropdown.refresh_position(),
                }
            })
        }).collect()
    }
}

#[hook]
pub fn use_dropdown(disabled: bool, anchor: NodeRef) -> Dropdown {
    let popup = use_node_ref();
    let id = use_state(|| AttrValue::from(format!("zipeek-dropdown-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))));
    let interaction = use_reducer_eq(DropdownState::default);
    let dropdown = Dropdown { anchor, popup, id: (*id).clone(), interaction };
    {
        let dropdown = dropdown.clone();
        use_effect_with(disabled, move |disabled| {
            if *disabled {
                dropdown.close();
            }
        });
    }
    {
        let dropdown = dropdown.clone();
        use_effect_with(dropdown.expanded(), move |expanded| {
            let listeners = if *expanded {
                dropdown.refresh_position();
                dropdown.open_listeners()
            } else {
                Vec::new()
            };
            move || drop(listeners)
        });
    }
    dropdown
}

#[derive(Clone, PartialEq)]
pub enum DropdownContents {
    Options(Vec<SelectOption>),
    Pending(Vec<SelectOption>),
    Failed { options: Vec<SelectOption>, message: AttrValue },
}

impl DropdownContents {
    pub fn options(&self) -> &[SelectOption] {
        match self {
            Self::Options(options) | Self::Pending(options) | Self::Failed { options, .. } => options,
        }
    }

    fn status(&self) -> &'static str {
        match self {
            Self::Options(options) if options.is_empty() => "empty",
            Self::Options(_) => "ready",
            Self::Pending(_) => "pending",
            Self::Failed { .. } => "failed",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SelectionIndicator {
    #[default]
    Checkmark,
    Highlight,
}

#[derive(Properties, PartialEq)]
pub struct DropdownPopupProps {
    pub dropdown: Dropdown,
    pub contents: DropdownContents,
    pub on_select: Callback<AttrValue>,
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub selected: Option<AttrValue>,
    #[prop_or_default]
    pub indicator: SelectionIndicator,
    #[prop_or_else(|| AttrValue::from("No options available"))]
    pub empty_text: AttrValue,
}

#[function_component(DropdownPopup)]
pub fn dropdown_popup(props: &DropdownPopupProps) -> Html {
    let dropdown = &props.dropdown;
    let options = props.contents.options();
    {
        let dropdown = dropdown.clone();
        let enabled = options.iter().filter(|option| !option.disabled)
            .map(|option| option.value.clone()).collect::<Vec<_>>();
        use_effect_with(enabled, move |enabled| dropdown.retain_enabled(enabled.clone()));
    }
    {
        let dropdown = dropdown.clone();
        let active_id = dropdown.active_id(options);
        use_effect_with((dropdown.expanded(), active_id), move |_| {
            dropdown.scroll_highlight_into_view();
        });
    }
    {
        let dropdown = dropdown.clone();
        use_effect_with((dropdown.expanded(), props.contents.clone()), move |(expanded, _)| {
            if *expanded {
                dropdown.refresh_position();
            }
        });
    }
    let on_toggle = {
        let dropdown = dropdown.clone();
        Callback::from(move |_: Event| dropdown.sync_toggle())
    };
    let active = dropdown.active(options);
    let render_option = |index: usize, option: &SelectOption| {
        let selected = props.selected.as_ref() == Some(&option.value);
        let highlighted = active == Some(&option.value);
        let on_select = {
            let value = option.value.clone();
            let commit = props.on_select.clone();
            let disabled = option.disabled;
            Callback::from(move |event: MouseEvent| {
                event.prevent_default();
                if !disabled {
                    commit.emit(value.clone());
                }
            })
        };
        html! {
            <ListOption key={option.value.to_string()} id={dropdown.option_id(index)} class=""
                kind={ListOptionKind::Block} {selected} {highlighted} disabled={option.disabled}
                preserve_focus=true {on_select} data={DataAttributes::default().with("data-value", option.value.clone())}>
                if let Some(icon) = option.icon {
                    <Icon
                        data={icon}
                        width="18px"
                        height="18px"
                        class="shrink-0 text-muted"
                    />
                }
                <span data-part="option-content">
                    <span data-part="option-label">{option.label.clone()}</span>
                    if let Some(description) = &option.description {
                        <span data-part="option-description">{description.clone()}</span>
                    }
                </span>
                if let Some(icon) = option.trailing_icon {
                    <Icon
                        data={icon}
                        width="18px"
                        height="18px"
                        class="shrink-0 text-muted"
                    />
                }
                if selected && props.indicator == SelectionIndicator::Checkmark {
                    <Icon
                        data={IconData::LUCIDE_CHECK}
                        width="18px"
                        height="18px"
                        class="shrink-0"
                    />
                }
            </ListOption>
        }
    };
    let mut offset = 0;
    let groups = options.chunk_by(|left, right| left.group == right.group).map(|group| {
        let start = offset;
        offset += group.len();
        let children = group.iter().enumerate().map(|(index, option)| render_option(start + index, option));
        if let Some(label) = &group[0].group {
            html! {
                <div
                    key={start.to_string()}
                    role="group"
                    aria-label={label.clone()}
                    data-part="option-group"
                    class="min-w-0"
                >
                    <div
                        aria-hidden="true"
                        data-part="group-label"
                        class="px-2 py-2 text-xs font-semibold text-muted"
                    >
                        {label.clone()}
                    </div>
                    {for children}
                </div>
            }
        } else {
            html! { <>{for children}</> }
        }
    }).collect::<Vec<_>>();
    html! {
        <div
            ref={dropdown.popup.clone()}
            id={dropdown.popup_id()}
            popover="auto"
            data-ui="dropdown-popup"
            data-part="popup"
            data-state={dropdown.state()}
            data-status={props.contents.status()}
            data-sizing={if props.indicator == SelectionIndicator::Highlight { "compact" } else { "standard" }}
            ontoggle={on_toggle}
        >
            <OptionList
                id={dropdown.list_id()}
                class=""
                kind={OptionListKind::Block}
                label={props.label.clone()}
                busy={matches!(&props.contents, DropdownContents::Pending(_))}
            >
                {for groups}
            </OptionList>
            {match &props.contents {
                DropdownContents::Pending(_) => html! {
                    <p
                        data-part="status"
                        role="status"
                    ><Spinner size={SpinnerSize::Small} /><span>{"Loading options…"}</span></p>
                },
                DropdownContents::Failed { message, .. } => html! {
                    <p
                        data-part="status"
                        role="status"
                    >{message.clone()}</p>
                },
                DropdownContents::Options(options) if options.is_empty() => html! {
                    <p
                        data-part="status"
                        role="status"
                    >{props.empty_text.clone()}</p>
                },
                DropdownContents::Options(_) => Html::default(),
            }}
        </div>
    }
}
