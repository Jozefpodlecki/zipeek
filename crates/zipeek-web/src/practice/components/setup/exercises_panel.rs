use super::builder::eligible_exercise_ids;
use crate::app::exercise_is_selectable;
use yew::prelude::*;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;

use crate::practice::state::setup_flow::*;

use super::{
    builder::PracticeBuilder, exercise_settings::PracticeExerciseSettings,
    exercise_stage_tabs::PracticeExerciseStageTabs,
};

#[derive(Properties, PartialEq)]
pub struct PracticeExercisesPanelProps {
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

#[function_component(PracticeExercisesPanel)]
pub fn exercises_panel(props: &PracticeExercisesPanelProps) -> Html {
    let database = use_dictionary().database().expect("Ready dictionary required");
    let flow = &props.flow;
    let active_skill = use_state(|| None::<&'static str>);
    let on_select_skill = {
        let flow = flow.clone();
        let active_skill = active_skill.clone();
        Callback::from(move |skill| {
            active_skill.set(skill);
            flow.dispatch(PracticeSetupAction::SelectExerciseStage(
                ExerciseStage::Choose,
            ));
        })
    };
    let on_select_stage = {
        let flow = flow.clone();
        Callback::from(move |stage| {
            flow.dispatch(PracticeSetupAction::SelectExerciseStage(stage));
        })
    };
    let on_toggle = {
        let flow = flow.clone();
        let database = database.clone();
        Callback::from(move |id: &'static str| {
            let can_add = exercise_is_selectable(&database, id, flow.navigation.advanced);
            flow.dispatch(PracticeSetupAction::ToggleExercise { id, can_add });
        })
    };
    let on_bulk = {
        let database = database.clone();
        let flow = flow.clone();
        let active_skill = active_skill.clone();
        Callback::from(move |selected| {
            let ids = eligible_exercise_ids(&database, flow.navigation.advanced, *active_skill);
            flow.dispatch(PracticeSetupAction::SetExercises { ids, selected });
        })
    };
    let on_tab = {
        let flow = flow.clone();
        Callback::from(move |tab| {
            flow.dispatch(PracticeSetupAction::SelectTab(tab));
        })
    };
    let eligible = eligible_exercise_ids(&database, flow.navigation.advanced, *active_skill);
    let can_select_all = eligible.iter().any(|id| !flow.draft.has_exercise(id));
    let can_clear = eligible.iter().any(|id| flow.draft.has_exercise(id));
    html! {
        <div
            data-practice-step-panel="exercises"
            class="flex min-h-0 flex-col gap-3 md:h-0 md:flex-1 md:overflow-hidden"
        >
            <PracticeExerciseStageTabs
                selected={flow.navigation.exercise_stage}
                selected_skill={*active_skill}
                on_select_skill={on_select_skill}
                has_exercises={!flow.draft.exercise_ids.is_empty()}
                selected_count={flow.draft.exercise_ids.len()}
                total_count={eligible_exercise_ids(&database, flow.navigation.advanced, None).len()}
                on_select={on_select_stage}
                on_bulk={on_bulk}
                {can_select_all}
                {can_clear}
            />
            <div
                data-practice-exercise-scroll=""
                tabindex="0"
                role="region"
                aria-label="Exercise types and settings"
                class="min-h-0 pr-2 md:flex-1 md:overflow-y-auto md:overscroll-contain md:[scrollbar-gutter:stable]"
            >
                if flow.navigation.exercise_stage == ExerciseStage::Choose {
                    <PracticeBuilder
                        section={ExerciseStage::Choose}
                        draft={flow.draft.clone()}
                        advanced={flow.navigation.advanced}
                        active_skill={*active_skill}
                        active_tab={flow.navigation.active_tab}
                        on_toggle={on_toggle.clone()}
                        on_tab={on_tab.clone()}
                    />
                } else {
                    <div class="grid grid-cols-[minmax(0,1fr)] items-start gap-3 md:grid-cols-[minmax(12rem,15rem)_minmax(0,1fr)]">
                        <PracticeBuilder
                            section={ExerciseStage::Configure}
                            draft={flow.draft.clone()}
                            advanced={flow.navigation.advanced}
                            active_tab={flow.navigation.active_tab}
                            on_toggle={on_toggle}
                            on_tab={on_tab}
                        />
                        <div class="min-w-0"><PracticeExerciseSettings flow={flow.clone()} /></div>
                    </div>
                }
            </div>
        </div>
    }
}
