use super::launch::use_launch;
use crate::platform::ai::use_ai_runtime;
use crate::platform::service_hooks::use_native_image;
use crate::practice::session_controller::*;
use crate::settings::use_preferences_service;
use crate::statistics::*;
use crate::word_sets::use_word_sets;
use zipeek_application::practice::session::*;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use super::ai_readiness::use_ai_readiness;
use super::image_readiness::use_image_readiness;
use super::profiles::use_profile_controls;
use super::sentence_sources::use_sentence_sources;
use super::speech_readiness::use_speech_readiness;
use super::validation::evaluate;
use crate::practice::components::setup::material::*;
use zipeek_application::practice::GrammarMaterialEdit;
use zipeek_exercises::material::*;
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::typography::Typography;

use zipeek_exercises::material::MaterialPlan;

use zipeek_exercises::practice_draft::HskBand;

use super::{recovery_controller::RecoveryController, route_source};
use crate::app::use_query_params;
use crate::app::*;
use crate::platform::browser::use_browser_window;
use crate::platform::performance_clock::use_performance_clock;

use yew::{
    Callback, Html, MouseEvent, classes, function_component, html, use_effect_with, use_memo,
    use_mut_ref, use_node_ref, use_reducer, use_reducer_eq,
};
use zipeek_core::*;
use zipeek_exercises::practice_draft::*;

use crate::app::use_required_navigator;
use crate::platform::service_management::ServiceAvailability;
use crate::platform::service_management::use_required_service;
use crate::practice::components::setup::exercises_panel::PracticeExercisesPanel;
use crate::practice::components::setup::flow_navigation::PracticeFlowNavigation;
use crate::practice::components::setup::flow_navigation::PracticeStartButton;
use crate::practice::components::setup::flow_navigation::PracticeStep;
use crate::practice::components::setup::material::PracticeVocabularyPanel;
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
use crate::practice::state::setup_flow::*;
use crate::profile::SavedExclusions;
use crate::profile::use_saved_exclusions;
use zipeek_local_tls::service::ServiceKind;

#[function_component(PracticeSetup)]
pub fn practice_setup() -> Html {
    let database = use_dictionary()
        .database()
        .expect("Ready dictionary required");
    let preferences = use_preferences_service();
    let params = use_query_params();
    let source = route_source::preselected_source(Some(&params));
    let defaults = preferences.read().hsk_defaults;
    let initial = use_memo(
        (source, defaults, database),
        |(source, defaults, database)| {
            route_source::initial_practice_flow(source.clone(), defaults.clone(), database)
        },
    );
    match initial.as_ref() {
        Ok(initial) => html! { <PracticeSetupContent initial={initial.clone()} /> },
        Err(error) => html! {
            <p role="alert">
                {format!("Cannot initialize Practice configuration: {error}")}
            </p>
        },
    }
}

#[derive(yew::Properties, PartialEq)]
struct PracticeSetupContentProps {
    initial: PracticeSetupFlow,
}

