use crate::contexts::notifications::use_notification_service;
use crate::contexts::speech::use_speech_service;
use zipeek_services::speech::{PreparedPronunciation, PronunciationDownloadError, SpeechService};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::overlay::ContextMenuItem;

#[derive(Clone, PartialEq)]
pub enum DownloadTarget {
    Mandarin {
        hanzi: AttrValue,
        pinyin: Option<AttrValue>,
    },
    Prepared(PreparedPronunciation),
}

impl DownloadTarget {
    fn available(&self, speech: &SpeechService) -> bool {
        match self {
            Self::Mandarin { hanzi, pinyin } => {
                speech.can_download_mandarin(hanzi, pinyin.as_deref())
            }
            Self::Prepared(pronunciation) => pronunciation.can_download(),
        }
    }

    async fn download(&self, speech: &SpeechService) -> Result<(), PronunciationDownloadError> {
        match self {
            Self::Mandarin { hanzi, pinyin } => {
                speech.download_mandarin(hanzi, pinyin.as_deref()).await
            }
            Self::Prepared(pronunciation) => speech.download_prepared(pronunciation).await,
        }
    }
}

#[hook]
pub fn use_download_item(target: DownloadTarget) -> ContextMenuItem {
    let speech = use_speech_service();
    let notifications = use_notification_service();
    let pending = use_state_eq(|| false);
    let available = target.available(&speech);
    let on_download = {
        let pending = pending.clone();
        Callback::from(move |()| {
            if *pending {
                return;
            }
            pending.set(true);
            let target = target.clone();
            let speech = speech.clone();
            let notifications = notifications.clone();
            let pending = pending.clone();
            spawn_local(async move {
                let result = target.download(&speech).await;
                pending.set(false);
                match result {
                    Ok(()) => notifications.success("Audio download initiated"),
                    Err(error) => notifications.error(format!("Audio download failed: {error}")),
                }
            });
        })
    };
    let item = ContextMenuItem::new("Download audio", IconData::LUCIDE_DOWNLOAD, on_download);
    if *pending {
        item.unavailable("Audio download in progress")
    } else if !available {
        item.unavailable("This pronunciation source does not provide a downloadable audio file")
    } else {
        item
    }
}
