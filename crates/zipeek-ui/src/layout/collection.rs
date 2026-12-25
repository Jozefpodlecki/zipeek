use crate::attributes::DataAttributes;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum CollectionWorkspaceMode {
    #[default]
    Both,
    Sidebar,
    Content,
}

impl CollectionWorkspaceMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Both => "both",
            Self::Sidebar => "sidebar",
            Self::Content => "content",
        }
    }

    pub const fn shows_sidebar(self) -> bool {
        matches!(self, Self::Both | Self::Sidebar)
    }

    pub const fn shows_content(self) -> bool {
        matches!(self, Self::Both | Self::Content)
    }
}

#[derive(Properties, PartialEq)]
pub struct CollectionWorkspaceProps {
    pub sidebar: Html,
    pub content: Html,
    #[prop_or_default]
    pub mode: CollectionWorkspaceMode,
}

#[function_component(CollectionWorkspace)]
pub fn collection_workspace(props: &CollectionWorkspaceProps) -> Html {
    html! {
        <div
            data-ui="collection-workspace"
            data-mode={props.mode.as_str()}
            class="grid min-w-0 items-start gap-4 lg:data-[mode=both]:grid-cols-[minmax(15rem,19rem)_minmax(0,1fr)]"
        >
            if props.mode.shows_sidebar() {
                <aside class="min-w-0 rounded-xl border border-line bg-surface p-3">
                    {props.sidebar.clone()}
                </aside>
            }
            if props.mode.shows_content() {
                <div class="min-w-0">{props.content.clone()}</div>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct CollectionListRowProps {
    pub title: AttrValue,
    pub detail: AttrValue,
    pub icon: IconData,
    pub selected: bool,
    pub on_select: Callback<MouseEvent>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub tooltip: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(CollectionListRow)]
pub fn collection_list_row(props: &CollectionListRowProps) -> Html {
    props.data.apply(html! {
        <button
            type="button"
            class={classes!("flex", "w-full", "max-lg:min-h-12", "items-center", "gap-2", "rounded-lg", "px-3", "py-2", "text-left", "hover:bg-raised", "focus-visible:ring-2", "focus-visible:ring-accent", "disabled:opacity-50", if props.selected { "bg-accent-soft" } else { "" })}
            onclick={props.on_select.clone()}
            disabled={props.disabled}
            aria-current={props.selected.then_some("true")}
            title={props.tooltip.clone()}
        >
            <Icon
                data={props.icon}
                width="18px"
                height="18px"
            />
            <span class="min-w-0 flex-1 break-words text-sm">{&props.title}</span>
            <span class="shrink-0 text-xs text-muted tabular-nums">{&props.detail}</span>
        </button>
    })
}
