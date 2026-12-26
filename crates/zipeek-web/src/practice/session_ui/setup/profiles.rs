use crate::app::exercise_is_selectable;
use crate::practice::session_hooks::use_practice_profiles_store;
use crate::practice::state::setup_flow::PracticeSetupAction;
use crate::practice::state::setup_flow::PracticeSetupFlow;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use zipeek_application::practice::session::SessionRequirements;
use zipeek_application::practice::*;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;

#[derive(Clone, PartialEq)]
pub struct ProfileState {
    pub profiles: Result<Vec<PracticeProfile>, String>,
    pub name: String,
    pub error: Option<String>,
    pub loaded: Option<PracticeProfile>,
    pub saved_notice: Option<String>,
    pub pending_delete: Option<String>,
}

pub enum ProfileAction {
    NameChanged(String),
    Saved {
        profile: PracticeProfile,
        profiles: Result<Vec<PracticeProfile>, String>,
    },
    Loaded {
        name: String,
        profile: Option<PracticeProfile>,
    },
    DeleteRequested(String),
    DeleteCancelled,
    Removed {
        name: String,
        profiles: Result<Vec<PracticeProfile>, String>,
    },
    Refreshed(Result<Vec<PracticeProfile>, String>),
    Failed(String),
}

impl Reducible for ProfileState {
    type Action = ProfileAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            ProfileAction::NameChanged(name) => {
                next.name = name;
                next.error = None;
                next.saved_notice = None;
                next.pending_delete = None;
            }
            ProfileAction::Saved { profile, profiles } => {
                next.name = profile.name.clone();
                next.saved_notice = Some(format!("Profile ‘{}’ saved.", profile.name));
                next.loaded = Some(profile);
                next.profiles = profiles;
                next.error = None;
            }
            ProfileAction::Loaded { name, profile } => {
                next.name = name;
                next.loaded = profile;
                next.pending_delete = None;
                next.saved_notice = None;
                next.error = None;
            }
            ProfileAction::DeleteRequested(name) => next.pending_delete = Some(name),
            ProfileAction::DeleteCancelled => next.pending_delete = None,
            ProfileAction::Removed { name, profiles } => {
                next.profiles = profiles;
                next.pending_delete = None;
                next.saved_notice = None;
                next.error = None;
                if next
                    .loaded
                    .as_ref()
                    .is_some_and(|profile| profile.name == name)
                {
                    next.loaded = None;
                    next.name.clear();
                }
            }
            ProfileAction::Refreshed(profiles) => next.profiles = profiles,
            ProfileAction::Failed(message) => {
                next.saved_notice = None;
                next.error = Some(message);
            }
        }
        Rc::new(next)
    }
}

pub struct ProfileControls {
    pub state: UseReducerHandle<ProfileState>,
    pub on_name_change: Callback<InputEvent>,
    pub on_save: Callback<MouseEvent>,
    pub on_load: Callback<String>,
    pub on_request_delete: Callback<String>,
    pub on_confirm_delete: Callback<MouseEvent>,
    pub on_cancel_delete: Callback<MouseEvent>,
}

