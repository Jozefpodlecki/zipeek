use zipeek_application::preferences::{DiscoveryMode, DiscoveryScene};
use zipeek_services::image::ImageService;
use zipeek_services::image_generation::{
    VocabularyImageAdmission, VocabularyImageRequest, resolve_vocabulary,
};

use crate::dictionary::WordQueryService;
use zipeek_services::speech::SpeechService;

use super::state::{DiscoveryMedia, MediaFallback, MediaRequest};

pub(super) async fn prepare_media(
    key: &MediaRequest,
    image: &ImageService,
    speech: &SpeechService,
    queries: &WordQueryService,
    current: &impl Fn() -> bool,
) -> Option<DiscoveryMedia> {
    let mut media = DiscoveryMedia::Text(None);
    for mode in &key.modes {
        if !current() {
            return None;
        }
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
                let scene = glosses
                    .iter()
                    .filter(|gloss| gloss.sense_order == sense_order)
                    .find_map(|gloss| {
                        DiscoveryScene::for_gloss(&gloss.gloss, &gloss.parts_of_speech)
                            .map(|scene| (gloss.sense_id, scene))
                    });
                let Some((sense_id, scene)) = scene else {
                    log::debug!("Discover: selected sense is not illustratable");
                    media = DiscoveryMedia::Text(Some(MediaFallback::ImageIneligible));
                    continue;
                };
                if !current() {
                    return None;
                }
                let request = VocabularyImageRequest {
                    entry_id: key.word.id.as_i32(),
                    sense_id,
                    prompt: scene.prompt,
                };
                match resolve_vocabulary(
                    image,
                    &key.endpoint,
                    &request,
                    VocabularyImageAdmission::Optional,
                    false,
                )
                .await
                {
                    Ok(Some(url)) => {
                        return Some(DiscoveryMedia::Image {
                            request,
                            endpoint: key.endpoint.clone(),
                            url,
                            subject: scene.subject,
                        });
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
                let reading = key
                    .word
                    .pinyin_numeric
                    .as_deref()
                    .or(Some(key.word.pinyin.as_str()));
                match speech
                    .prepare_optional_mandarin(&key.word.simplified, reading)
                    .await
                {
                    Ok(Some(audio)) if audio.waveform().is_some() => {
                        return Some(DiscoveryMedia::Audio(audio));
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
    Some(media)
}
