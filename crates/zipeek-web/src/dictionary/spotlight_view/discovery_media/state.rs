use std::rc::Rc;

use yew::Reducible;
use zipeek_application::preferences::DiscoveryMode;
use zipeek_core::Word;
use zipeek_services::image_generation::VocabularyImageRequest;

use crate::dictionary::LexicalCriteria;
use zipeek_services::speech::PreparedPronunciation;

#[derive(Clone, PartialEq)]
pub enum DiscoveryMedia {
    Preparing,
    Text(Option<MediaFallback>),
    Image {
        request: VocabularyImageRequest,
        endpoint: String,
        url: String,
        subject: String,
    },
    Audio(PreparedPronunciation),
}

impl DiscoveryMedia {
    pub fn mode(&self) -> &'static str {
        match self {
            Self::Preparing => "preparing",
            Self::Text(_) => "text",
            Self::Image { .. } => "image",
            Self::Audio(_) => "audio",
        }
    }

    pub fn fallback(&self) -> Option<&'static str> {
        match self {
            Self::Text(Some(reason)) => Some(reason.description()),
            _ => None,
        }
    }

    pub fn reference(&self) -> Option<PreparedPronunciation> {
        match self {
            Self::Audio(audio) => Some(audio.clone()),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MediaFallback {
    SenseUnavailable,
    ImageIneligible,
    ImageBusy,
    ImageFailed,
    ImageDisplayFailed,
    AudioUnavailable,
}

impl MediaFallback {
    fn description(self) -> &'static str {
        match self {
            Self::SenseUnavailable => "No suitable dictionary sense is available for illustration.",
            Self::ImageIneligible => "This meaning is not suitable for illustration.",
            Self::ImageBusy => "Image preparation is busy.",
            Self::ImageFailed => "Image generation is unavailable or failed.",
            Self::ImageDisplayFailed => "The illustration could not be displayed.",
            Self::AudioUnavailable => "Waveform audio is unavailable.",
        }
    }
}

#[derive(Clone, PartialEq)]
pub(super) struct MediaRequest {
    pub(super) word: Word,
    pub(super) sense_order: Option<i32>,
    pub(super) criteria: LexicalCriteria,
    pub(super) modes: Vec<DiscoveryMode>,
    pub(super) endpoint: String,
}

#[derive(Clone, PartialEq)]
pub(super) struct PreparedMedia {
    pub(super) request: MediaRequest,
    pub(super) generation: u64,
    pub(super) media: DiscoveryMedia,
}

#[derive(Clone, Default, PartialEq)]
pub(super) struct MediaState {
    pub(super) prepared: Option<PreparedMedia>,
}

pub(super) enum MediaAction {
    Prepared(PreparedMedia),
    ImageFailed(u64),
}

impl Reducible for MediaState {
    type Action = MediaAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            MediaAction::Prepared(prepared) => Rc::new(Self {
                prepared: Some(prepared),
            }),
            MediaAction::ImageFailed(generation) => {
                let Some(prepared) = self.prepared.as_ref().filter(|prepared| {
                    prepared.generation == generation
                        && matches!(&prepared.media, DiscoveryMedia::Image { .. })
                }) else {
                    return self;
                };
                Rc::new(Self {
                    prepared: Some(PreparedMedia {
                        media: DiscoveryMedia::Text(Some(MediaFallback::ImageDisplayFailed)),
                        ..(*prepared).clone()
                    }),
                })
            }
        }
    }
}
