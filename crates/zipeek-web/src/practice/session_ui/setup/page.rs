use super::launch::use_launch;
use crate::platform::ai::use_ai_runtime;
use crate::platform::browser::use_browser_window;
use crate::platform::service_hooks::use_native_image;
use crate::practice::session_controller::SessionLaunchSpec;
use crate::settings::use_preferences_service;
use crate::statistics::{AnalysisState, use_pedagogy_analysis};
use crate::word_sets::use_word_sets;
use zipeek_application::practice::session::PracticeSessionId;
use zipeek_exercises::local_quiz::needs_waveform;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use super::ai_readiness::use_ai_readiness;
use super::image_readiness::use_image_readiness;
use super::profiles::use_profile_controls;
use super::sentence_sources::use_sentence_sources;
use super::speech_readiness::start_gate_message;
use super::speech_readiness::use_speech_readiness;
use super::validation::evaluate;
use crate::practice::components::setup::sentence_source::PracticeSentenceSource;
use zipeek_exercises::material::SentenceSource;

use zipeek_exercises::material::MaterialPlan;

use zipeek_exercises::practice_draft::HskBand;

use super::{recovery_controller::RecoveryController, route_source};
use crate::app::AnimationHandle;
use crate::app::Route;
use crate::app::StageAnimation;
use crate::app::StageAnimator;
use crate::app::use_query_params;
use crate::platform::performance_clock::use_performance_clock;
use crate::word_sets;

use yew::prelude::*;
use zipeek_core::{HskLevel, HskSystem};
use zipeek_exercises::practice_draft::{SessionLength, VocabularySource};

use crate::app::use_required_navigator;
use crate::platform::service_hooks::use_ai_service;
use crate::platform::service_management::ServiceAvailability;
use crate::practice::components::setup::exercises_panel::PracticeExercisesPanel;
use crate::practice::components::setup::flow_navigation::PracticeFlowNavigation;
use crate::practice::components::setup::flow_navigation::PracticeStartButton;
use crate::practice::components::setup::flow_navigation::PracticeStep;
use crate::practice::components::setup::panels::PracticeVocabularyPanel;
use crate::practice::components::setup::path_selector::PracticePathSelector;
use crate::practice::components::setup::summary::LaunchProps;
use crate::practice::components::setup::summary::ModeProps;
use crate::practice::components::setup::summary::PracticeSetupSummary;
use crate::practice::components::setup::summary::ProfileProps;
use crate::practice::components::setup::summary::ReviewProps;
use crate::practice::session_hooks::use_practice_session_inventory;
use crate::practice::session_hooks::use_practice_session_store;
use crate::practice::state::setup::SetupAction;
use crate::practice::state::setup::SetupState;
use crate::practice::state::setup_flow::PracticeSetupAction;
use crate::profile::SavedExclusions;
use crate::profile::use_saved_exclusions;

