use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::navigation::Segment;

use crate::practice::state::setup_flow::ExerciseStage;

#[derive(Properties, PartialEq)]
pub struct PracticeExerciseStageTabsProps {
    pub selected: ExerciseStage,
    pub selected_skill: Option<&'static str>,
    pub on_select_skill: Callback<Option<&'static str>>,
    pub has_exercises: bool,
    pub selected_count: usize,
    pub total_count: usize,
    pub on_select: Callback<ExerciseStage>,
    pub on_bulk: Callback<bool>,
    pub can_select_all: bool,
    pub can_clear: bool,
}

#[function_component(PracticeExerciseStageTabs)]
pub fn exercise_stage_tabs(props: &PracticeExerciseStageTabsProps) -> Html {
    html! {
        <nav
            role="group"
            aria-label="Exercise setup"
            data-practice-exercise-stages=""
            class="practice-category-bar flex gap-1 rounded-xl border border-line bg-surface p-1"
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
                    <Segment
                        key={label}
                        selected={selected}
                        class={classes!("flex", "min-h-11", "shrink-0", "items-center", "justify-center", "gap-2", "rounded-lg", "px-3", "text-sm", "font-semibold", "transition-colors",
                            if selected {classes!("bg-brand-action", "text-white")} else {classes!("text-ui-secondary", "hover:bg-raised", "hover:text-ink")})}
                        on_select={on_select}
                        data={DataAttributes::default().with("data-practice-exercise-skill", skill.unwrap_or("all")).with("data-practice-exercise-stage", if skill.is_none() {Some("choose")} else {None})}
                    >
                        <span aria-hidden="true"><Icon data={icon} width="17px" height="17px" /></span>
                        <span class="practice-category-label">{label}</span>
                    </Segment>
                }
            })}
            <Button
                pressed={(props.selected == ExerciseStage::Configure).to_string()}
                disabled={!props.has_exercises}
                class={classes!("flex", "min-h-11", "shrink-0", "items-center", "justify-center", "gap-2", "rounded-lg", "px-3", "text-sm", "font-semibold", "transition-colors",
                    if props.selected == ExerciseStage::Configure {classes!("bg-brand-action", "text-white")} else {classes!("text-ui-secondary", "hover:bg-raised", "hover:text-ink")},
                    if !props.has_exercises {classes!("cursor-theme-disabled", "opacity-50")} else {classes!()})}
                on_click={{let on_select = props.on_select.clone(); Callback::from(move |_| on_select.emit(ExerciseStage::Configure))}}
                data={DataAttributes::default().with("data-practice-exercise-stage", "configure")}
            >
                <Icon
                    data={IconData::LUCIDE_SETTINGS}
                    width="17px"
                    height="17px"
                />
                <span class="practice-category-label">{"Configure"}</span>
            </Button>
            {if props.selected == ExerciseStage::Choose {
                html! { <div class="practice-category-actions ml-auto flex shrink-0 items-center gap-1">
                    <IconButton
                        class="inline-flex size-10 items-center justify-center rounded-lg text-ui-secondary hover:bg-raised hover:text-ink disabled:opacity-40"
                        title="Select all in this category"
                        label="Select all in this category"
                        disabled={!props.can_select_all}
                        on_click={{let on_bulk = props.on_bulk.clone(); Callback::from(move |_| on_bulk.emit(true))}}
                        icon={IconData::LUCIDE_CHECK_CIRCLE}
                        width="18px"
                        height="18px"
                    />
                    <IconButton
                        class="inline-flex size-10 items-center justify-center rounded-lg text-ui-secondary hover:bg-raised hover:text-ink disabled:opacity-40"
                        title="Clear selection in this category"
                        label="Clear selection in this category"
                        disabled={!props.can_clear}
                        on_click={{let on_bulk = props.on_bulk.clone(); Callback::from(move |_| on_bulk.emit(false))}}
                        icon={IconData::LUCIDE_X}
                        width="18px"
                        height="18px"
                    />
                </div> }
            } else { Html::default() }}
            <span
                class="practice-category-current hidden text-sm font-semibold"
                aria-hidden="true"
            >
                {if props.selected == ExerciseStage::Configure { "Configure" } else { match props.selected_skill {
                    Some("vocabulary") => "Vocabulary",
                    Some("characters") => "Characters",
                    Some("sentences") => "Sentences & grammar",
                    Some("reading") => "Reading",
                    Some("listening") => "Listening & speaking",
                    _ => "All exercises",
                } }}
            </span>
            <span
                data-practice-selected-count=""
                role="status"
                class={classes!("inline-flex", "min-h-11", "shrink-0", "items-center", "px-2", "text-sm", "font-semibold", "text-ink", (props.selected != ExerciseStage::Choose).then_some("ml-auto"))}
            >
                <span class="tabular-nums">{props.selected_count}</span>
                <span class="text-muted">{format!(" / {}", props.total_count)}</span>
            </span>
        </nav>
    }
}
