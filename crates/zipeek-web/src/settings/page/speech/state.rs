use std::rc::Rc;

use zipeek_services::speech::{MicrophoneStatus, SpeechError};
use zipeek_application::speech::PronunciationSource;
use yew::prelude::*;
use zipeek_application::speech::SpeechProvider;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SpeechTestPhase {
    #[default]
    Idle,
    Playback {
        ticket: u64,
    },
    ResolvingRecognition {
        ticket: u64,
    },
    BrowserRecognition {
        ticket: u64,
    },
    LocalMicrophone {
        ticket: u64,
        status: MicrophoneStatus,
    },
}

impl SpeechTestPhase {
    pub fn ticket(self) -> Option<u64> {
        match self {
            Self::Idle => None,
            Self::Playback { ticket }
            | Self::ResolvingRecognition { ticket }
            | Self::BrowserRecognition { ticket }
            | Self::LocalMicrophone { ticket, .. } => Some(ticket),
        }
    }

    pub fn is_idle(self) -> bool {
        matches!(self, Self::Idle)
    }

    pub fn playback_active(self) -> bool {
        matches!(self, Self::Playback { .. })
    }

    pub fn recognition_active(self) -> bool {
        matches!(
            self,
            Self::ResolvingRecognition { .. }
                | Self::BrowserRecognition { .. }
                | Self::LocalMicrophone { .. }
        )
    }

    pub fn recording_ticket(self) -> Option<u64> {
        match self {
            Self::LocalMicrophone {
                ticket,
                status: MicrophoneStatus::Recording(_),
            } => Some(ticket),
            _ => None,
        }
    }

    pub fn microphone_poll_ticket(self) -> Option<u64> {
        match self {
            Self::LocalMicrophone {
                ticket,
                status: MicrophoneStatus::Starting | MicrophoneStatus::Recording(_),
            } => Some(ticket),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpeechSettingsState {
    pub phase: SpeechTestPhase,
    pub tts_feedback: Option<Result<Option<PronunciationSource>, SpeechError>>,
    pub stt_feedback: Option<Result<String, SpeechError>>,
}

pub enum SpeechSettingsAction {
    PlaybackRequested(u64),
    RecognitionRequested(u64),
    RecognitionProviderSelected(u64, SpeechProvider),
    MicrophoneObserved(u64, MicrophoneStatus),
    RecordingStopped(u64),
    PlaybackCompleted(u64, Result<Option<PronunciationSource>, SpeechError>),
    RecognitionCompleted(u64, Result<String, SpeechError>),
    Cancelled(u64),
}

impl Reducible for SpeechSettingsState {
    type Action = SpeechSettingsAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        let phase = self.phase;
        match action {
            SpeechSettingsAction::PlaybackRequested(ticket) if phase.is_idle() => {
                next.phase = SpeechTestPhase::Playback { ticket };
                next.tts_feedback = None;
            }
            SpeechSettingsAction::RecognitionRequested(ticket) if phase.is_idle() => {
                next.phase = SpeechTestPhase::ResolvingRecognition { ticket };
                next.stt_feedback = None;
            }
            SpeechSettingsAction::RecognitionProviderSelected(ticket, provider)
                if phase.recognition_active() && phase.ticket() == Some(ticket) =>
            {
                next.phase = match provider {
                    SpeechProvider::Browser => SpeechTestPhase::BrowserRecognition { ticket },
                    SpeechProvider::Local => SpeechTestPhase::LocalMicrophone {
                        ticket,
                        status: MicrophoneStatus::Starting,
                    },
                };
            }
            SpeechSettingsAction::MicrophoneObserved(ticket, status)
                if phase.microphone_poll_ticket() == Some(ticket) =>
            {
                if status == MicrophoneStatus::Starting {
                    return self;
                }
                next.phase = SpeechTestPhase::LocalMicrophone { ticket, status };
            }
            SpeechSettingsAction::RecordingStopped(ticket)
                if phase.recording_ticket() == Some(ticket) =>
            {
                next.phase = SpeechTestPhase::LocalMicrophone {
                    ticket,
                    status: MicrophoneStatus::Processing,
                };
            }
            SpeechSettingsAction::PlaybackCompleted(ticket, result)
                if phase.playback_active() && phase.ticket() == Some(ticket) =>
            {
                next.phase = SpeechTestPhase::Idle;
                next.tts_feedback = Some(result);
            }
            SpeechSettingsAction::RecognitionCompleted(ticket, result)
                if phase.recognition_active() && phase.ticket() == Some(ticket) =>
            {
                next.phase = SpeechTestPhase::Idle;
                next.stt_feedback = Some(result);
            }
            SpeechSettingsAction::Cancelled(ticket) if phase.ticket() == Some(ticket) => {
                next.phase = SpeechTestPhase::Idle;
            }
            _ => return self,
        }
        if next == *self { self } else { Rc::new(next) }
    }
}
