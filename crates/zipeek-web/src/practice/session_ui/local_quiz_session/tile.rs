use yew::prelude::*;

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
        "min-h-20",
        "min-w-0",
        "w-full",
        "text-center",
        "font-medium",
        "break-words",
        "transition-colors",
        "duration-200",
        "ease-out",
        "motion-reduce:transition-none",
        "focus-visible:outline",
        "focus-visible:outline-2",
        "focus-visible:outline-offset-2",
        "focus-visible:outline-accent",
        if matched {
            classes!(
                "bg-pair-surface",
                "text-ui-tertiary",
                "[&_.text-muted]:text-ui-tertiary",
                "cursor-theme-default",
                PAIR_COLOR_CLASSES[pair_index % PAIR_COLOR_CLASSES.len()]
            )
        } else if incorrect {
            classes!("matching-tile--incorrect")
        } else if selected {
            classes!(
                "bg-accent-soft",
                "text-ink",
            )
        } else {
            classes!(
                "bg-raised",
                "text-ink",
                "hover:bg-accent-soft"
            )
        }
    )
}

pub fn matching_tile_indicator(matched: bool, selected: bool, incorrect: bool) -> Html {
    let label = if matched {
        "Matched"
    } else if incorrect {
        "Incorrect match"
    } else if selected {
        "Selected"
    } else {
        return Html::default();
    };
    html! { <span class="sr-only">{label}</span> }
}
