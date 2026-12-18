use crate::{
    platform::service_hooks::use_native_image, settings::use_preferences_service,
    shared::request_lifecycle::use_request_scope,
};
use std::{collections::BTreeMap, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_exercises::local_quiz::QuizRound;
use zipeek_services::image_generation::{self, VocabularyImageAdmission, VocabularyImageRequest};

#[derive(Clone, PartialEq, Eq)]
pub enum ImagePreparation {
    Preparing { completed: usize, total: usize },
    Ready(BTreeMap<i32, String>),
    Failed(String),
}

#[hook]
pub fn use_quiz_images(
    round: Rc<QuizRound>,
    admitted: bool,
) -> (ImagePreparation, Callback<MouseEvent>, u32) {
    let image = use_native_image();
    let preferences = use_preferences_service();
    let endpoint = if image.desktop_mode() {
        image_generation::DEFAULT_URL.to_owned()
    } else {
        preferences.image_server_url()
    };
    let scope = use_request_scope();
    let retry = use_state_eq(|| 0u32);
    let snapshot = use_state_eq(|| None);
    let key = (round.clone(), endpoint, *retry, admitted);
    {
        let snapshot = snapshot.clone();
        let scope = scope.clone();
        use_effect_with((key.clone(), image), move |(key, image)| {
            let (round, endpoint, retry, admitted) = key;
            let refresh = *retry > 0;
            let words = round.image_words().into_iter().cloned().collect::<Vec<_>>();
            if *admitted && !words.is_empty() {
                let ticket = scope.begin();
                let key = key.clone();
                let endpoint = endpoint.clone();
                let image = image.clone();
                let snapshot = snapshot.clone();
                spawn_local(async move {
                    let total = words.len();
                    let mut urls = BTreeMap::new();
                    for word in words {
                        if !ticket.is_current() {
                            return;
                        }
                        snapshot.set(Some((
                            key.clone(),
                            ImagePreparation::Preparing {
                                completed: urls.len(),
                                total,
                            },
                        )));
                        let result = match (word.sense_id, word.visual_prompt()) {
                            (Some(sense_id), Some(prompt)) => image_generation::resolve_vocabulary(
                                &image,
                                &endpoint,
                                &VocabularyImageRequest {
                                    entry_id: word.id,
                                    sense_id,
                                    prompt,
                                    representation_id: word.assessed.as_ref().map(|visual| visual.representation_id.clone()),
                                },
                                VocabularyImageAdmission::Essential,
                                refresh,
                            )
                            .await
                            .map_err(|error| error.to_string())
                            .and_then(|url| {
                                url.ok_or_else(|| "Illustration unavailable".to_owned())
                            }),
                            _ => Err("No eligible visual sense".to_owned()),
                        };
                        if !ticket.is_current() {
                            return;
                        }
                        match result {
                            Ok(url) => {
                                urls.insert(word.id, url);
                            }
                            Err(error) => {
                                if ticket.complete() {
                                    snapshot.set(Some((key, ImagePreparation::Failed(error))));
                                }
                                return;
                            }
                        }
                    }
                    if ticket.complete() {
                        snapshot.set(Some((key, ImagePreparation::Ready(urls))));
                    }
                });
            }
            move || scope.invalidate()
        });
    }
    let state = if !round.format.needs_image() {
        ImagePreparation::Ready(BTreeMap::new())
    } else {
        snapshot
            .as_ref()
            .filter(|(identity, _)| identity == &key)
            .map(|(_, state)| state.clone())
            .unwrap_or(ImagePreparation::Preparing {
                completed: 0,
                total: round.image_words().len(),
            })
    };
    let revision = *retry;
    let on_retry = Callback::from(move |_: MouseEvent| retry.set(retry.wrapping_add(1)));
    (state, on_retry, revision)
}
