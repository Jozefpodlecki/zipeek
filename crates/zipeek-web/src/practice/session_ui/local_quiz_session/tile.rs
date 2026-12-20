use yew::prelude::*;
use yew_icons::{Icon, IconData};

const PAIR_COLOR_CLASSES: [&str; 7] = [
    "[--matching-pair-color:var(--categorical-1)]",
    "[--matching-pair-color:var(--categorical-2)]",
    "[--matching-pair-color:var(--categorical-3)]",
    "[--matching-pair-color:var(--categorical-4)]",
    "[--matching-pair-color:var(--categorical-5)]",
    "[--matching-pair-color:var(--categorical-6)]",
    "[--matching-pair-color:var(--categorical-7)]",
];

pub fn matching_tile_classes(
    matched: bool,
    incorrect: bool,
    selected: bool,
    pair_index: usize,
) -> Classes {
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
        "transition-[background-color,border-color,box-shadow,transform]",
        "duration-200",
        "ease-out",
        "motion-safe:enabled:active:scale-[0.97]",
        "motion-reduce:transition-none",
        "focus-visible:outline",
        "focus-visible:outline-2",
        "focus-visible:outline-offset-2",
        "focus-visible:outline-accent",
        if matched {
            classes!(
                "bg-pair-surface",
                "border-pair-border",
                "text-ink",
                "opacity-100",
                "cursor-theme-default",
                PAIR_COLOR_CLASSES[pair_index % PAIR_COLOR_CLASSES.len()]
            )
        } else if incorrect {
            classes!(
                "matching-tile--incorrect",
                "motion-safe:animate-match-shake"
            )
        } else if selected {
            classes!(
                "matching-tile--selected",
                "border-brand-action",
                "bg-accent-soft",
                "text-ink",
                "ring-1",
                "ring-brand-action"
            )
        } else {
            classes!(
                "border-line",
                "bg-raised",
                "text-ink",
                "hover:border-brand-action",
                "hover:bg-accent-soft"
            )
        }
    )
}

pub fn matching_tile_indicator(matched: bool, selected: bool, incorrect: bool) -> Html {
    let (icon, label, color) = if matched {
        return html! { <span class="sr-only">{"Matched"}</span> };
    } else if incorrect {
        (
            IconData::LUCIDE_X,
            "Incorrect match",
            "matching-tile__incorrect-icon",
        )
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
