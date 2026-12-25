use crate::attributes::DataAttributes;
use crate::button::ButtonVariant;
use std::sync::atomic::{AtomicUsize, Ordering};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

static NEXT_INFO_ID: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum InfoPopoverDensity {
    #[default]
    Standard,
    Compact,
}

#[derive(Properties, PartialEq)]
pub struct InfoPopoverProps {
    pub title: AttrValue,
    pub label: AttrValue,
    pub children: Children,
    #[prop_or_default]
    pub density: InfoPopoverDensity,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(InfoPopover)]
pub fn info_popover(props: &InfoPopoverProps) -> Html {
    let id = use_state(|| {
        format!("zipeek-info-{}", NEXT_INFO_ID.fetch_add(1, Ordering::Relaxed))
    });
    let title_id = format!("{}-title", *id);
    let trigger_class = classes!(ButtonVariant::RaisedIcon.class(), "max-lg:size-12");
    let (density, padding, header_spacing, content_spacing, close_size) = match props.density {
        InfoPopoverDensity::Standard => (
            "standard", "p-4", classes!("mb-3", "gap-3", "pb-2"), "space-y-3", "size-10",
        ),
        InfoPopoverDensity::Compact => (
            "compact", "p-3", classes!("mb-2", "gap-2", "pb-1", "sticky", "top-0", "z-10", "bg-surface"),
            "space-y-2", "size-9",
        ),
    };
    let close_class = classes!(
        "grid", close_size, "shrink-0", "place-items-center", "rounded-lg",
        "hover:bg-raised", "focus-visible:outline-2", "focus-visible:outline-accent",
        "max-lg:size-12",
    );
    let body_class = classes!(
        "overflow-y-auto", "overscroll-contain", "rounded-xl", "border", "border-line",
        "bg-surface", "text-ink", "shadow-xl", padding,
        (props.density == InfoPopoverDensity::Compact).then_some("scroll-pt-16"),
    );
    let header_class = classes!(
        "flex", "min-w-0", "items-center", "justify-between", "border-b", "border-line",
        header_spacing,
    );
    let body = props.data.apply(html! {
        <div
            id={(*id).clone()}
            popover="auto"
            role="dialog"
            aria-labelledby={title_id.clone()}
            data-ui="info-popover"
            data-density={density}
            class={body_class}
        >
            <header class={header_class}>
                <h3
                    id={title_id}
                    class="min-w-0 break-words font-semibold"
                >
                    {props.title.clone()}
                </h3>
                <button
                    type="button"
                    data-part="close"
                    popovertarget={(*id).clone()}
                    popovertargetaction="hide"
                    aria-label="Close information"
                    title="Close information"
                    autofocus={true}
                    class={close_class}
                >
                    <Icon
                        data={IconData::LUCIDE_X}
                        width="18px"
                        height="18px"
                    />
                </button>
            </header>
            <div class={classes!("min-w-0", content_spacing)}>
                {for props.children.iter()}
            </div>
        </div>
    });
    html! {
        <>
            <button
                type="button"
                data-ui="info-button"
                popovertarget={(*id).clone()}
                aria-haspopup="dialog"
                aria-controls={(*id).clone()}
                aria-label={props.label.clone()}
                title={props.label.clone()}
                class={trigger_class}
            >
                <Icon
                    data={IconData::LUCIDE_INFO}
                    width="18px"
                    height="18px"
                />
            </button>
            {body}
        </>
    }
}
