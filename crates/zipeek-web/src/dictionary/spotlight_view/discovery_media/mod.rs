use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::preferences::{DiscoveryMode, DiscoveryPreferences};
use zipeek_core::Word;
use zipeek_services::image_generation::{DEFAULT_URL, forget_vocabulary_image};
use zipeek_ui::layout::VisualLoad;

use crate::dictionary::{LexicalCriteria, use_word_query_service};
use crate::platform::{service_hooks::use_native_image, storage::use_storage_generation};
use crate::settings::use_preferences_service;
use crate::shared::request_lifecycle::use_request_scope;
use zipeek_plugin_web::contexts::speech::use_speech_service;

mod prepare;
mod state;

use prepare::prepare_media;
pub(super) use state::DiscoveryMedia;
use state::{MediaAction, MediaRequest, MediaState, PreparedMedia};

pub(super) struct DiscoveryMediaBinding {
    pub media: DiscoveryMedia,
    pub generation: Option<u64>,
    pub on_image_status: Callback<VisualLoad>,
}

#[hook]
pub(super) fn use_discovery_media(
    word: &Word,
    sense_order: Option<i32>,
    criteria: &LexicalCriteria,
    preferences: DiscoveryPreferences,
    seed: u64,
) -> DiscoveryMediaBinding {
    let image = use_native_image();
    let speech = use_speech_service();
    let queries = use_word_query_service();
    let storage = use_storage_generation();
    let settings = use_preferences_service();
    let scope = use_request_scope();
    let state = use_reducer_eq(MediaState::default);
    let key = MediaRequest {
        word: word.clone(),
        sense_order,
        criteria: criteria.clone(),
        modes: preferences.modes(seed ^ (word.id.as_i32() as u64).wrapping_mul(0x9e3779b97f4a7c15)),
        endpoint: if image.desktop_mode() {
            DEFAULT_URL.to_owned()
        } else {
            settings.image_server_url()
        },
    };
    {
        let dispatch = state.dispatcher();
        use_effect_with(
            (key.clone(), image.clone(), speech, queries, storage),
            move |(key, image, speech, queries, storage)| {
                if key.modes.first() != Some(&DiscoveryMode::Text) {
                    let ticket = scope.begin();
                    let generation = ticket.id();
                    let key = key.clone();
                    let image = image.clone();
                    let speech = speech.clone();
                    let queries = queries.clone();
                    let storage = storage.clone();
                    spawn_local(async move {
                        let current = || {
                            ticket.is_current()
                                && storage
                                    .as_ref()
                                    .is_none_or(|generation| generation.ensure_current().is_ok())
                        };
                        let Some(media) =
                            prepare_media(&key, &image, &speech, &queries, &current).await
                        else {
                            return;
                        };
                        if current() && ticket.complete() {
                            dispatch.dispatch(MediaAction::Prepared(PreparedMedia {
                                request: key,
                                generation,
                                media,
                            }));
                        }
                    });
                }
                move || scope.invalidate()
            },
        );
    }
    let prepared = state
        .prepared
        .as_ref()
        .filter(|prepared| prepared.request == key);
    let media = if key.modes.first() == Some(&DiscoveryMode::Text) {
        DiscoveryMedia::Text(None)
    } else {
        prepared
            .map(|prepared| prepared.media.clone())
            .unwrap_or(DiscoveryMedia::Preparing)
    };
    let generation = prepared.map(|prepared| prepared.generation);
    let on_image_status = {
        let dispatch = state.dispatcher();
        let media = media.clone();
        Callback::from(move |status: VisualLoad| {
            if status != VisualLoad::Failed {
                return;
            }
            if let (
                Some(generation),
                DiscoveryMedia::Image {
                    request,
                    endpoint,
                    url,
                    ..
                },
            ) = (generation, &media)
            {
                forget_vocabulary_image(&image, endpoint, request, url);
                dispatch.dispatch(MediaAction::ImageFailed(generation));
            }
        })
    };
    DiscoveryMediaBinding {
        media,
        generation,
        on_image_status,
    }
}
