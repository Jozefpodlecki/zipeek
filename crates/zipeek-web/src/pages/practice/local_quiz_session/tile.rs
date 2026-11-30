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
            classes!("matching-tile--matched")
        } else if incorrect {
            classes!("matching-tile--incorrect", "motion-safe:animate-match-shake")
        } else if selected {
            classes!("border-brand-action", "bg-accent-soft", "text-ink", "ring-1", "ring-brand-action")
        } else {
            classes!("border-line", "bg-raised", "text-ink", "hover:border-brand-action", "hover:bg-accent-soft")
        }
    )
}

pub(super) fn matching_tile_indicator(matched: bool, selected: bool, incorrect: bool) -> Html {
    let (icon, label, color) = if matched {
        return html! { <span class="sr-only">{"Matched"}</span> };
    } else if incorrect {
        (IconData::LUCIDE_X, "Incorrect match", "matching-tile__incorrect-icon")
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

#[cfg(test)]
mod tests {
    use super::matching_tile_classes;

    #[test]
    fn matching_feedback_uses_semantic_theme_classes() {
        assert!(matching_tile_classes(true, false, false).to_string().contains("matching-tile--matched"));
        assert!(matching_tile_classes(false, true, false).to_string().contains("matching-tile--incorrect"));
        assert!(!matching_tile_classes(false, false, true).to_string().contains("matching-tile--incorrect"));
    }
}
