use crate::word_sets::use_word_sets;
use crate::practice::session_controller::use_session_controller;
use crate::platform::ai::use_ai_runtime;
use crate::platform::browser::use_browser_window;
use crate::platform::service_hooks::use_native_image;
use crate::settings::use_preferences_service;
use super::launch::LaunchRequest;
use super::launch::start;

use super::ai_readiness::use_ai_readiness;
use super::image_readiness::use_image_readiness;
use super::profiles::use_profile_controls;
use super::speech_readiness::start_gate_message;
use super::speech_readiness::use_speech_readiness;
use super::validation::evaluate;
use super::validation::needs_local_tts;

use zipeek_exercises::definition::needs_generated_content;

use zipeek_exercises::practice_draft::HskBand;

use super::{route_source, session_recovery::PracticeSessionRecovery};
use crate::app::use_query_params;
use crate::word_sets;
use crate::app::Route;
use crate::app::AnimationHandle;
use crate::app::StageAnimation;
use crate::app::StageAnimator;
use crate::platform::performance_clock::use_performance_clock;

use yew::prelude::*;
use zipeek_core::{HskLevel, HskSystem};
use zipeek_exercises::practice_draft::{SessionLength, VocabularySource};

use crate::practice::components::setup::flow_navigation::PracticeStartButton;
use crate::practice::components::setup::flow_navigation::PracticeStep;
use crate::practice::components::setup::summary::LaunchProps;
use crate::practice::components::setup::summary::ModeProps;
use crate::practice::components::setup::summary::ProfileProps;
use crate::practice::components::setup::summary::ReviewProps;
use crate::practice::components::setup::exercises_panel::PracticeExercisesPanel;
use crate::practice::components::setup::flow_navigation::PracticeFlowNavigation;
use crate::practice::components::setup::path_selector::PracticePathSelector;
use crate::practice::components::setup::summary::PracticeSetupSummary;
use crate::practice::components::setup::panels::PracticeVocabularyPanel;
use crate::platform::service_management::ServiceAvailability;
use crate::platform::service_hooks::use_ai_service;
use crate::profile::SavedExclusions;
use crate::practice::session_hooks::use_practice_session_inventory;
use crate::practice::session_hooks::use_practice_session_store;
use crate::app::use_required_navigator;
use crate::profile::use_saved_exclusions;
use crate::practice::state::setup_flow::PracticeSetupAction;
use crate::practice::state::setup::SetupAction;
use crate::practice::state::setup::SetupState;
use crate::platform::image_generation;