#[hook]
pub fn use_profile_controls(flow: UseReducerHandle<PracticeSetupFlow>) -> ProfileControls {
    let database = use_dictionary()
        .database()
        .expect("Ready dictionary required");
    let store = use_practice_profiles_store();
    let state = {
        let store = store.clone();
        use_reducer_eq(move || ProfileState {
            profiles: store.read().map_err(|error| error.to_string()),
            name: String::new(),
            error: None,
            loaded: None,
            saved_notice: None,
            pending_delete: None,
        })
    };

    {
        let store = store.clone();
        let state = state.clone();
        use_effect_with(store.clone(), move |_| {
            let source = store.clone();
            let subscription = store.subscribe(move || {
                state.dispatch(ProfileAction::Refreshed(
                    source.read().map_err(|error| error.to_string()),
                ))
            });
            move || drop(subscription)
        });
    }
    let on_name_change = {
        let state = state.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            state.dispatch(ProfileAction::NameChanged(input.value()));
        })
    };
    let on_save =
        {
            let database = database.clone();
            let store = store.clone();
            let state = state.clone();
            let flow = flow.clone();
            Callback::from(move |_: MouseEvent| {
                let database = database.clone();
                let store = store.clone();
                let state = state.clone();
                let flow = flow.clone();
                spawn_local(async move {
                    if let Some(code) = flow.draft.exercise_ids.iter().find(|code| {
                        !exercise_is_selectable(&database, code, flow.navigation.advanced)
                    }) {
                        state.dispatch(ProfileAction::Failed(format!(
                    "Exercise {code} is unavailable in the selected Practice mode or product."
                )));
                        return;
                    }
                    for code in &flow.draft.exercise_ids {
                        if let Some(definition) = database.exercise_catalogue().find(code) {
                            if let Err(error) = ExerciseConfiguration::for_draft(
                                code,
                                &flow.draft,
                                flow.exercise_options,
                                flow.test_duration_ms(),
                            )
                            .validate_catalogue(definition)
                            {
                                state.dispatch(ProfileAction::Failed(error.to_string()));
                                return;
                            }
                        }
                    }
                    if let Err(error) =
                        SessionRequirements::for_draft(&flow.draft, database.exercise_definitions())
                    {
                        state.dispatch(ProfileAction::Failed(error.to_string()));
                        return;
                    }
                    let result = async {
                        let profile = PracticeProfile::capture(
                            &state.name,
                            flow.navigation.advanced,
                            &flow.draft,
                            flow.exercise_options,
                        )
                        .map_err(|error| error.to_string())?;
                        store
                            .save(profile.clone())
                            .await
                            .map_err(|error| error.to_string())?;
                        Ok::<_, String>(profile)
                    }
                    .await;
                    match result {
                        Ok(profile) => state.dispatch(ProfileAction::Saved {
                            profile,
                            profiles: store.read().map_err(|error| error.to_string()),
                        }),
                        Err(message) => state.dispatch(ProfileAction::Failed(message)),
                    }
                });
            })
        };
    let on_load = {
        let database = database.clone();
        let state = state.clone();
        let flow = flow.clone();
        Callback::from(move |selected: String| {
            state.dispatch(ProfileAction::DeleteCancelled);
            let result = match &state.profiles {
                Ok(saved) => saved
                    .iter()
                    .find(|profile| profile.name == selected)
                    .ok_or_else(|| "Saved profile was not found".to_owned())
                    .and_then(|profile| {
                        let restored = profile.restore().map_err(|error| error.to_string())?;
                        if let Some(code) = restored.0.exercise_ids.iter().find(|code| {
                            !exercise_is_selectable(&database, code, restored.2)
                        }) {
                            return Err(format!(
                                "Exercise {code} is unavailable in this profile's Practice mode or product. The saved profile has been preserved."
                            ));
                        }
                        for code in &restored.0.exercise_ids {
                            if let Some(definition) = database.exercise_catalogue().find(code) {
                                ExerciseConfiguration::for_draft(code, &restored.0, restored.1, 5_000)
                                    .validate_catalogue(definition).map_err(|error| error.to_string())?;
                            }
                        }
                        SessionRequirements::for_draft(&restored.0, database.exercise_definitions())
                            .map_err(|error| error.to_string())?;
                        Ok((restored, profile.clone()))
                    }),
                Err(message) => Err(message.clone()),
            };
            match result {
                Ok(((draft, options, advanced), profile)) => {
                    flow.dispatch(PracticeSetupAction::LoadProfile {
                        draft,
                        options,
                        advanced,
                    });
                    state.dispatch(ProfileAction::Loaded {
                        name: selected,
                        profile: Some(profile),
                    });
                }
                Err(message) => state.dispatch(ProfileAction::Failed(message)),
            }
        })
    };
    let on_request_delete = {
        let state = state.clone();
        Callback::from(move |name: String| state.dispatch(ProfileAction::DeleteRequested(name)))
    };
    let on_cancel_delete = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(ProfileAction::DeleteCancelled))
    };
    let on_confirm_delete = {
        let store = store.clone();
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            let store = store.clone();
            let state = state.clone();
            spawn_local(async move {
                let Some(name) = &state.pending_delete else {
                    return;
                };
                match store.remove(name).await {
                    Ok(()) => state.dispatch(ProfileAction::Removed {
                        name: name.clone(),
                        profiles: store.read().map_err(|error| error.to_string()),
                    }),
                    Err(message) => state.dispatch(ProfileAction::Failed(message.to_string())),
                }
            });
        })
    };

    ProfileControls {
        state,
        on_name_change,
        on_save,
        on_load,
        on_request_delete,
        on_confirm_delete,
        on_cancel_delete,
    }
}
