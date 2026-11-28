use yew::prelude::*;
use yew_icons::{Icon, IconData};

pub(super) fn matching_tile_classes(matched: bool, incorrect: bool, selected: bool) -> Classes {
    classes!(
        "relative",
        "flex",
        "min-h-20",
        "min-w-0",
        "w-full",
        "flex-col",
        "items-center",
        "justify-center",
        "rounded-xl",
        "border",
        "px-7",
        "py-3",
        "text-center",
        "font-medium",
        "break-words",
        "transition-colors",
        "duration-150",
        "motion-reduce:transition-none",
        "focus-visible:outline",
        "focus-visible:outline-2",
        "focus-visible:outline-offset-2",
        "focus-visible:outline-accent",
        if matched {
            "border-line/50 bg-raised/30 text-muted cursor-default"
        } else if incorrect {
            "border-rose-500 bg-rose-500/10 text-ink motion-safe:animate-match-shake"
        } else if selected {
            "border-brand-action bg-accent-soft text-ink ring-1 ring-brand-action"
        } else {
            "border-line bg-raised text-ink hover:border-brand-action hover:bg-accent-soft"
        }
    )
}

pub(super) fn matching_tile_indicator(matched: bool, selected: bool, incorrect: bool) -> Html {
    let (icon, label, color) = if matched {
        return html! { <span class="sr-only">{"Matched"}</span> };
    } else if incorrect {
        (IconData::LUCIDE_X, "Incorrect match", "text-rose-500")
    } else if selected {
        (IconData::LUCIDE_CIRCLE_DOT, "Selected", "text-brand-action")
    } else {
        return Html::default();
    };
    html! {
        <span class={classes!("absolute", "right-2", "top-2", color)}>
            <Icon data={icon} width="16" height="16" />
            <span class="sr-only">{label}</span>
        </span>
    }
}
