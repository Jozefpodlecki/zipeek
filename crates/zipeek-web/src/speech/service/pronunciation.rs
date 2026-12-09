use std::{cell::Cell, rc::Rc};

use futures::{
    channel::oneshot,
    future::{AbortHandle, Abortable},
};
use wasm_bindgen_futures::spawn_local;
use zipeek_browser::audio::{AudioClips, WaveformPeaks};

use zipeek_application::notifications::SpeechNotification;
use zipeek_application::speech::{NoSpeechProvider, SpeechOperation, TtsProvider};

use super::{PlaybackTicket, SpeechError, SpeechEvent, SpeechMode, SpeechService};
use zipeek_application::speech::{Clip, RecordingAsset};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PronunciationSource {
    Browser,
    Local,
    Recorded,
}

impl PronunciationSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Browser => "browser",
            Self::Local => "local",
            Self::Recorded => "recorded",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PronunciationRequest {
    text: String,
    language: String,
    reading: Option<String>,
}

impl PronunciationRequest {
    fn new(text: &str, language: &str, reading: Option<&str>) -> Result<Self, SpeechError> {
        if text.trim().is_empty() || text.chars().count() > 128 {
            return Err(SpeechError::InvalidText);
        }
        Ok(Self {
            text: text.to_owned(),
            language: language.to_owned(),
            reading: reading.map(str::to_owned),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PronunciationAudio {
    source: PronunciationSource,
    clips: AudioClips,
    waveform: Option<WaveformPeaks>,
    recording_ranges: Vec<Clip>,
}

impl PronunciationAudio {
    async fn prepare(
        source: PronunciationSource,
        clips: AudioClips,
        presentation: PronunciationPresentation,
        recording_ranges: Vec<Clip>,
    ) -> Self {
        let waveform = if presentation == PronunciationPresentation::Waveform {
            match clips.waveform().await {
                Ok(peaks) => Some(peaks),
                Err(error) => {
                    log::warn!("Could not decode pronunciation waveform: {error:?}");
                    None
                }
            }
        } else {
            None
        };
        Self {
            source,
            clips,
            waveform,
            recording_ranges,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum PronunciationPayload {
    Native,
    Audio(PronunciationAudio),
    Silent,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedPronunciation {
    request: Rc<PronunciationRequest>,
    payload: PronunciationPayload,
}

impl PreparedPronunciation {
    pub fn source(&self) -> Option<PronunciationSource> {
        match &self.payload {
            PronunciationPayload::Native => Some(PronunciationSource::Browser),
            PronunciationPayload::Audio(audio) => Some(audio.source),
            PronunciationPayload::Silent => None,
        }
    }

    pub fn waveform(&self) -> Option<&WaveformPeaks> {
        match &self.payload {
            PronunciationPayload::Audio(audio) => audio.waveform.as_ref(),
            PronunciationPayload::Native | PronunciationPayload::Silent => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PronunciationPresentation {
    Playback,
    Waveform,
}

#[derive(Default)]
struct PronunciationPlan(Vec<PronunciationSource>);

impl PronunciationPlan {
    fn take_first(&mut self) -> Option<PronunciationSource> {
        if self.0.is_empty() {
            None
        } else {
            Some(self.0.remove(0))
        }
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

struct ResolvedPronunciation {
    prepared: PreparedPronunciation,
    remaining: PronunciationPlan,
}

pub struct PronunciationPlayback {
    pub ticket: PlaybackTicket,
    completion: oneshot::Receiver<Result<(), SpeechError>>,
}

impl PronunciationPlayback {
    pub async fn completed(self) -> Result<(), SpeechError> {
        self.completion.await.unwrap_or(Err(SpeechError::Cancelled))
    }
}

impl SpeechService {
    fn pronunciation_plan(
        &self,
        request: &PronunciationRequest,
    ) -> Result<PronunciationPlan, SpeechError> {
        let preferred = self
            .preferences
            .read_checked()
            .map_err(SpeechError::Preferences)?
            .tts_provider;
        let browser = self.browser.available(&request.language);
        let mandarin = request.language == "zh-CN";
        let now = self.clock.now_ms();
        let local = mandarin && self.local.available() && now >= self.state.retry_after_ms.get();
        let recorded = mandarin && now >= self.state.recorded_retry_after_ms.get();
        let plan = preferred
            .fallback_order()
            .into_iter()
            .filter_map(|provider| match provider {
                TtsProvider::Browser if browser => Some(PronunciationSource::Browser),
                TtsProvider::Local if local => Some(PronunciationSource::Local),
                TtsProvider::Recorded if recorded => Some(PronunciationSource::Recorded),
                _ => None,
            })
            .collect();
        Ok(PronunciationPlan(plan))
    }

    fn pronunciation_failure(&self, source: PronunciationSource, error: &SpeechError) {
        log::warn!("Pronunciation source {source:?} failed: {error}");
        match source {
            PronunciationSource::Recorded => {
                self.state
                    .recorded_retry_after_ms
                    .set(self.clock.now_ms() + 30_000.0);
                self.recorded.clear_failed_loads();
            }
            PronunciationSource::Local => self
                .state
                .retry_after_ms
                .set(self.clock.now_ms() + 60_000.0),
            PronunciationSource::Browser => {}
        }
    }

    async fn resolve_pronunciation(
        &self,
        request: Rc<PronunciationRequest>,
        mut plan: PronunciationPlan,
        presentation: PronunciationPresentation,
    ) -> Result<ResolvedPronunciation, SpeechError> {
        let mut failure = SpeechError::NoProvider(NoSpeechProvider(SpeechOperation::Playback));
        while let Some(source) = plan.take_first() {
            let result = match source {
                PronunciationSource::Browser => {
                    if self.browser.available(&request.language) {
                        return Ok(ResolvedPronunciation {
                            prepared: PreparedPronunciation {
                                request,
                                payload: PronunciationPayload::Native,
                            },
                            remaining: plan,
                        });
                    }
                    continue;
                }
                PronunciationSource::Recorded => self
                    .recorded
                    .prepare(&request.text, request.reading.as_deref())
                    .await
                    .map_err(SpeechError::RecordedPlayback),
                PronunciationSource::Local => self
                    .local
                    .prepare(&request.text)
                    .await
                    .map(|clips| Some((clips, Vec::new())))
                    .map_err(SpeechError::Local),
            };
            match result {
                Ok(Some((clips, ranges))) => {
                    let audio = PronunciationAudio::prepare(source, clips, presentation, ranges).await;
                    if source == PronunciationSource::Local {
                        self.state.retry_after_ms.set(0.0);
                    }
                    return Ok(ResolvedPronunciation {
                        prepared: PreparedPronunciation {
                            request,
                            payload: PronunciationPayload::Audio(audio),
                        },
                        remaining: plan,
                    });
                }
                Ok(None) => {}
                Err(error) => {
                    self.pronunciation_failure(source, &error);
                    failure = error;
                }
            }
        }
        Err(failure)
    }

    pub async fn prepare_mandarin(
        &self,
        text: &str,
        reading: Option<&str>,
    ) -> Result<PreparedPronunciation, SpeechError> {
        let request = Rc::new(PronunciationRequest::new(text, "zh-CN", reading)?);
        if self.mode == SpeechMode::Silent {
            return Ok(PreparedPronunciation {
                request,
                payload: PronunciationPayload::Silent,
            });
        }
        let plan = self.pronunciation_plan(&request)?;
        self.resolve_pronunciation(request, plan, PronunciationPresentation::Waveform)
            .await
            .map(|result| result.prepared)
    }

    pub fn speak_mandarin(&self, text: &str) -> Result<(), SpeechError> {
        self.speak(text, "zh-CN")
    }

    pub fn speak_mandarin_with_reading(
        &self,
        text: &str,
        reading: &str,
    ) -> Result<(), SpeechError> {
        self.start_pronunciation(text, "zh-CN", Some(reading), None)
    }

    pub fn speak(&self, text: &str, language: &str) -> Result<(), SpeechError> {
        self.start_pronunciation(text, language, None, None)
    }

    pub fn speak_mandarin_tracked(
        &self,
        text: &str,
    ) -> Result<oneshot::Receiver<Result<(), SpeechError>>, SpeechError> {
        let (sender, receiver) = oneshot::channel();
        self.start_pronunciation(text, "zh-CN", None, Some(sender))?;
        Ok(receiver)
    }

    pub fn speak_mandarin_tracked_with_reading(
        &self,
        text: &str,
        reading: &str,
    ) -> Result<PronunciationPlayback, SpeechError> {
        let (sender, receiver) = oneshot::channel();
        self.start_pronunciation(text, "zh-CN", Some(reading), Some(sender))?;
        Ok(PronunciationPlayback {
            ticket: self.state.current_ticket(),
            completion: receiver,
        })
    }

    pub fn inspect_pronunciation(&self, text: &str, reading: Option<&str>) -> Result<PronunciationPlayback, SpeechError> {
        let (sender, completion) = oneshot::channel();
        self.start_pronunciation(text, "zh-CN", reading, Some(sender))?;
        Ok(PronunciationPlayback { ticket: self.state.current_ticket(), completion })
    }

    pub fn recording_ranges(&self, ticket: PlaybackTicket) -> Vec<Clip> {
        if self.state.is_current(ticket) { self.state.recording_ranges.borrow().clone() } else { Vec::new() }
    }

    pub fn play_exact_recording(&self, asset: RecordingAsset) -> PronunciationPlayback {
        let (sender, completion) = oneshot::channel();
        let ticket = self.begin_pronunciation(Some(sender));
        let service = self.clone();
        let (abort, registration) = AbortHandle::new_pair();
        self.state.register_preparation(ticket, abort);
        spawn_local(async move {
            let loaded = Abortable::new(service.recorded.exact_blob(&asset), registration).await;
            if !service.state.is_current(ticket) { return; }
            let result = match loaded {
                Ok(Ok(blob)) => {
                    service.state.source.set(Some(PronunciationSource::Recorded));
                    *service.state.recording_ranges.borrow_mut() = vec![asset.clip()];
                    service.audio_player.play(&blob, || {}).await.map_err(SpeechError::AudioPlayback)
                }
                Ok(Err(error)) => Err(SpeechError::RecordedPlayback(error)),
                Err(_) => Err(SpeechError::Cancelled),
            };
            service.state.complete_playback(ticket, result);
        });
        PronunciationPlayback { ticket, completion }
    }

    pub fn pronunciation_source(&self, ticket: PlaybackTicket) -> Option<PronunciationSource> {
        if self.state.is_current(ticket) {
            self.state.source.get()
        } else {
            None
        }
    }

    fn begin_pronunciation(
        &self,
        completion: Option<oneshot::Sender<Result<(), SpeechError>>>,
    ) -> PlaybackTicket {
        let ticket = self.state.begin_playback(completion);
        self.audio_player.cancel();
        if self.mode != SpeechMode::Silent {
            self.local.cancel();
            self.browser.cancel();
        }
        ticket
    }

    fn start_pronunciation(
        &self,
        text: &str,
        language: &str,
        reading: Option<&str>,
        completion: Option<oneshot::Sender<Result<(), SpeechError>>>,
    ) -> Result<(), SpeechError> {
        let request = Rc::new(PronunciationRequest::new(text, language, reading)?);
        let ticket = self.begin_pronunciation(completion);
        let result = if self.mode == SpeechMode::Silent {
            self.start_prepared(
                PreparedPronunciation {
                    request,
                    payload: PronunciationPayload::Silent,
                },
                PronunciationPlan::default(),
                ticket,
            )
        } else {
            self.pronunciation_plan(&request)
                .and_then(|plan| self.start_candidates(request, plan, ticket))
        };
        if let Err(error) = &result {
            self.state.complete_playback(ticket, Err(error.clone()));
        }
        result
    }

    fn start_candidates(
        &self,
        request: Rc<PronunciationRequest>,
        mut plan: PronunciationPlan,
        ticket: PlaybackTicket,
    ) -> Result<(), SpeechError> {
        if !self.state.is_current(ticket) {
            return Err(SpeechError::Cancelled);
        }
        if plan.0.first() == Some(&PronunciationSource::Browser) {
            plan.take_first();
            return self.start_prepared(
                PreparedPronunciation {
                    request,
                    payload: PronunciationPayload::Native,
                },
                plan,
                ticket,
            );
        }
        if plan.is_empty() {
            return Err(SpeechError::NoProvider(NoSpeechProvider(
                SpeechOperation::Playback,
            )));
        }
        let (abort, registration) = AbortHandle::new_pair();
        self.state.register_preparation(ticket, abort);
        let service = self.clone();
        spawn_local(async move {
            let result = Abortable::new(
                service.resolve_pronunciation(request, plan, PronunciationPresentation::Playback),
                registration,
            )
            .await;
            if !service.state.is_current(ticket) {
                return;
            }
            match result {
                Ok(Ok(resolved)) => {
                    if let Err(error) =
                        service.start_prepared(resolved.prepared, resolved.remaining, ticket)
                    {
                        service.finish_pronunciation(ticket, error);
                    }
                }
                Ok(Err(error)) => service.finish_pronunciation(ticket, error),
                Err(_) => {}
            }
        });
        Ok(())
    }

    pub fn play_prepared(
        &self,
        prepared: &PreparedPronunciation,
    ) -> Result<PronunciationPlayback, SpeechError> {
        let (sender, completion) = oneshot::channel();
        let ticket = self.begin_pronunciation(Some(sender));
        let result = self.start_prepared(prepared.clone(), PronunciationPlan::default(), ticket);
        if let Err(error) = result {
            self.state.complete_playback(ticket, Err(error.clone()));
            return Err(error);
        }
        Ok(PronunciationPlayback { ticket, completion })
    }

    pub fn cancel_pronunciation(&self, ticket: PlaybackTicket) {
        if !self.state.is_current(ticket) {
            return;
        }
        self.state.next_request();
        self.audio_player.cancel();
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
        } else {
            self.browser.cancel();
        }
    }

    fn finish_pronunciation(&self, ticket: PlaybackTicket, error: SpeechError) {
        if self.state.is_current(ticket) {
            log::warn!("Speech unavailable: {error}");
            self.state.complete_playback(ticket, Err(error));
            self.state
                .announce_once(&self.notifications, SpeechNotification::Unavailable);
        }
    }

    fn start_prepared(
        &self,
        prepared: PreparedPronunciation,
        remaining: PronunciationPlan,
        ticket: PlaybackTicket,
    ) -> Result<(), SpeechError> {
        if !self.state.is_current(ticket) {
            return Err(SpeechError::Cancelled);
        }
        self.state.source.set(prepared.source());
        *self.state.recording_ranges.borrow_mut() = match &prepared.payload {
            PronunciationPayload::Audio(audio) => audio.recording_ranges.clone(),
            _ => Vec::new(),
        };
        let PreparedPronunciation { request, payload } = prepared;
        match payload {
            PronunciationPayload::Silent => {
                self.record(SpeechEvent::Cancel);
                self.record(SpeechEvent::Speak {
                    text: request.text.clone(),
                    language: request.language.clone(),
                });
                self.state.complete_playback(ticket, Ok(()));
                Ok(())
            }
            PronunciationPayload::Native => {
                let fallback = if remaining.is_empty() {
                    None
                } else {
                    let service = self.clone();
                    let request = request.clone();
                    let plan = remaining.0.clone();
                    Some(Rc::new(move || {
                        if let Err(error) = service.start_candidates(
                            request.clone(),
                            PronunciationPlan(plan.clone()),
                            ticket,
                        ) {
                            service.finish_pronunciation(ticket, error);
                        }
                    }) as Rc<dyn Fn()>)
                };
                let result = self.browser.speak(
                    &request.text,
                    &request.language,
                    ticket,
                    fallback,
                    &self.notifications,
                    &self.state,
                );
                if result.is_err() && !remaining.is_empty() {
                    self.start_candidates(request, remaining, ticket)
                } else {
                    result
                }
            }
            PronunciationPayload::Audio(audio) => {
                let service = self.clone();
                spawn_local(async move {
                    let started = Cell::new(false);
                    let result = async {
                        for clip in audio.clips.iter() {
                            if !service.state.is_current(ticket) {
                                return Err(SpeechError::Cancelled);
                            }
                            service
                                .audio_player
                                .play(clip, || started.set(true))
                                .await
                                .map_err(SpeechError::AudioPlayback)?;
                        }
                        Ok(())
                    }
                    .await;
                    if !service.state.is_current(ticket) {
                        return;
                    }
                    match result {
                        Ok(()) => service.state.complete_playback(ticket, Ok(())),
                        Err(error) => {
                            service.pronunciation_failure(audio.source, &error);
                            if !started.get() && !remaining.is_empty() {
                                if let Err(error) =
                                    service.start_candidates(request, remaining, ticket)
                                {
                                    service.finish_pronunciation(ticket, error);
                                }
                            } else {
                                service.finish_pronunciation(ticket, error);
                            }
                        }
                    }
                });
                Ok(())
            }
        }
    }
}
