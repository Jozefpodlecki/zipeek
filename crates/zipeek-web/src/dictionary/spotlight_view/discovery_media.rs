use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_application::preferences::{DiscoveryMode, DiscoveryPreferences, DiscoveryScene};
use zipeek_core::Word;
use zipeek_services::image_generation::{self, VocabularyImageAdmission, VocabularyImageRequest};

use crate::{dictionary::{LexicalCriteria, use_word_query_service}, platform::{service_hooks::use_native_image, storage::use_storage_generation}, settings::use_preferences_service, shared::request_lifecycle::use_request_scope, speech::{PreparedPronunciation, use_speech_service}};

#[derive(Clone, PartialEq)]
pub(super) enum DiscoveryMedia {
    Preparing,
    Text(Option<MediaFallback>),
    Image { request: VocabularyImageRequest, endpoint: String, url: String, subject: String },
    Audio(PreparedPronunciation),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MediaFallback {
    SenseUnavailable,
    ImageIneligible,
    ImageBusy,
    ImageFailed,
    AudioUnavailable,
}

impl MediaFallback {
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::SenseUnavailable => "No suitable dictionary sense is available for illustration.",
            Self::ImageIneligible => "This meaning is not suitable for illustration.",
            Self::ImageBusy => "Image preparation is busy.",
            Self::ImageFailed => "Image generation is unavailable or failed.",
            Self::AudioUnavailable => "Waveform audio is unavailable.",
        }
    }
}

#[derive(Clone, PartialEq)]
struct MediaRequest {
    word: Word,
    sense_order: Option<i32>,
    criteria: LexicalCriteria,
    modes: Vec<DiscoveryMode>,
    endpoint: String,
}

#[hook]
pub(super) fn use_discovery_media(word: &Word, sense_order: Option<i32>, criteria: &LexicalCriteria, preferences: DiscoveryPreferences, seed: u64) -> DiscoveryMedia {
    let image = use_native_image();
    let speech = use_speech_service();
    let queries = use_word_query_service();
    let storage = use_storage_generation();
    let settings = use_preferences_service();
    let scope = use_request_scope();
    let snapshot = use_state_eq(|| None::<(MediaRequest, DiscoveryMedia)>);
    let key = MediaRequest {
        word: word.clone(), sense_order, criteria: criteria.clone(),
        modes: preferences.modes(seed ^ (word.id.as_i32() as u64).wrapping_mul(0x9e3779b97f4a7c15)),
        endpoint: if image.desktop_mode() { image_generation::DEFAULT_URL.to_owned() } else { settings.image_server_url() },
    };
    {
        let snapshot = snapshot.clone();
        let scope = scope.clone();
        use_effect_with((key.clone(), image, speech, queries, storage), move |(key, image, speech, queries, storage)| {
            if key.modes.first() != Some(&DiscoveryMode::Text) {
                let ticket = scope.begin();
                let (key, image, speech, queries, storage) = (key.clone(), image.clone(), speech.clone(), queries.clone(), storage.clone());
                let snapshot = snapshot.clone();
                spawn_local(async move {
                    let current = || ticket.is_current() && storage.as_ref().is_none_or(|generation| generation.ensure_current().is_ok());
                    let mut media = DiscoveryMedia::Text(None);
                    for mode in &key.modes {
                        if !current() { return; }
                        match mode {
                            DiscoveryMode::Text => break,
                            DiscoveryMode::Image => {
                                let Some(sense_order) = key.sense_order else {
                                    media = DiscoveryMedia::Text(Some(MediaFallback::SenseUnavailable));
                                    continue;
                                };
                                let Ok(glosses) = queries.lexical_glosses(key.word.id, &key.criteria).await else {
                                    media = DiscoveryMedia::Text(Some(MediaFallback::SenseUnavailable));
                                    continue;
                                };
                                let Some((sense_id, scene)) = glosses.iter().filter(|gloss| gloss.sense_order == sense_order).find_map(|gloss| DiscoveryScene::for_gloss(&gloss.gloss, &gloss.parts_of_speech).map(|scene| (gloss.sense_id, scene))) else {
                                    log::debug!("Discover: selected sense is not illustratable");
                                    media = DiscoveryMedia::Text(Some(MediaFallback::ImageIneligible));
                                    continue;
                                };
                                if !current() { return; }
                                let request = VocabularyImageRequest { entry_id: key.word.id.as_i32(), sense_id, prompt: scene.prompt };
                                match image_generation::resolve_vocabulary(&image, &key.endpoint, &request, VocabularyImageAdmission::Optional, false).await {
                                    Ok(Some(url)) => {
                                        media = DiscoveryMedia::Image { request, endpoint: key.endpoint.clone(), url, subject: scene.subject };
                                        break;
                                    }
                                    Ok(None) => {
                                        log::debug!("Discover: image admission busy");
                                        media = DiscoveryMedia::Text(Some(MediaFallback::ImageBusy));
                                    }
                                    Err(error) => {
                                        log::warn!("Discover illustration failed: {error}");
                                        media = DiscoveryMedia::Text(Some(MediaFallback::ImageFailed));
                                    }
                                }
                            }
                            DiscoveryMode::Audio => {
                                match speech.prepare_optional_mandarin(&key.word.simplified, key.word.pinyin_numeric.as_deref().or(Some(key.word.pinyin.as_str()))).await {
                                    Ok(Some(audio)) if audio.waveform().is_some() => {
                                        media = DiscoveryMedia::Audio(audio);
                                        break;
                                    }
                                    Err(error) => log::debug!("Discover waveform unavailable: {error}"),
                                    _ => {}
                                }
                                if matches!(&media, DiscoveryMedia::Text(None)) {
                                    media = DiscoveryMedia::Text(Some(MediaFallback::AudioUnavailable));
                                }
                            }
                        }
                    }
                    if current() && ticket.complete() { snapshot.set(Some((key, media))); }
                });
            }
            move || scope.invalidate()
        });
    }
    if key.modes.first() == Some(&DiscoveryMode::Text) { DiscoveryMedia::Text(None) }
    else { snapshot.as_ref().filter(|(request, _)| request == &key).map(|(_, media)| media.clone()).unwrap_or(DiscoveryMedia::Preparing) }
}