#[function_component(PracticeSetup)]
pub fn practice_setup() -> Html {
    let state = use_reducer_eq(SetupState::default);
    let blocked_feedback = use_state(|| None::<String>);
    let launching = use_state(|| false);
    let launch_region = use_node_ref();
    let launch_animation = use_mut_ref(|| None::<AnimationHandle>);
    let clock = use_performance_clock();
    let cap_ai = use_ai_runtime();
    let cap_native_image = use_native_image();
    let cap_preferences = use_preferences_service();
    let cap_window = use_browser_window();
    let store = use_practice_session_store();
    let controller = use_session_controller();
    let session_inventory = use_practice_session_inventory();
    let saved = use_saved_exclusions();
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
        draft.has_exercise("image-vocabulary"),
        cap_preferences.image_server_url(),
        cap_native_image.clone(),
    );
    let ai_handle = use_ai_service();
    let ai_readiness = use_ai_readiness(
        draft
            .exercise_ids
            .iter()
            .any(|id| needs_generated_content(id)),
        ai_handle,
        cap_ai.clone(),
    );
    let needs_tts = needs_local_tts(&selected_variants);
    let speech_readiness = use_speech_readiness(needs_tts);
    let speech_status = &speech_readiness.status;
    let local_enabled = speech_readiness.local_enabled;
    let personal_reference = match &draft.vocabulary {
        VocabularySource::PersonalSet { reference } => reference.as_str(),
        VocabularySource::Dictionary(_) => "",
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
        Ok(inventory) => !inventory.sessions.is_empty() || inventory.invalid_records > 0,
        Err(_) => true,
    };
    let eligibility = evaluate(
        draft,
        &image_readiness,
        personal_sets,
        matches!(saved.status, SavedExclusions::Ready(_)),
        snapshot_error.is_none(),
        session_creation_blocked,
        &ai_readiness,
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
        Callback::from(move |id: String| {
            let navigator = navigator.clone();
            let animator = StageAnimator::new(clock.clone(), region.clone(), window.clone());
            let handle = animator.play(
                StageAnimation::Exit,
                0.18,
                None,
                Some(Box::new(move || navigator.push(&Route::LocalPracticeSession { id }))),
            );
            *animation.borrow_mut() = Some(handle);
        })
    };
    let on_start_any = start(LaunchRequest {
        controller,
        on_session_ready,
        launching: launching.clone(),
        draft: (*draft).clone(),
        personal_sets: (*personal_sets).clone(),
        exercise_options: flow.exercise_options,
        debug_load_ms: flow.test_duration_ms(),
        matching_mistake_tolerance: cap_preferences.matching_mistake_tolerance(),
        can_start,
        needs_tts,
        flow: flow.clone(),
    });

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
    let active_panel = match flow.step {
        PracticeStep::Path => html! {
            <PracticePathSelector
                advanced={flow.advanced}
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
            <PracticeVocabularyPanel
                source={draft.vocabulary.clone()}
                hsk_standard={flow.hsk_standard}
                personal_sets={(*personal_sets).clone()}
                on_change={on_vocabulary.clone()}
                on_toggle_hsk_band={on_toggle_hsk_band.clone()}
                on_select_hsk_standard={on_select_hsk_standard.clone()}
            />
        },
        PracticeStep::Summary => html! {
            <PracticeSetupSummary
                launch={LaunchProps {
                    can_start,
                    start_failed: flow.start_failed,
                    gate_message: start_gate_message.clone(),
                    missing_service: eligibility.missing_service,
                    on_retry_image: on_retry_image.clone(),
                    image_checking: image_readiness == ServiceAvailability::Checking,
                }}
                review={ReviewProps {
                    draft: (*draft).clone(),
                    variants: selected_variants.clone(),
                    matching_pairs: flow.exercise_options.matching_pairs,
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
                    profile_advanced: flow.advanced,
                    profile_options: flow.exercise_options,
                    on_profile_name: profiles.on_name_change.clone(),
                    on_save_profile: profiles.on_save.clone(),
                }}
            />
        },
    };

    if session_creation_blocked {
        let existing = session_inventory_result
            .as_ref()
            .ok()
            .and_then(|inventory| inventory.sessions.first());
        let has_invalid_records = session_inventory_result
            .as_ref()
            .is_ok_and(|inventory| inventory.invalid_records > 0);
        let warning = if let Some(message) = &*blocked_feedback {
            Some(message.clone())
        } else {
            match session_inventory_result {
                Ok(inventory) if inventory.invalid_records > 0 => Some(format!(
                    "{} saved session(s) are no longer compatible.",
                    inventory.invalid_records,
                )),
                Err(error) => Some(format!(
                    "Could not check saved Practice sessions: {error:?}"
                )),
                _ => None,
            }
        };
        let on_retry_session_inventory = {
            let refresh = session_inventory.refresh.clone();
            let blocked_feedback = blocked_feedback.clone();
            Callback::from(move |_: MouseEvent| {
                blocked_feedback.set(None);
                refresh.emit(());
            })
        };
        let on_discard_session = {
            let store = store.clone();
            let refresh = session_inventory.refresh.clone();
            let blocked_feedback = blocked_feedback.clone();
            let session_id = existing.map(|session| session.id.clone());
            Callback::from(move |_: MouseEvent| {
                let Some(id) = &session_id else {
                    return;
                };
                match store.discard(id) {
                    Ok(()) => {
                        blocked_feedback.set(None);
                        refresh.emit(());
                    }
                    Err(error) => blocked_feedback.set(Some(format!(
                        "Could not remove the saved session: {error:?}"
                    ))),
                }
            })
        };
        let on_clear_invalid_records = {
            let store = store.clone();
            let refresh = session_inventory.refresh.clone();
            let blocked_feedback = blocked_feedback.clone();
            Callback::from(move |_: MouseEvent| match store.clear_invalid_sessions() {
                Ok(_) => {
                    blocked_feedback.set(None);
                    refresh.emit(());
                }
                Err(error) => blocked_feedback.set(Some(format!(
                    "Could not discard saved sessions: {error:?}"
                ))),
            })
        };
        return html! {
            <PracticeSessionRecovery
                session={existing.cloned()}
                warning={warning}
                has_invalid_records={has_invalid_records}
                on_retry={on_retry_session_inventory}
                on_discard_session={on_discard_session}
                on_clear_invalid_records={on_clear_invalid_records}
            />
        };
    }

    html! {
        <section
            ref={launch_region}
            data-stage-motion=""
            data-component="practice-setup-page"
            data-state={flow.step.id()}
            data-practice-setup=""
            class={classes!(
                "flex", "w-full", "min-h-0", "flex-col", "gap-3",
                if flow.step == PracticeStep::Exercises {
                    classes!("md:h-[calc(100dvh-var(--topbar-height)-1.5rem)]", "md:overflow-hidden")
                } else {
                    classes!("md:h-full", "md:overflow-y-auto")
                }
            )}
        >
            <PracticeFlowNavigation
                current={flow.step}
                furthest={flow.furthest}
                on_select={on_select_step.clone()}
                can_continue={flow.step != PracticeStep::Exercises || !draft.exercise_ids.is_empty()}
                on_back={on_back}
                on_continue={on_continue}
                start_action={html! {
                    <PracticeStartButton draft={draft.clone()} can_start={can_start && !*launching} launching={*launching} on_start={on_start_any.clone()} />
                }}
            />
            if flow.step == PracticeStep::Exercises {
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
                    if flow.step == PracticeStep::Summary && needs_tts && local_enabled && matches!(&**speech_status, Some(Err(_))) {
                        <button type="button" data-speech-setup-retry=""
                            class="mt-3 min-h-11 rounded-lg border border-line bg-surface px-4 font-semibold text-ink hover:bg-raised focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                            onclick={on_retry_speech}>
                            {"Retry speech connection"}
                        </button>
                    }
                </div>
            }
            {if flow.step != PracticeStep::Summary {
                if let Some(error) = &profiles.state.error {
                    html! { <p role="alert" data-practice-profile-error="" class="text-sm text-red-400">{error.clone()}</p> }
                } else { Html::default() }
            } else { Html::default() }}
        </section>
    }
}