#[function_component(PracticeSetupContent)]
fn practice_setup_content(props: &PracticeSetupContentProps) -> Html {
    let database = use_dictionary()
        .database()
        .expect("Ready dictionary required");
    let state = use_reducer_eq(SetupState::default);
    let cap_ai = use_ai_runtime();
    let cap_native_image = use_native_image();
    let cap_preferences = use_preferences_service();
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
    let flow = {
        let initial = props.initial.clone();
        use_reducer(move || initial)
    };
    let panel_region = use_node_ref();
    let initial_step = flow.navigation.step;
    let previous_step = use_mut_ref(move || initial_step);
    let window = use_browser_window();
    let clock = use_performance_clock();
    {
        let region = panel_region.clone();
        use_effect_with(flow.navigation.step, move |step| {
            let changed = *previous_step.borrow() != *step;
            *previous_step.borrow_mut() = *step;
            let animation = changed.then(|| {
                StageAnimator::new(clock, region, window).play(
                    StageAnimation::FadeEntrance,
                    0.18,
                    None,
                    None,
                )
            });
            move || drop(animation)
        });
    }
    let profiles = use_profile_controls(flow.clone());
    let draft = &flow.draft;
    let sentence_sources = use_sentence_sources(
        draft.accepts_saved_sentences() || draft.has_exercise("sentence-builder"),
    );
    let on_builder_sentence_source = {
        let flow = flow.clone();
        Callback::from(move |source: BuilderSentenceSource| {
            flow.dispatch(PracticeSetupAction::SetBuilderSentenceSource(source));
        })
    };
    let on_sentence_source = {
        let flow = flow.clone();
        Callback::from(move |source: SentenceSource| {
            flow.dispatch(PracticeSetupAction::SetSentenceSource(source));
        })
    };
    let on_path = {
        let flow = flow.clone();
        let database = database.clone();
        Callback::from(move |advanced: bool| {
            let retained_exercises = flow
                .draft
                .exercise_ids
                .iter()
                .filter(|code| {
                    !exercise_is_registered(&database, code) || exercise_is_quick(&database, code)
                })
                .cloned()
                .collect();
            flow.dispatch(PracticeSetupAction::SelectPath {
                advanced,
                retained_exercises,
            });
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
        use_effect_with(draft.material.vocabulary.clone(), move |source| {
            if let Some(filters) = source.dictionary_filters() {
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
    let requirements = SessionRequirements::for_draft(draft, database.exercise_definitions());
    let (image_readiness, on_retry_image) = use_image_readiness(
        requirements
            .as_ref()
            .is_ok_and(|value| value.image_generation),
        cap_preferences.image_server_url(),
        cap_native_image.clone(),
    );
    let material = MaterialPlan::from_draft(draft).ok();
    let needs_ai = requirements.as_ref().is_ok_and(|value| value.text_ai);
    let transformation_grammar = material
        .as_ref()
        .is_some_and(MaterialPlan::requires_grammar);
    let narrative_grammar = material
        .as_ref()
        .is_some_and(MaterialPlan::uses_narrative_grammar);
    let authored_content = material
        .as_ref()
        .is_some_and(MaterialPlan::has_authored_content);
    let on_grammar_edit = {
        let flow = flow.clone();
        Callback::from(move |edit: GrammarMaterialEdit| {
            flow.dispatch(PracticeSetupAction::EditGrammarMaterial(edit))
        })
    };
    let ai_handle = use_required_service(ServiceKind::Ai, needs_ai);
    let ai_readiness = use_ai_readiness(needs_ai, ai_handle, cap_ai.clone());
    let speech_requirements = requirements
        .as_ref()
        .map(|value| value.speech)
        .unwrap_or_default();
    let speech_readiness = use_speech_readiness(speech_requirements);
    let speech_status = &speech_readiness.status;
    let material_resolution = use_material_resolution(MaterialInspection {
        draft: draft.clone(),
        options: flow.exercise_options,
        sets: personal_sets.clone(),
        matching_tolerance: cap_preferences.matching_mistake_tolerance(),
        debug_load_ms: flow.test_duration_ms(),
        review_count,
    });
    let session_inventory_result = session_inventory.result.as_ref();
    let session_creation_blocked = match session_inventory_result {
        Ok(inventory) => inventory.blocks_new_session(),
        Err(_) => true,
    };
    let eligibility = evaluate(
        &database,
        draft,
        flow.navigation.advanced,
        &image_readiness,
        &material_resolution,
        matches!(saved.status, SavedExclusions::Ready(_)),
        session_creation_blocked,
        &ai_readiness,
    )
    .with_speech(speech_requirements.required(), speech_status);
    let can_start = eligibility.can_start();
    let on_retry_speech = speech_readiness.on_retry.clone();
    let on_session_ready = {
        let navigator = navigator.clone();
        // The destination route already owns the Animato fade entrance.
        // Do not animate the outgoing setup or delay the shell replacement.
        Callback::from(move |id: PracticeSessionId| {
            navigator.push(&Route::LocalPracticeSession { id: id.into() });
        })
    };
    let launch = use_launch(on_session_ready);
    let launching = launch.busy();
    let gate_message = if launching {
        None
    } else {
        eligibility.message().map(str::to_owned)
    };
    let pending_label = if launching {
        None
    } else {
        eligibility.pending_label()
    };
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
        PracticeStep::Material => html! {
            <div
                class="space-y-3"
                data-practice-step-panel={(!draft.requires_vocabulary()).then_some("vocabulary")}
            >
                if draft.accepts_saved_sentences() {
                    <PracticeSentenceMaterial
                        source={draft.material.sentences.clone()}
                        sets={sentence_sources.as_ref().and_then(|result| result.as_ref().ok()).map(|sources| sources.sets.clone()).unwrap_or_default()}
                        has_saved={sentence_sources.as_ref().and_then(|result| result.as_ref().ok()).is_some_and(|sources| sources.has_saved)}
                        loading={sentence_sources.is_none()}
                        error={sentence_sources.as_ref().and_then(|result| result.as_ref().err()).cloned()}
                        on_change={on_sentence_source.clone()}
                    />
                }
                if draft.has_exercise("sentence-builder") {
                    <BuilderSentenceMaterial
                        source={draft.material.builder_sentences.clone()}
                        sets={sentence_sources.as_ref().and_then(|result| result.as_ref().ok()).map(|sources| sources.sets.clone()).unwrap_or_default()}
                        has_saved={sentence_sources.as_ref().and_then(|result| result.as_ref().ok()).is_some_and(|sources| sources.has_saved)}
                        loading={sentence_sources.is_none()}
                        error={sentence_sources.as_ref().and_then(|result| result.as_ref().err()).cloned()}
                        on_change={on_builder_sentence_source.clone()}
                    />
                }
                if !draft.requires_vocabulary() && draft.has_exercise("sentence-builder") && draft.material.builder_sentences.saved().is_some() {
                    <MaterialPreview resolution={material_resolution.clone()} />
                }
                if draft.requires_vocabulary() {
                    <PracticeVocabularyPanel
                        resolution={material_resolution.clone()}
                        material={draft.material.clone()}
                        hsk_standard={flow.hsk_standard}
                        review_count={review_count}
                        personal_sets={(*personal_sets).clone()}
                        supports_review={draft.supports_recall_review()}
                        on_change={on_vocabulary.clone()}
                        on_toggle_hsk_band={on_toggle_hsk_band.clone()}
                        on_select_hsk_standard={on_select_hsk_standard.clone()}
                    />
                }
                if transformation_grammar || narrative_grammar {
                    <GrammarMaterial
                        transformation={transformation_grammar}
                        narrative={narrative_grammar}
                        material={flow.draft.material.clone()}
                        on_edit={on_grammar_edit.clone()}
                    />
                }
                if authored_content && draft.exercise_ids.iter().any(|id| matches!(id.as_str(), "fill-blank" | "audio-dictation" | "spot-mistake")) {
                    <section
                        class={PanelStyle::Surface.class()}
                        data-practice-authored-material=""
                    >
                        <h3 class="font-semibold">{"Built-in exercises"}</h3>
                        <p class={Typography::BodyMuted.class()}>{"Selected authored exercises use built-in sentences and examples. They do not use vocabulary filters, saved sentence sets or AI generation."}</p>
                    </section>
                }
            </div>
        },
        PracticeStep::Summary => html! {
            <PracticeSetupSummary
                launch={LaunchProps {
                    start_error: launch.error(),
                    gate_message: gate_message.clone(),
                    missing_service: eligibility.missing_service(),
                    on_retry_image: on_retry_image.clone(),
                    image_checking: image_readiness == ServiceAvailability::Checking,
                }}
                review={ReviewProps {
                    resolution: material_resolution.clone(),
                    draft: (*draft).clone(),
                    variants: selected_variants.clone(),
                    matching_pairs: flow.exercise_options.matching_pairs,
                    selection_counts: flow.exercise_options.selection_counts,
                    personal_sets: (*personal_sets).clone(),
                    sentence_source_label: match &draft.material.sentences {
                        SentenceSource::PersonalSet(id) => sentence_sources.as_ref()
                            .and_then(|result| result.as_ref().ok())
                            .and_then(|sources| sources.sets.iter().find(|set| set.id == id.to_string()))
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
                locked={launching}
                on_back={on_back}
                on_continue={on_continue}
                start_action={html! {
                    <PracticeStartButton
                        draft={draft.clone()}
                        can_start={can_start && !launching}
                        launching={launching}
                        pending_label={pending_label}
                        gate_described={gate_message.is_some()}
                        on_start={on_start_any.clone()}
                    />
                }}
            />
            if flow.navigation.step == PracticeStep::Exercises {
                <div
                    ref={panel_region.clone()}
                    data-stage-motion="fade"
                    inert={launching}
                    data-practice-exercise-workspace=""
                    class="flex min-h-0 flex-col rounded-xl border border-line bg-surface/95 md:h-0 md:flex-1 md:overflow-hidden"
                >
                    <div class="flex min-h-0 flex-col p-3 md:h-0 md:flex-1 md:overflow-hidden">
                        {active_panel}
                    </div>
                </div>
            } else {
                <div
                    ref={panel_region}
                    data-stage-motion="fade"
                    inert={launching}
                    class="min-h-0"
                >
                    {active_panel}
                    if flow.navigation.step == PracticeStep::Summary && !launching && speech_requirements.required() && matches!(speech_status, Some(Err(_))) {
                        <Button
                            class="mt-3 min-h-11 rounded-lg border border-line bg-surface px-4 font-semibold text-ink hover:bg-raised focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                            on_click={on_retry_speech}
                            data={DataAttributes::default().with("data-speech-setup-retry", "")}
                        >
                            {"Retry speech connection"}
                        </Button>
                    }
                </div>
            }
            {if flow.navigation.step != PracticeStep::Summary {
                if let Some(error) = &profiles.state.error {
                    html! {
                        <p
                            role="alert"
                            data-practice-profile-error=""
                            class="text-sm text-danger"
                        >
                            {error.clone()}
                        </p>
                    }
                } else { Html::default() }
            } else { Html::default() }}
        </section>
    }
}
