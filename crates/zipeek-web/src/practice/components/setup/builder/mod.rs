use crate::practice::components::descriptor::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::navigation::TabButton;
mod exercise_selector;
use self::exercise_selector::ExerciseSelector;
pub(super) use self::exercise_selector::eligible_exercise_ids;
use crate::practice::state::setup_flow::ExerciseStage;
use yew::prelude::*;
use zipeek_exercises::practice_draft::PracticeDraft;
use zipeek_ui::config::CONFIG_NAV_ITEM_CLASS;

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
        return html! {
            <nav
                class="min-w-0 max-h-56 overflow-y-auto rounded-xl border border-line bg-surface p-2 md:max-h-none text-sm"
                data-component="practice-builder"
                aria-label="Exercise settings"
            >
                <div
                    role="tablist"
                    aria-orientation="vertical"
                    aria-label="Exercise settings"
                    data-practice-config-tabs=""
                    class="space-y-2"
                >
                    {for ExerciseCategory::ALL.into_iter().filter(|category| EXERCISES.iter().any(|entry| entry.category == *category && props.draft.has_exercise(entry.id))).map(|category| html! {
                        <div class="space-y-1">
                            <h3 class="px-2 text-xs font-semibold text-muted">
                                {category.title()}
                            </h3>
                            {for EXERCISES.iter().filter(|entry| entry.category == category && props.draft.has_exercise(entry.id)).map(|entry| {
                                let tab = entry.tab; let selected = props.active_tab == tab;
                                let on_tab = props.on_tab.clone(); let onclick = Callback::from(move |()| on_tab.emit(tab));
                                html! { <TabButton key={tab} id={format!("practice-config-{tab}")} controls="practice-config-panel" selected={selected} class={CONFIG_NAV_ITEM_CLASS} on_select={onclick} data={DataAttributes::default().with("data-practice-config-tab", tab)}>
                                    <Icon
                                        data={entry.icon}
                                        width="16px"
                                        height="16px"
                                    />
                                    <span>
                                        {entry.title}
                                    </span>
                                </TabButton> }
                            })}
                        </div>
                    })}
                    if cfg!(debug_assertions) && props.draft.has_exercise("test-exercise") {
                        <TabButton
                            id="practice-config-test-exercise"
                            controls="practice-config-panel"
                            selected={props.active_tab == "test-exercise"}
                            class={CONFIG_NAV_ITEM_CLASS}
                            on_select={props.on_tab.reform(|()| "test-exercise")}
                            data={DataAttributes::default().with("data-practice-config-tab", "test-exercise")}
                        >
                            <Icon
                                data={IconData::LUCIDE_SETTINGS}
                                width="16px"
                                height="16px"
                            />
                            {"Test Exercise"}
                        </TabButton>
                    }
                </div>
            </nav>
        };
    }

    Html::default()
}
