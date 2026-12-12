use std::rc::Rc;
use yew::Reducible;
use zipeek_browser::local_speech::SpeechPlayback;
use zipeek_core::{Hsk3Level, HskLevel, Word, WordId};

use crate::dictionary::{LexicalCriteria, PronunciationEligibility};
use zipeek_services::dictionary::DbError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordingId(pub(super) u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecordingStage {
    Idle,
    Recording,
    Recognizing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TargetMode {
    Vocabulary,
    Sentence,
    Live,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Playback {
    None,
    Reference(Option<SpeechPlayback>),
    Recording(Option<SpeechPlayback>),
}

impl Playback {
    pub fn is_reference(self) -> bool {
        matches!(self, Self::Reference(_))
    }

    pub fn is_recording(self) -> bool {
        matches!(self, Self::Recording(_))
    }

    pub fn handle(self) -> Option<SpeechPlayback> {
        match self {
            Self::Reference(handle) | Self::Recording(handle) => handle,
            Self::None => None,
        }
    }

    fn started(self, handle: SpeechPlayback) -> Self {
        match self {
            Self::Reference(None) => Self::Reference(Some(handle)),
            Self::Recording(None) => Self::Recording(Some(handle)),
            _ => self,
        }
    }
}

#[derive(Clone)]
pub enum VocabularyTarget {
    Pending { previous: Option<WordId> },
    Ready(Word),
    Empty,
    Failed(Rc<DbError>),
}

impl PartialEq for VocabularyTarget {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Pending { previous: a }, Self::Pending { previous: b }) => a == b,
            (Self::Ready(a), Self::Ready(b)) => a == b,
            (Self::Empty, Self::Empty) => true,
            (Self::Failed(a), Self::Failed(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl VocabularyTarget {
    pub fn is_pending(&self) -> bool {
        matches!(self, Self::Pending { .. })
    }

    pub fn selected(&self) -> Option<&Word> {
        match self {
            Self::Ready(word) => Some(word),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct RecordState {
    pub(super) mode: TargetMode,
    pub(super) sentence: String,
    pub(super) criteria: LexicalCriteria,
    pub(super) eligibility: PronunciationEligibility,
    pub(super) vocabulary: VocabularyTarget,
    pub(super) selection_revision: u64,
    pub(super) error: Option<String>,
    pub(super) transcript: Option<String>,
    pub(super) playback: Playback,
    pub(super) stage: RecordingStage,
    pub(super) recording_id: Option<RecordingId>,
}

impl Default for RecordState {
    fn default() -> Self {
        Self {
            mode: TargetMode::Vocabulary,
            sentence: String::new(),
            criteria: LexicalCriteria {
                hsk: Some(HskLevel::Hsk3(Hsk3Level::One)),
                ..Default::default()
            },
            eligibility: PronunciationEligibility::default(),
            vocabulary: VocabularyTarget::Pending { previous: None },
            selection_revision: 0,
            error: None,
            transcript: None,
            playback: Playback::None,
            stage: RecordingStage::Idle,
            recording_id: None,
        }
    }
}

pub enum RecordAction {
    ChangeMode(TargetMode),
    ChangeSentence(String),
    ChangeCriteria(LexicalCriteria),
    ChangeEligibility(PronunciationEligibility),
    VocabularyLoaded(u64, Result<Option<Word>, DbError>),
    NextWord,
    BeginPlayback(Playback),
    PlaybackStarted(SpeechPlayback),
    EndPlayback(Option<String>),
    BeginRecording,
    Recognizing,
    CompleteRecording {
        transcript: Result<String, String>,
        recording_id: Option<RecordingId>,
    },
    Cancel,
    Error(String),
}

impl Reducible for RecordState {
    type Action = RecordAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            RecordAction::ChangeMode(mode) => {
                if next.mode == mode {
                    return self;
                }
                next.mode = mode;
                next.clear_speech();
            }
            RecordAction::ChangeSentence(sentence) => {
                next.sentence = sentence;
                next.clear_speech();
            }
            RecordAction::ChangeCriteria(criteria) => {
                if next.criteria == criteria || next.mode != TargetMode::Vocabulary {
                    return self;
                }
                next.criteria = criteria;
                next.request_word();
            }
            RecordAction::ChangeEligibility(eligibility) => {
                if next.eligibility == eligibility || next.mode != TargetMode::Vocabulary {
                    return self;
                }
                next.eligibility = eligibility;
                next.request_word();
            }
            RecordAction::VocabularyLoaded(revision, result) => {
                if revision != next.selection_revision
                    || next.mode != TargetMode::Vocabulary
                    || !next.vocabulary.is_pending()
                {
                    return self;
                }
                next.vocabulary = match result {
                    Ok(Some(word)) => VocabularyTarget::Ready(word),
                    Ok(None) => VocabularyTarget::Empty,
                    Err(error) => VocabularyTarget::Failed(Rc::new(error)),
                };
            }
            RecordAction::NextWord => {
                if next.mode != TargetMode::Vocabulary || next.vocabulary.is_pending() {
                    return self;
                }
                next.request_word();
            }
            RecordAction::BeginPlayback(kind) => {
                if next.stage == RecordingStage::Idle {
                    next.playback = kind;
                    next.error = None;
                }
            }
            RecordAction::PlaybackStarted(handle) => {
                next.playback = next.playback.started(handle);
            }
            RecordAction::EndPlayback(error) => {
                next.playback = Playback::None;
                next.error = error;
            }
            RecordAction::BeginRecording => {
                next.clear_speech();
                next.stage = RecordingStage::Recording;
            }
            RecordAction::Recognizing => {
                if next.stage == RecordingStage::Recording {
                    next.stage = RecordingStage::Recognizing;
                }
            }
            RecordAction::CompleteRecording {
                transcript,
                recording_id,
            } => {
                next.stage = RecordingStage::Idle;
                next.recording_id = recording_id;
                match transcript {
                    Ok(value) => next.transcript = Some(value),
                    Err(error) => next.error = Some(error),
                }
            }
            RecordAction::Cancel => {
                next.playback = Playback::None;
                next.stage = RecordingStage::Idle;
            }
            RecordAction::Error(error) => next.error = Some(error),
        }
        Rc::new(next)
    }
}

impl RecordState {
    pub fn target(&self) -> Option<&str> {
        match self.mode {
            TargetMode::Vocabulary => self
                .vocabulary
                .selected()
                .map(|word| word.simplified.as_str()),
            TargetMode::Live => None,
            TargetMode::Sentence => {
                let text = self.sentence.trim();
                if text.is_empty() { None } else { Some(text) }
            }
        }
    }

    fn request_word(&mut self) {
        let previous = match &self.vocabulary {
            VocabularyTarget::Pending { previous } => *previous,
            VocabularyTarget::Ready(word) => Some(word.id),
            VocabularyTarget::Empty | VocabularyTarget::Failed(_) => None,
        };
        self.vocabulary = VocabularyTarget::Pending { previous };
        self.selection_revision = self.selection_revision.wrapping_add(1);
        self.clear_speech();
    }

    fn clear_speech(&mut self) {
        self.transcript = None;
        self.error = None;
        self.playback = Playback::None;
        self.stage = RecordingStage::Idle;
        self.recording_id = None;
    }
}
