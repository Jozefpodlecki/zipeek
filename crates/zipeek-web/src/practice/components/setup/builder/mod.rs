mod exercise_selector;
use self::exercise_selector::ExerciseSelector;
pub(super) use self::exercise_selector::eligible_exercise_ids;
use crate::practice::state::setup_flow::ExerciseStage;
use yew::prelude::*;
use zipeek_ui::config::CONFIG_NAV_ITEM_CLASS;
use zipeek_exercises::practice_draft::PracticeDraft;

#[derive(Properties, PartialEq)]
pub struct PracticeBuilderProps {
    pub draft: PracticeDraft,
    pub active_tab: &'static str,
    pub advanced: bool,
    #[prop_or_default]
    pub active_skill: Option<&'static str>,
    pub on_toggle: Callback<&'static str>,
    pub on_tab: Callback<&'static str>,
    pub section: ExerciseStage,
}

#[function_component(PracticeBuilder)]
pub fn builder(props: &PracticeBuilderProps) -> Html {
    if props.section == ExerciseStage::Choose {
        return html! { <ExerciseSelector
            draft={props.draft.clone()}
            advanced={props.advanced}
            active_skill={props.active_skill}
            on_toggle={props.on_toggle.clone()}
        /> };
    }

    if props.section == ExerciseStage::Configure {
        use crate::practice::components::descriptor::EXERCISES;
        use crate::practice::components::descriptor::ExerciseCategory;
        use yew_icons::{Icon, IconData};
        return html! {
            <nav class="min-w-0 max-h-56 overflow-y-auto rounded-xl border border-line bg-surface p-2 md:max-h-none text-sm" data-component="practice-builder" aria-label="Exercise settings">
                <div role="tablist" aria-label="Exercise settings" data-practice-config-tabs="" class="space-y-2">
                    {for ExerciseCategory::ALL.into_iter().filter(|category| EXERCISES.iter().any(|entry| entry.category == *category && props.draft.has_exercise(entry.id))).map(|category| html! {
                        <div class="space-y-1">
                            <h3 class="px-2 text-xs font-semibold text-muted">{category.title()}</h3>
                            {for EXERCISES.iter().filter(|entry| entry.category == category && props.draft.has_exercise(entry.id)).map(|entry| {
                                let tab = entry.tab; let selected = props.active_tab == tab;
                                let on_tab = props.on_tab.clone(); let onclick = Callback::from(move |_: MouseEvent| on_tab.emit(tab));
                                html! { <button key={tab} type="button" role="tab" aria-selected={selected.to_string()} data-practice-config-tab={tab}
                                    class={CONFIG_NAV_ITEM_CLASS} {onclick}>
                                    <Icon data={entry.icon} width="16px" height="16px" /> <span>{entry.title}</span>
                                </button> }
                            })}
                        </div>
                    })}
                    if cfg!(debug_assertions) && props.draft.has_exercise("test-exercise") {
                        <button type="button" role="tab" aria-selected={(props.active_tab == "test-exercise").to_string()} data-practice-config-tab="test-exercise" class={CONFIG_NAV_ITEM_CLASS} onclick={props.on_tab.reform(|_: MouseEvent| "test-exercise")}><Icon data={IconData::LUCIDE_SETTINGS} width="16px" height="16px" />{"Test Exercise"}</button>
                    }
                </div>
            </nav>
        };
    }

    Html::default()
}
