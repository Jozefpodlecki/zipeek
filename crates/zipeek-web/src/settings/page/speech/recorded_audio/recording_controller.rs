use crate::platform::browser::use_browser_document;
use crate::platform::service_hooks::use_native_file_export;
use zipeek_plugin_web::contexts::notifications::use_notification_service;
use zipeek_services::speech::{PlaybackTicket, SpeechError};
use zipeek_application::speech::RecordingAsset;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::audio::{AudioDecoder, DecodedAudioMetadata};
use zipeek_services::file_export::FileExportService;

#[derive(Clone, PartialEq)]
pub enum MetadataState {
    Unchecked,
    Loaded(Result<DecodedAudioMetadata, String>),
}

#[derive(Clone, PartialEq, Eq)]
enum Operation {
    Exact,
    Normal(Option<String>),
    Export,
    Decode,
}

#[derive(Clone, PartialEq, Eq)]
struct Pending {
    revision: u64,
    operation: Operation,
}

#[derive(Clone, PartialEq)]
struct RowState {
    expanded: bool,
    reading: String,
    revision: u64,
    pending: Option<Pending>,
    metadata: MetadataState,
    report: Option<String>,
    playback_details: Option<PlaybackDetails>,
}

impl Default for RowState {
    fn default() -> Self {
        Self {
            expanded: false,
            reading: String::new(),
            revision: 0,
            pending: None,
            metadata: MetadataState::Unchecked,
            report: None,
            playback_details: None,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct PlaybackDetails {
    pub provider: String,
    pub ranges: String,
}

enum Completion {
    Playback {
        error: Option<String>,
        details: Option<PlaybackDetails>,
    },
    Export,
    Decode(Result<DecodedAudioMetadata, String>),
}

enum Action {
    Toggle,
    SelectReading(String),
    Begin(Operation),
    Stop,
    Complete(u64, Completion),
}

impl Reducible for RowState {
    type Action = Action;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::Toggle => next.expanded = !next.expanded,
            Action::SelectReading(reading) if next.pending.is_none() => next.reading = reading,
            Action::Begin(operation) if next.pending.is_none() => {
                let Some(revision) = next.revision.checked_add(1) else {
                    return self;
                };
                next.revision = revision;
                if matches!(&operation, Operation::Exact | Operation::Normal(_)) {
                    next.report = None;
                    next.playback_details = None;
                }
                next.pending = Some(Pending {
                    revision,
                    operation,
                });
            }
            Action::Stop
                if next.pending.as_ref().is_some_and(|pending| {
                    matches!(&pending.operation, Operation::Exact | Operation::Normal(_))
                }) =>
            {
                next.pending = None;
                next.report = None;
            }
            Action::Complete(revision, completion)
                if next
                    .pending
                    .as_ref()
                    .is_some_and(|pending| pending.revision == revision) =>
            {
                next.pending = None;
                match completion {
                    Completion::Playback { error, details } => {
                        next.report = error;
                        next.playback_details = details;
                    }
                    Completion::Export => {}
                    Completion::Decode(result) => next.metadata = MetadataState::Loaded(result),
                }
            }
            _ => return self,
        }
        Rc::new(next)
    }
}

#[derive(Clone)]
pub struct RecordingController {
    state: UseReducerHandle<RowState>,
    asset: RecordingAsset,
}

impl RecordingController {
    pub fn expanded(&self) -> bool {
        self.state.expanded
    }
    pub fn reading(&self) -> &str {
        &self.state.reading
    }
    pub fn report(&self) -> Option<&str> {
        self.state.report.as_deref()
    }
    pub fn playback_details(&self) -> Option<&PlaybackDetails> {
        self.state.playback_details.as_ref()
    }
    pub fn metadata(&self) -> &MetadataState {
        &self.state.metadata
    }
    pub fn busy(&self) -> bool {
        self.state.pending.is_some()
    }
    pub fn playing(&self) -> bool {
        self.state.pending.as_ref().is_some_and(|pending| {
            matches!(&pending.operation, Operation::Exact | Operation::Normal(_))
        })
    }
    pub fn decoding(&self) -> bool {
        self.state
            .pending
            .as_ref()
            .is_some_and(|pending| pending.operation == Operation::Decode)
    }
    pub fn toggle_details(&self) {
        self.state.dispatch(Action::Toggle);
    }
    pub fn select_reading(&self, reading: String) {
        if reading.is_empty() || self.asset.readings().contains(&reading) {
            self.state.dispatch(Action::SelectReading(reading));
        }
    }
    pub fn play_exact(&self) {
        self.state.dispatch(Action::Begin(Operation::Exact));
    }
    pub fn play_normal(&self) {
        if self.asset.is_syllable() {
            return;
        }
        let reading = if !self.state.reading.is_empty() {
            Some(self.state.reading.clone())
        } else if self.asset.readings().len() == 1 {
            self.asset.readings().first().cloned()
        } else {
            None
        };
        self.state
            .dispatch(Action::Begin(Operation::Normal(reading)));
    }
    pub fn stop(&self) {
        self.state.dispatch(Action::Stop);
    }
    pub fn export(&self) {
        self.state.dispatch(Action::Begin(Operation::Export));
    }
    pub fn decode(&self) {
        self.state.dispatch(Action::Begin(Operation::Decode));
    }
}

#[hook]
pub fn use_recording_controller(asset: &RecordingAsset) -> RecordingController {
    let speech = use_speech_service();
    let notifications = use_notification_service();
    let document = use_browser_document();
    let native = use_native_file_export();
    let state = use_reducer_eq(RowState::default);
    {
        let state = state.clone();
        let should_decode =
            state.expanded && state.pending.is_none() && state.metadata == MetadataState::Unchecked;
        use_effect_with(should_decode, move |should_decode| {
            if *should_decode {
                state.dispatch(Action::Begin(Operation::Decode));
            }
        });
    }
    {
        let state = state.clone();
        let export = FileExportService::new(document, native);
        use_effect_with(
            (asset.clone(), state.pending.clone()),
            move |(asset, pending)| {
                let active = Rc::new(Cell::new(true));
                let ticket = Rc::new(Cell::new(None::<PlaybackTicket>));
                if let Some(pending) = pending {
                    let revision = pending.revision;
                    let asset = asset.clone();
                    let operation = pending.operation.clone();
                    let speech = speech.clone();
                    let active = active.clone();
                    let ticket = ticket.clone();
                    let state = state.clone();
                    spawn_local(async move {
                        if !active.get() {
                            return;
                        }
                        let completion = match operation {
                            operation @ (Operation::Exact | Operation::Normal(_)) => {
                                let normal = matches!(&operation, Operation::Normal(_));
                                let playback = match operation {
                                    Operation::Exact => {
                                        Ok(speech.play_exact_recording(asset.clone()))
                                    }
                                    Operation::Normal(reading) => speech
                                        .inspect_pronunciation(asset.key(), reading.as_deref()),
                                    _ => unreachable!(),
                                };
                                match playback {
                                    Ok(playback) => {
                                        let current = playback.ticket;
                                        ticket.set(Some(current));
                                        let result = playback.completed().await;
                                        ticket.set(None);
                                        let provider = speech
                                            .pronunciation_source(current)
                                            .map(|source| source.as_str())
                                            .unwrap_or("none");
                                        let ranges = speech
                                            .recording_ranges(current)
                                            .iter()
                                            .map(|[offset, length]| format!("{offset}+{length}"))
                                            .collect::<Vec<_>>()
                                            .join(", ");
                                        let error = match result {
                                            Ok(()) | Err(SpeechError::Cancelled) => None,
                                            Err(error) => Some(format!("Playback failed: {error}")),
                                        };
                                        let details = normal.then(|| PlaybackDetails {
                                            provider: provider.to_owned(),
                                            ranges,
                                        });
                                        Completion::Playback { error, details }
                                    }
                                    Err(error) => Completion::Playback {
                                        error: Some(format!("Playback failed: {error}")),
                                        details: None,
                                    },
                                }
                            }
                            Operation::Export => {
                                let result = speech.recording_blob(&asset).await;
                                if !active.get() {
                                    return;
                                }
                                match result.and_then(|blob| {
                                    export
                                        .browser_blob(&blob, &asset.filename())
                                        .map_err(|error| error.to_string())
                                }) {
                                    Ok(()) => notifications.success("Recording download initiated"),
                                    Err(error) => notifications.error(error),
                                }
                                Completion::Export
                            }
                            Operation::Decode => {
                                let result = match speech.recording_blob(&asset).await {
                                    Ok(blob) => AudioDecoder::inspect(&blob)
                                        .await
                                        .map_err(|error| format!("Audio decode failed: {error:?}")),
                                    Err(error) => Err(error),
                                };
                                Completion::Decode(result)
                            }
                        };
                        if active.get() {
                            state.dispatch(Action::Complete(revision, completion));
                        }
                    });
                }
                move || {
                    active.set(false);
                    if let Some(ticket) = ticket.take() {
                        speech.cancel_pronunciation(ticket);
                    }
                }
            },
        );
    }
    RecordingController {
        state,
        asset: asset.clone(),
    }
}
