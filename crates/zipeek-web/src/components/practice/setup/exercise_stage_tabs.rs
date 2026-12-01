use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::reducers::practice_setup_flow::ExerciseStage;

#[derive(Properties, PartialEq)]
pub(crate) struct PracticeExerciseStageTabsProps {
    pub selected: ExerciseStage,
    pub selected_skill: Option<&'static str>,
    pub on_select_skill: Callback<Option<&'static str>>,
    pub has_exercises: bool,
    pub selected_count: usize,
    pub on_select: Callback<ExerciseStage>,
}

#[function_component(PracticeExerciseStageTabs)]
pub(crate) fn exercise_stage_tabs(props: &PracticeExerciseStageTabsProps) -> Html {
    html! {
        <nav
            role="group"
            aria-label="Exercise setup"
            data-practice-exercise-stages=""
            class="flex gap-1 overflow-x-auto rounded-xl border border-line bg-surface p-1"
        >
            {for [
                (None, "All", IconData::LUCIDE_LAYOUT_GRID),
                (Some("vocabulary"), "Vocabulary", IconData::LUCIDE_GRADUATION_CAP),
                (Some("characters"), "Characters", IconData::LUCIDE_PENCIL),
                (Some("sentences"), "Sentences & grammar", IconData::LUCIDE_LANGUAGES),
                (Some("reading"), "Reading", IconData::LUCIDE_BOOK_OPEN),
                (Some("listening"), "Listening & speaking", IconData::LUCIDE_HEADPHONES),
            ].into_iter().map(|(skill, label, icon)| {
                let selected = props.selected == ExerciseStage::Choose && props.selected_skill == skill;
                let on_skill = props.on_select_skill.clone();
                let on_select = Callback::from(move |_| on_skill.emit(skill));
                html! {
                    <button type="button" key={label}
                        data-practice-exercise-skill={skill.unwrap_or("all")}
                        data-practice-exercise-stage={if skill.is_none() {Some("choose")} else {None}}
                        aria-pressed={selected.to_string()}
                        class={classes!("flex", "min-h-11", "shrink-0", "items-center", "justify-center", "gap-2", "rounded-lg", "px-3", "text-sm", "font-semibold", "transition-colors",
                            if selected {classes!("bg-brand-action", "text-white")} else {classes!("text-ui-secondary", "hover:bg-raised", "hover:text-ink")})}
                        onclick={on_select}>
                        <Icon data={icon} width="17px" height="17px" />
                        {label}
                    </button>
                }
            })}
            <button type="button" data-practice-exercise-stage="configure"
                aria-pressed={(props.selected == ExerciseStage::Configure).to_string()}
                disabled={!props.has_exercises}
                class={classes!("flex", "min-h-11", "shrink-0", "items-center", "justify-center", "gap-2", "rounded-lg", "px-3", "text-sm", "font-semibold", "transition-colors",
                    if props.selected == ExerciseStage::Configure {classes!("bg-brand-action", "text-white")} else {classes!("text-ui-secondary", "hover:bg-raised", "hover:text-ink")},
                    if !props.has_exercises {classes!("cursor-not-allowed", "opacity-50")} else {classes!()})}
                onclick={{let on_select = props.on_select.clone(); Callback::from(move |_| on_select.emit(ExerciseStage::Configure))}}>
                <Icon data={IconData::LUCIDE_SETTINGS} width="17px" height="17px" />
                {"Configure"}
            </button>
            <span
                data-practice-selected-count=""
                role="status"
                class="ml-auto inline-flex min-h-11 items-center rounded-lg border border-brand-action/60 bg-brand-action/10 px-4 text-sm font-semibold text-ink"
            >
                <span aria-hidden="true" class="size-2.5 rounded-full bg-brand-action" />
                <span class="ml-2 tabular-nums">{props.selected_count}</span>
                <span class="ml-1 text-ui-secondary">{"selected"}</span>
            </span>
        </nav>
    }
}
