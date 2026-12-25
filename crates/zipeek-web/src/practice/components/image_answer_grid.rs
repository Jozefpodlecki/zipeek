use crate::settings::use_preferences_service;
use std::collections::BTreeSet;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use yew::prelude::*;
use zipeek_exercises::image_questions::VisualWord;

#[derive(Properties, PartialEq)]
pub struct ImageAnswerGridProps {
    pub words: Vec<VisualWord>,
    pub selected: BTreeSet<i32>,
    pub columns: u8,
    pub checked: bool,
    pub disabled: bool,
    pub on_toggle: Callback<i32>,
}

#[function_component(ImageAnswerGrid)]
pub fn image_answer_grid(props: &ImageAnswerGridProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let grid_classes = classes!(
        "grid",
        "gap-2",
        "w-full",
        match props.columns {
            2 => "grid-cols-2",
            3 => "grid-cols-3",
            _ => "grid-cols-4",
        },
    );
    let compact = props.columns == 4;
    html! {
        <div
            role="group"
            aria-label="Choose Chinese words matching the picture"
            data-image-answer-choices="true"
            class={grid_classes}
        >
            {for props.words.iter().map(|word| {
                let id = word.id;
                let chosen = props.selected.contains(&id);
                let on_toggle = props.on_toggle.clone();
                let on_choose = Callback::from(move |_: MouseEvent| on_toggle.emit(id));
                let choice_class = classes!(
                    "flex", "items-center", "justify-center", "min-w-0", "rounded-xl",
                    "border", "px-1", "py-2", "font-medium", "transition-colors",
                    "focus-visible:outline-2", "focus-visible:outline-offset-2", "focus-visible:outline-accent",
                    if compact { "min-h-12" } else { "min-h-14" },
                    if chosen { "border-brand-action bg-brand-action text-white" }
                    else { "border-line bg-surface text-ink hover:border-brand-action" },
                );
                html! {
                    <Button
                        key={id}
                        class={choice_class}
                        pressed={chosen.to_string()}
                        disabled={props.checked || props.disabled}
                        on_click={on_choose}
                        data={DataAttributes::default().with("data-image-answer-option", id.to_string())}
                    >
                        <span
                            lang="zh-Hans"
                            class={classes!("[overflow-wrap:anywhere]", "text-center", typography.tile())}
                        >{&word.hanzi}</span>
                    </Button>
                }
            })}
        </div>
    }
}
