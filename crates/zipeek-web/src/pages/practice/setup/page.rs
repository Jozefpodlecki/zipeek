use super::route_source;
use std::{cell::Cell, collections::HashMap, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use zipeek_browser::local_speech;

use yew::prelude::*;
use yew_router::prelude::{use_location, use_navigator};
use zipeek_core::{HskLevel, HskSystem};
use zipeek_exercises::practice_draft::{SessionLength, VocabularySource};

use crate::{
    components::practice::setup::practice_flow_navigation::{PracticeStartButton, PracticeStep},
    components::{
        PracticeExercisesPanel, PracticeFlowNavigation, PracticePathSelector, PracticeSetupSummary,
        PracticeVocabularyPanel,
    },
    contexts::service_management::ServiceAvailability,
    hooks::{SavedExclusions, use_app_environment, use_saved_exclusions},
    preferences::PreferencesStore,
    reducers::{
        practice_setup_flow::{PracticeSetupAction, PracticeSetupFlow},
        setup::{SetupAction, SetupState},
    },
    services::{image_generation, practice_session_store::PracticeSessionStore, word_sets},
};

fn initial_practice_flow(source: String, storage: &web_sys::Storage) -> PracticeSetupFlow {
    let mut flow = PracticeSetupFlow::with_source(Some(source));
    if let VocabularySource::Dictionary(filters) = &mut flow.draft.vocabulary {
        let choice = PreferencesStore::new(storage)
            .read()
            .hsk_defaults
            .normalized();
        flow.hsk_standard = choice.standard;
        filters.hsk = choice.selected_bands();
    }
    flow
}

#[function_component(PracticeSetup)]
pub fn practice_setup() -> Html {
    let state = use_reducer_eq(SetupState::default);
    let session_revision = use_state(|| 0_u64);
    let blocked_feedback = use_state(|| None::<String>);
    let environment = use_app_environment();
    {
        let revision = session_revision.clone();
        let window = environment.window.clone();
        use_effect_with((), move |_| {
            let on_change = {
                let revision = revision.clone();
                gloo::events::EventListener::new(
                    &window,
                    crate::services::practice_session_store::SESSION_CHANGE_EVENT,
                    move |_| {
                        revision.set(revision.wrapping_add(1));
                    },
                )
            };
            let on_external_change =
                gloo::events::EventListener::new(&window, "storage", move |_| {
                    revision.set(revision.wrapping_add(1));
                });
            move || drop((on_change, on_external_change))
        });
    }
    let saved = use_saved_exclusions();
    let navigator = use_navigator().expect("Practice setup requires the router provider");
    let storage = environment.local_storage.clone();
    let personal_sets = use_state_eq(move || word_sets::read(&storage));
    {
        let personal_sets = personal_sets.clone();
        let storage = environment.local_storage.clone();
        use_effect_with(*session_revision, move |_| {
            personal_sets.set(word_sets::read(&storage));
        });
    }
    let location = use_location();
    let preselected_source = route_source::preselected_source(
        location
            .as_ref()
            .and_then(|location| location.query::<HashMap<String, String>>().ok())
            .as_ref(),
    );
    let flow = {
        let storage = environment.local_storage.clone();
        use_reducer(move || initial_practice_flow(preselected_source, &storage))
    };
    let profiles =
        super::profiles::use_profile_controls(environment.local_storage.clone(), flow.clone());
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
        Callback::from(move |band: zipeek_exercises::practice_draft::HskBand| {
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
    let (image_readiness, on_retry_image) = super::image_readiness::use_image_readiness(
        draft.has_exercise("image-vocabulary"),
        image_generation::read_api_url(&environment.local_storage),
    );
    let needs_tts = super::validation::needs_local_tts(&selected_variants);
    let speech_status = use_state(|| None::<Result<(), String>>);
    let speech_revision = use_state(|| 0_u64);
    let local_enabled = local_speech::enabled();
    {
        let speech_status = speech_status.clone();
        use_effect_with(
            (needs_tts, local_enabled, *speech_revision),
            move |(requires_tts, enabled, _revision)| {
                let live = Rc::new(Cell::new(true));
                if !requires_tts {
                    speech_status.set(Some(Ok(())));
                } else if !enabled {
                    speech_status.set(Some(Err(
                        "Enable Local Mandarin speech in Settings to use audio matching."
                            .to_owned(),
                    )));
                } else {
                    speech_status.set(None);
                    let live_task = live.clone();
                    spawn_local(async move {
                        let status = match local_speech::service_capabilities().await {
                            Ok(value) if value.synthesis => Ok(()),
                            Ok(_) => Err("Local speech is running, but neural TTS is unavailable."
                                .to_owned()),
                            Err(_) => {
                                Err("Cannot reach the local speech server at 127.0.0.1:8799."
                                    .to_owned())
                            }
                        };
                        if live_task.get() {
                            speech_status.set(Some(status));
                        }
                    });
                }
                move || live.set(false)
            },
        );
    }
    let personal_reference = match &draft.vocabulary {
        VocabularySource::PersonalSet { reference } => reference.as_str(),
        VocabularySource::Dictionary(_) => "",
    };
    let snapshot_error = match &*personal_sets {
        Ok(sets) => word_sets::practice_snapshot(sets, personal_reference).err(),
        Err(error) if !personal_reference.is_empty() => {
            Some(format!("Word Sets unavailable: {error}"))
        }
        Err(_) => None,
    };
    let _session_revision = *session_revision;
    let session_inventory =
        PracticeSessionStore::new(environment.local_storage.clone()).recoverable_sessions();
    let session_creation_blocked = match &session_inventory {
        Ok(inventory) => !inventory.sessions.is_empty() || inventory.invalid_records > 0,
        Err(_) => true,
    };
    let eligibility = super::validation::evaluate(
        draft,
        &image_readiness,
        &personal_sets,
        matches!(saved.status, SavedExclusions::Ready(_)),
        snapshot_error.is_none(),
        session_creation_blocked,
        super::validation::ai_model_configured(),
    );
    let speech_ready = !needs_tts || matches!(&*speech_status, Some(Ok(())));
    let can_start = eligibility.can_start && speech_ready;
    let start_gate_message = if !eligibility.can_start {
        eligibility.message.to_owned()
    } else if needs_tts {
        match &*speech_status {
            None => "Checking local speech readiness...".to_owned(),
            Some(Err(error)) => error.clone(),
            Some(Ok(())) => String::new(),
        }
    } else {
        String::new()
    };
    let on_retry_speech = {
        let revision = speech_revision.clone();
        Callback::from(move |_: MouseEvent| {
            revision.set((*revision).wrapping_add(1));
        })
    };
    let on_start_any = super::launch::start(
        navigator.clone(),
        (*draft).clone(),
        (*personal_sets).clone(),
        environment.local_storage.clone(),
        flow.exercise_options,
        flow.test_duration_ms(),
        can_start,
        needs_tts,
        flow.clone(),
    );
    let on_length = {
        let flow = flow.clone();
        Callback::from(move |length: SessionLength| {
            flow.dispatch(PracticeSetupAction::SetLength(length));
        })
    };
    let on_count = {
        let flow = flow.clone();
        Callback::from(move |count: u16| {
            flow.dispatch(PracticeSetupAction::SetTranslationCount(count));
        })
    };
    let active_panel = match flow.step {
        PracticeStep::Path => html! {
            <PracticePathSelector
                advanced={flow.advanced}
                on_select={on_path.clone()}
                profiles={(*profiles.profiles).clone()}
                pending_delete={(*profiles.pending_delete).clone()}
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
                draft={(*draft).clone()}
                variants={selected_variants.clone()}
                plan_rounds={draft.length.resumable_rounds()}
                can_start={can_start}
                start_failed={flow.start_failed}
                gate_message={start_gate_message.clone()}
                on_length={on_length.clone()}
                on_count={on_count.clone()}
                missing_service={eligibility.missing_service}
                on_retry_image={on_retry_image.clone()}
                image_checking={image_readiness == ServiceAvailability::Checking}
                profile_name={(*profiles.name).clone()}
                profile_error={(*profiles.error).clone()}
                profile_saved_notice={(*profiles.saved_notice).clone()}
                loaded_profile={(*profiles.loaded).clone()}
                profile_advanced={flow.advanced}
                profile_options={flow.exercise_options}
                on_profile_name={profiles.on_name_change.clone()}
                on_save_profile={profiles.on_save.clone()}
            />
        },
    };

    if session_creation_blocked {
        let existing = session_inventory
            .as_ref()
            .ok()
            .and_then(|inventory| inventory.sessions.first());
        let has_invalid_records = session_inventory
            .as_ref()
            .is_ok_and(|inventory| inventory.invalid_records > 0);
        let warning = if let Some(message) = &*blocked_feedback {
            Some(message.clone())
        } else {
            match &session_inventory {
                Ok(inventory) if inventory.invalid_records > 0 => Some(format!(
                    "{} saved Practice record(s) need recovery. No records were deleted.",
                    inventory.invalid_records,
                )),
                Err(error) => Some(format!(
                    "Could not check saved Practice sessions: {error:?}"
                )),
                _ => None,
            }
        };
        let on_retry_session_inventory = {
            let session_revision = session_revision.clone();
            let blocked_feedback = blocked_feedback.clone();
            Callback::from(move |_: MouseEvent| {
                blocked_feedback.set(None);
                session_revision.set((*session_revision).wrapping_add(1));
            })
        };
        let on_discard_session = {
            let storage = environment.local_storage.clone();
            let session_revision = session_revision.clone();
            let blocked_feedback = blocked_feedback.clone();
            let session_id = existing.map(|session| session.id.clone());
            Callback::from(move |_: MouseEvent| {
                let Some(id) = &session_id else {
                    return;
                };
                match PracticeSessionStore::new(storage.clone()).discard(id) {
                    Ok(()) => {
                        blocked_feedback.set(None);
                        session_revision.set((*session_revision).wrapping_add(1));
                    }
                    Err(error) => blocked_feedback.set(Some(format!(
                        "Could not remove the saved session: {error:?}"
                    ))),
                }
            })
        };
        let on_clear_invalid_records = {
            let storage = environment.local_storage.clone();
            let session_revision = session_revision.clone();
            let blocked_feedback = blocked_feedback.clone();
            Callback::from(move |_: MouseEvent| {
                match PracticeSessionStore::new(storage.clone()).clear_invalid_sessions() {
                    Ok(removed) => {
                        blocked_feedback.set(Some(format!(
                            "Removed {removed} broken saved Practice record(s)."
                        )));
                        session_revision.set((*session_revision).wrapping_add(1));
                    }
                    Err(error) => blocked_feedback.set(Some(format!(
                        "Could not remove broken saved Practice records: {error:?}"
                    ))),
                }
            })
        };
        return html! {
            <super::session_recovery::PracticeSessionRecovery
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
            data-component="practice-setup-page"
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
                    <PracticeStartButton draft={draft.clone()} can_start={can_start} on_start={on_start_any.clone()} />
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
                    if flow.step == PracticeStep::Summary && needs_tts && local_enabled && matches!(&*speech_status, Some(Err(_))) {
                        <button type="button" data-speech-setup-retry=""
                            class="mt-3 min-h-11 rounded-lg border border-line bg-surface px-4 font-semibold text-ink hover:bg-raised focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
                            onclick={on_retry_speech}>
                            {"Retry speech connection"}
                        </button>
                    }
                </div>
            }
            {if flow.step != PracticeStep::Summary {
                if let Some(error) = &*profiles.error {
                    html! { <p role="alert" data-practice-profile-error="" class="text-sm text-red-400">{error.clone()}</p> }
                } else { Html::default() }
            } else { Html::default() }}
        </section>
    }
}