#[function_component(PracticeSetup)]
pub fn practice_setup() -> Html {
    let state = use_reducer_eq(SetupState::default);
    let launch_region = use_node_ref();
    let launch_animation = use_mut_ref(|| None::<AnimationHandle>);
    let clock = use_performance_clock();
    let cap_ai = use_ai_runtime();
    let cap_native_image = use_native_image();
    let cap_preferences = use_preferences_service();
    let cap_window = use_browser_window();
    let store = use_practice_session_store();
    let session_inventory = use_practice_session_inventory();
    let saved = use_saved_exclusions();
    let analysis = use_pedagogy_analysis();
    let review_count = match (&analysis.state, &saved.status) {
        (AnalysisState::Ready(result), SavedExclusions::Ready(excluded)) => Some(
            result
                .review_word_ids()
                .filter(|id| !excluded.contains(id))
                .count(),
        ),
        _ => None,
    };
    let navigator = use_required_navigator();
    let word_sets = use_word_sets();
    let personal_sets = word_sets.snapshot();
    let params = use_query_params();
    let preselected_source = route_source::preselected_source(Some(&params));
    let flow = {
        let hsk_defaults = cap_preferences.read().hsk_defaults;
        use_reducer(move || route_source::initial_practice_flow(preselected_source, hsk_defaults))
    };
    let profiles = use_profile_controls(flow.clone());
    let draft = &flow.draft;
    let sentence_sources = use_sentence_sources(draft.accepts_saved_sentences());
    let sentence_ready = !draft.uses_saved_sentences()
        || sentence_sources
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .is_some_and(|sources| sources.available(&draft.sentence_source));
    let on_sentence_source = {
        let flow = flow.clone();
        Callback::from(move |source: SentenceSource| {
            flow.dispatch(PracticeSetupAction::SetSentenceSource(source));
        })
    };
    let on_path = {
        let flow = flow.clone();
        Callback::from(move |advanced: bool| {
            flow.dispatch(PracticeSetupAction::SelectPath(advanced));
        })
    };
    let on_select_step = {
        let flow = flow.clone();
        Callback::from(move |step: PracticeStep| {
            flow.dispatch(PracticeSetupAction::SelectStep(step));
        })
    };
    let on_back = {
        let flow = flow.clone();
        Callback::from(move |(): ()| {
            flow.dispatch(PracticeSetupAction::Back);
        })
    };
    let on_continue = {
        let flow = flow.clone();
        Callback::from(move |(): ()| {
            flow.dispatch(PracticeSetupAction::Continue);
        })
    };
    {
        let dispatch = state.dispatcher();
        use_effect_with(draft.vocabulary.clone(), move |source| {
            if let VocabularySource::Dictionary(filters) = source {
                if let Some(band) = filters.hsk.iter().next() {
                    let level = HskSystem::from_number(band.system).and_then(|system| {
                        HskLevel::try_from((system, i32::from(band.level))).ok()
                    });
                    if let Some(level) = level {
                        dispatch.dispatch(SetupAction::SelectHsk(level));
                    }
                }
            }
        });
    }
    let on_vocabulary = {
        let flow = flow.clone();
        Callback::from(move |source: VocabularySource| {
            flow.dispatch(PracticeSetupAction::SetVocabulary(source));
        })
    };
    let on_toggle_hsk_band = {
        let flow = flow.clone();
        Callback::from(move |band: HskBand| {
            flow.dispatch(PracticeSetupAction::ToggleHskBand(band));
        })
    };
    let on_select_hsk_standard = {
        let flow = flow.clone();
        Callback::from(move |system: u8| {
            flow.dispatch(PracticeSetupAction::SelectHskStandard(system));
        })
    };
    let selected_variants = draft.active_formats();
    let (image_readiness, on_retry_image) = use_image_readiness(
        draft.has_exercise("image-vocabulary")
            || selected_variants
                .iter()
                .any(|variant| variant.needs_image()),
        cap_preferences.image_server_url(),
        cap_native_image.clone(),
    );
    let needs_ai = MaterialPlan::from_draft(draft).is_ok_and(|plan| plan.requires_text_ai());
    let ai_handle = use_ai_service(needs_ai && cap_ai.enabled());
    let ai_readiness = use_ai_readiness(needs_ai, ai_handle, cap_ai.clone());
    let needs_tts = needs_waveform(selected_variants.iter().copied());
    let speech_readiness = use_speech_readiness(needs_tts);
    let speech_status = &speech_readiness.status;
    let local_available = speech_readiness.local_available;
    let personal_reference = match &draft.vocabulary {
        VocabularySource::PersonalSet { reference } => reference.as_str(),
        VocabularySource::Dictionary(_)
        | VocabularySource::RecallReview
        | VocabularySource::AcquiredSet(_) => "",
    };
    let snapshot_error = match personal_sets {
        Ok(sets) => word_sets::practice_snapshot(sets, personal_reference).err(),
        Err(error) if !personal_reference.is_empty() => {
            Some(format!("Word Sets unavailable: {error}"))
        }
        Err(_) => None,
    };
    let session_inventory_result = session_inventory.result.as_ref();
    let session_creation_blocked = match session_inventory_result {
        Ok(inventory) => inventory.blocks_new_session(),
        Err(_) => true,
    };
    let eligibility = evaluate(
        draft,
        &image_readiness,
        personal_sets,
        matches!(saved.status, SavedExclusions::Ready(_)),
        snapshot_error.is_none(),
        review_count,
        session_creation_blocked,
        &ai_readiness,
        sentence_ready,
    );
    let speech_ready = !needs_tts || matches!(&**speech_status, Some(Ok(())));
    let can_start = eligibility.can_start && speech_ready;
    let start_gate_message = start_gate_message(
        eligibility.can_start,
        &eligibility.message,
        needs_tts,
        &**speech_status,
    );
    let on_retry_speech = speech_readiness.on_retry.clone();
    let on_session_ready = {
        let navigator = navigator.clone();
        let region = launch_region.clone();
        let animation = launch_animation.clone();
        let window = cap_window.clone();
        Callback::from(move |id: PracticeSessionId| {
            let navigator = navigator.clone();
            let animator = StageAnimator::new(clock.clone(), region.clone(), window.clone());
            let handle = animator.play(
                StageAnimation::Exit,
                0.18,
                None,
                Some(Box::new(move || {
                    navigator.push(&Route::LocalPracticeSession { id: id.into() })
                })),
            );
            *animation.borrow_mut() = Some(handle);
        })
    };
    let launch = use_launch(on_session_ready);
    let launching = launch.busy();
    let debug_load_ms = flow.test_duration_ms();
    let matching_tolerance = cap_preferences.matching_mistake_tolerance();
    {
        let launch = launch.clone();
        use_effect_with(
            (
                (*draft).clone(),
                flow.exercise_options,
                debug_load_ms,
                matching_tolerance,
            ),
            move |_| launch.clear_failure(),
        );
    }
    let on_start_any = {
        let launch = launch.clone();
        let draft = (*draft).clone();
        let personal_sets = (*personal_sets).clone();
        let exercise_options = flow.exercise_options;
        Callback::from(move |_: MouseEvent| {
            if can_start && !launch.busy() {
                launch.start(SessionLaunchSpec::new(
                    draft.clone(),
                    &personal_sets,
                    exercise_options,
                    matching_tolerance,
                    debug_load_ms,
                ));
            }
        })
    };

    let on_edit_exercises = {
        let flow = flow.clone();
        Callback::from(move |_: MouseEvent| {
            flow.dispatch(PracticeSetupAction::SelectStep(PracticeStep::Exercises));
        })
    };
    let on_length = {
        let flow = flow.clone();
        Callback::from(move |length: SessionLength| {
            flow.dispatch(PracticeSetupAction::SetLength(length));
        })
    };
    let active_panel = match flow.navigation.step {
        PracticeStep::Path => html! {
            <PracticePathSelector
                advanced={flow.navigation.advanced}
                on_select={on_path.clone()}
                profiles={profiles.state.profiles.clone()}
                pending_delete={profiles.state.pending_delete.clone()}
                on_load_profile={profiles.on_load.clone()}
                on_request_delete={profiles.on_request_delete.clone()}
                on_confirm_delete={profiles.on_confirm_delete.clone()}
                on_cancel_delete={profiles.on_cancel_delete.clone()}
            />
        },
        PracticeStep::Exercises => html! {
            <PracticeExercisesPanel flow={flow.clone()} />
        },
        PracticeStep::Vocabulary => html! {
            <div class="space-y-3" data-practice-step-panel={(!draft.requires_vocabulary()).then_some("vocabulary")}>
                if draft.accepts_saved_sentences() {
                    <PracticeSentenceSource
                        source={draft.sentence_source.clone()}
                        sets={sentence_sources.as_ref().and_then(|result| result.as_ref().ok()).map(|sources| sources.sets.clone()).unwrap_or_default()}
                        has_saved={sentence_sources.as_ref().and_then(|result| result.as_ref().ok()).is_some_and(|sources| sources.has_saved)}
                        loading={sentence_sources.is_none()}
                        error={sentence_sources.as_ref().and_then(|result| result.as_ref().err()).cloned()}
                        on_change={on_sentence_source.clone()}
                    />
                }
                if draft.requires_vocabulary() {
            <PracticeVocabularyPanel
                source={draft.vocabulary.clone()}
                hsk_standard={flow.hsk_standard}
                review_count={review_count}
                personal_sets={(*personal_sets).clone()}
                on_change={on_vocabulary.clone()}
                on_toggle_hsk_band={on_toggle_hsk_band.clone()}
                on_select_hsk_standard={on_select_hsk_standard.clone()}
            />
                }
            </div>
        },
        PracticeStep::Summary => html! {
            <PracticeSetupSummary
                launch={LaunchProps {
                    can_start,
                    start_error: launch.error(),
                    gate_message: start_gate_message.clone(),
                    missing_service: eligibility.missing_service,
                    on_retry_image: on_retry_image.clone(),
                    image_checking: image_readiness == ServiceAvailability::Checking,
                }}
                review={ReviewProps {
                    draft: (*draft).clone(),
                    variants: selected_variants.clone(),
                    matching_pairs: flow.exercise_options.matching_pairs,
                    selection_counts: flow.exercise_options.selection_counts,
                    sentence_source_label: match &draft.sentence_source {
                        SentenceSource::PersonalSet(id) => sentence_sources.as_ref()
                            .and_then(|result| result.as_ref().ok())
                            .and_then(|sources| sources.sets.iter().find(|set| set.id == id.as_str()))
                            .map(|set| set.name.clone()),
                        _ => None,
                    },
                    on_edit_exercises: on_edit_exercises.clone(),
                }}
                mode={ModeProps {
                    draft: (*draft).clone(),
                    on_length: on_length.clone(),
                }}
                profile={ProfileProps {
                    draft: (*draft).clone(),
                    profile_name: profiles.state.name.clone(),
                    profile_error: profiles.state.error.clone(),
                    profile_saved_notice: profiles.state.saved_notice.clone(),
                    loaded_profile: profiles.state.loaded.clone(),
                    profile_advanced: flow.navigation.advanced,
                    profile_options: flow.exercise_options,
                    on_profile_name: profiles.on_name_change.clone(),
                    on_save_profile: profiles.on_save.clone(),
                }}
            />
        },
    };

    if session_creation_blocked && !launching {
        return html! {
            <RecoveryController
                inventory={session_inventory.result.clone()}
                store={store}
                on_refresh={session_inventory.refresh.clone()}
            />
        };
    }

    html! {
        <section
            ref={launch_region}
            data-stage-motion=""
            data-component="practice-setup-page"
            data-state={flow.navigation.step.id()}
            data-practice-setup=""
            class={classes!(
                "flex", "w-full", "min-h-0", "flex-col", "gap-3",
                if flow.navigation.step == PracticeStep::Exercises {
                    classes!("md:h-[calc(100dvh-var(--topbar-height)-1.5rem)]", "md:overflow-hidden")
                } else {
                    classes!("md:h-full", "md:overflow-y-auto")
                }
            )}
        >
            <PracticeFlowNavigation
                current={flow.navigation.step}
                furthest={flow.navigation.furthest}
                on_select={on_select_step.clone()}
                can_continue={flow.navigation.can_continue(!draft.exercise_ids.is_empty())}
                on_back={on_back}
                on_continue={on_continue}
                start_action={html! {
                    <PracticeStartButton draft={draft.clone()} can_start={can_start && !launching} launching={launching} on_start={on_start_any.clone()} />
                }}
            />
            if flow.navigation.step == PracticeStep::Exercises {
                <div
                    data-practice-exercise-workspace=""
                    class="flex min-h-0 flex-col rounded-xl border border-line bg-surface/95 md:h-0 md:flex-1 md:overflow-hidden"
                >
                    <div class="flex min-h-0 flex-col p-3 md:h-0 md:flex-1 md:overflow-hidden">
                        {active_panel}
                    </div>
                </div>
            } else {
                <div class="min-h-0">
                    {active_panel}
                    if flow.navigation.step == PracticeStep::Summary && needs_tts && local_available && matches!(&**speech_status, Some(Err(_))) {
                        <Button class="mt-3 min-h-11 rounded-lg border border-line bg-surface px-4 font-semibold text-ink hover:bg-raised focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent" on_click={on_retry_speech} data={DataAttributes::default().with("data-speech-setup-retry", "")}>
                            {"Retry speech connection"}
                        </Button>
                    }
                </div>
            }
            {if flow.navigation.step != PracticeStep::Summary {
                if let Some(error) = &profiles.state.error {
                    html! { <p role="alert" data-practice-profile-error="" class="text-sm text-danger">{error.clone()}</p> }
                } else { Html::default() }
            } else { Html::default() }}
        </section>
    }
}
