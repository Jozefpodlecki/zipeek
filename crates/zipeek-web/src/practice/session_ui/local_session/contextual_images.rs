use std::rc::Rc;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::practice::session::PracticeStep;
use zipeek_application::practice::{
    ContextualCandidate, ContextualScene, contextual_admission, contextual_candidates,
};
use zipeek_services::image_generation;

use crate::platform::{service_hooks::use_native_image, storage::use_storage_generation};
use crate::settings::use_preferences_service;
use crate::shared::request_lifecycle::use_request_scope;

use super::state::SessionState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ImageKey {
    endpoint: String,
    scene: ContextualScene,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ImageState {
    Generating,
    Ready(String),
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    key: ImageKey,
    state: ImageState,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct ContextualImages {
    candidates: Vec<ContextualCandidate>,
    endpoint: String,
    entries: Vec<Entry>,

    running: Option<ImageKey>,
}

impl ContextualImages {
    fn key(&self, candidate: &ContextualCandidate) -> ImageKey {
        ImageKey {
            endpoint: self.endpoint.clone(),
            scene: candidate.scene.clone(),
        }
    }

    fn reconcile(&mut self, candidates: Vec<ContextualCandidate>, endpoint: String) {
        self.candidates = candidates;
        self.endpoint = endpoint;
        let keys = self
            .candidates
            .iter()
            .map(|candidate| self.key(candidate))
            .collect::<Vec<_>>();
        self.entries.retain(|entry| keys.contains(&entry.key));
    }

    fn next(&self) -> Option<ImageKey> {
        if self.running.is_some() {
            return None;
        }
        self.candidates
            .iter()
            .map(|candidate| self.key(candidate))
            .find(|key| !self.entries.iter().any(|entry| entry.key == *key))
    }

    pub(super) fn ready_for(&self, step: &PracticeStep) -> Option<String> {
        let candidate = ContextualCandidate::for_step(step)?;
        if !self.candidates.contains(&candidate) {
            return None;
        }
        let key = self.key(&candidate);
        self.entries.iter().find_map(|entry| match &entry.state {
            ImageState::Ready(url) if entry.key == key => Some(url.clone()),
            _ => None,
        })
    }
}

pub(super) enum Action {
    Window {
        candidates: Vec<ContextualCandidate>,
        endpoint: String,
    },
    Begin(ImageKey),
    Complete {
        key: ImageKey,
        result: Option<String>,
    },
}

impl Reducible for ContextualImages {
    type Action = Action;
    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::Window {
                candidates,
                endpoint,
            } => {
                next.reconcile(candidates, endpoint);
            }
            Action::Begin(key) if next.running.is_none() && next.next().as_ref() == Some(&key) => {
                next.running = Some(key.clone());
                next.entries.push(Entry {
                    key,
                    state: ImageState::Generating,
                });
            }
            Action::Complete { key, result } if next.running.as_ref() == Some(&key) => {
                next.running = None;
                let result = result.map_or(ImageState::Unavailable, ImageState::Ready);
                if let Some(entry) = next.entries.iter_mut().find(|entry| entry.key == key) {
                    entry.state = result;
                } else if next
                    .candidates
                    .iter()
                    .any(|candidate| next.key(candidate) == key)
                {
                    next.entries.push(Entry { key, state: result });
                }
            }
            _ => return self,
        }
        if next == *self { self } else { Rc::new(next) }
    }
}

#[hook]
pub(super) fn use_contextual_images(session: &UseReducerHandle<SessionState>) -> ContextualImages {
    let preferences = use_preferences_service();
    let image = use_native_image();
    let storage = use_storage_generation();
    let scope = use_request_scope();
    let state = use_reducer_eq(ContextualImages::default);
    let candidates = match (&session.snapshot, preferences.read_checked()) {
        (Some(Ok(saved)), Ok(settings)) => contextual_candidates(saved, settings.illustrations),
        _ => Vec::new(),
    };
    let admitted = session
        .snapshot
        .as_ref()
        .and_then(|saved| saved.as_ref().ok())
        .is_some_and(contextual_admission);
    let endpoint = if image.desktop_mode() {
        image_generation::DEFAULT_URL.to_owned()
    } else {
        preferences.image_server_url()
    };
    {
        let state = state.clone();
        use_effect_with(
            (candidates.clone(), endpoint.clone()),
            move |(candidates, endpoint)| {
                state.dispatch(Action::Window {
                    candidates: candidates.clone(),
                    endpoint: endpoint.clone(),
                });
            },
        );
    }
    let mut visible = (*state).clone();
    visible.reconcile(candidates.clone(), endpoint.clone());
    {
        let state = state.clone();
        let image = image.clone();
        let scope = scope.clone();

        use_effect_with(
            (
                candidates,
                endpoint,
                (*state).clone(),
                image.clone(),
                storage,
                admitted,
            ),
            move |(candidates, endpoint, snapshot, image, storage, admitted)| {
                if !*admitted {
                    return;
                }
                if &snapshot.candidates != candidates || &snapshot.endpoint != endpoint {
                    return;
                }
                if storage
                    .as_ref()
                    .is_some_and(|generation| generation.ensure_current().is_err())
                {
                    return;
                }
                let Some(key) = snapshot.next() else {
                    return;
                };
                let Some(ticket) = scope.try_begin() else {
                    return;
                };
                state.dispatch(Action::Begin(key.clone()));
                let state = state.clone();
                let image = image.clone();
                let storage = storage.clone();
                spawn_local(async move {
                    let result = match image_generation::generate_contextual(
                        &image,
                        &key.endpoint,
                        &key.scene.prompt(),
                    )
                    .await
                    {
                        Ok(result) => result,
                        Err(error) => {
                            log::warn!("Contextual illustration unavailable: {error}");
                            None
                        }
                    };
                    if ticket.complete() {
                        let result = if storage
                            .as_ref()
                            .is_some_and(|generation| generation.ensure_current().is_err())
                        {
                            None
                        } else {
                            result
                        };
                        state.dispatch(Action::Complete { key, result });
                    }
                });
            },
        );
    }
    visible
}
