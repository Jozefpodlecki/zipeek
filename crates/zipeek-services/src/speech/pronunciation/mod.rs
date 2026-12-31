mod download;
mod regeneration;

pub use download::PronunciationDownloadError;

use std::{cell::Cell, rc::Rc};

use futures::{
    channel::oneshot,
    future::{AbortHandle, Abortable},
};
use wasm_bindgen_futures::spawn_local;
use zipeek_browser::audio::*;
use zipeek_browser::local_speech::{self, AcousticMeasurements};

use zipeek_application::notifications::SpeechNotification;

use super::*;

#[derive(Clone, Debug, PartialEq)]
struct PronunciationAudio {
    source: PronunciationSource,
    clips: AudioClips,
    waveform: Option<WaveformPeaks>,
    recording_ranges: Vec<Clip>,
    reference_readings: Vec<String>,
}

impl PronunciationAudio {
    async fn prepare(
        source: PronunciationSource,
        clips: AudioClips,
        presentation: PronunciationRequirement,
        recording_ranges: Vec<Clip>,
    ) -> Self {
        let waveform = if presentation.prepares_waveform() {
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
            reference_readings: Vec::new(),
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

    pub(super) fn matches_target(&self, target: &PronunciationRequest) -> bool {
        self.request.as_ref() == target
    }

    pub(super) fn is_continuous_reference(&self) -> bool {
        matches!(&self.payload, PronunciationPayload::Audio(audio) if audio.clips.iter().count() == 1)
    }

    pub(super) async fn acoustic_measurements(
        &self,
    ) -> Result<Option<AcousticMeasurements>, SpeechError> {
        let PronunciationPayload::Audio(audio) = &self.payload else {
            return Ok(None);
        };
        let mut clips = audio.clips.iter();
        let Some(clip) = clips.next() else {
            return Ok(None);
        };
        if clips.next().is_some() {
            return Ok(None);
        }
        local_speech::analyze_reference_clip(clip)
            .await
            .map(Some)
            .map_err(SpeechError::Local)
    }

    pub(super) fn assessment_references(&self) -> Option<Vec<(String, Blob)>> {
        let PronunciationPayload::Audio(audio) = &self.payload else {
            return None;
        };
        if audio.reference_readings.is_empty()
            || audio.reference_readings.len() != audio.clips.iter().count()
        {
            return None;
        }
        Some(
            audio
                .reference_readings
                .iter()
                .cloned()
                .zip(audio.clips.iter().cloned())
                .collect(),
        )
    }

    pub fn waveform(&self) -> Option<&WaveformPeaks> {
        match &self.payload {
            PronunciationPayload::Audio(audio) => audio.waveform.as_ref(),
            PronunciationPayload::Native | PronunciationPayload::Silent => None,
        }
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
        let preferred = self.preferences.read_checked()?.tts_provider;
        let browser = self.browser.available(request.language());
        let now = self.clock.now_ms();
        let local = request.language() == "zh-CN" && self.local.available();
        Ok(self.state.pronunciation_retry.get().plan(
            preferred,
            request.language(),
            browser,
            local,
            now,
        ))
    }

    fn pronunciation_failure(&self, source: PronunciationSource, error: &SpeechError) {
        log::warn!("Pronunciation source {source:?} failed: {error}");
        let mut retry = self.state.pronunciation_retry.get();
        retry.failed(source, self.clock.now_ms());
        self.state.pronunciation_retry.set(retry);
        if source == PronunciationSource::Recorded {
            self.recorded.clear_failed_loads();
        }
    }

    async fn resolve_pronunciation(
        &self,
        request: Rc<PronunciationRequest>,
        mut plan: PronunciationPlan,
        presentation: PronunciationRequirement,
    ) -> Result<ResolvedPronunciation, SpeechError> {
        let mut failure = SpeechError::NoProvider(NoSpeechProvider(presentation.operation()));
        while let Some(source) = plan.take_first() {
            let result = match source {
                PronunciationSource::Browser => {
                    if presentation.accepts_browser() && self.browser.available(request.language())
                    {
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
                    .prepare(request.text(), request.reading())
                    .await
                    .map_err(SpeechError::RecordedPlayback),
                PronunciationSource::Local => {
                    if !self.local.synthesis_ready().await {
                        continue;
                    }
                    self.local
                        .prepare(request.text())
                        .await
                        .map(|clips| Some((clips, Vec::new())))
                        .map_err(SpeechError::Local)
                }
            };
            match result {
                Ok(Some((clips, ranges))) => {
                    if presentation == PronunciationRequirement::ContinuousReference
                        && clips.iter().count() != 1
                    {
                        continue;
                    }
                    let clip_count = clips.iter().count();
                    let audio =
                        PronunciationAudio::prepare(source, clips, presentation, ranges).await;
                    if !presentation.accepts_audio(clip_count, audio.waveform.is_some()) {
                        continue;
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

    pub async fn prepare_assessment_reference(
        &self,
        target: PronunciationRequest,
    ) -> Result<PreparedPronunciation, SpeechError> {
        if self.mode != SpeechMode::Silent {
            if let Some(reading) = target.reading() {
                if let Some((clips, readings)) = self
                    .recorded
                    .prepare_syllables(reading)
                    .await
                    .map_err(SpeechError::RecordedPlayback)?
                {
                    if readings.len() == target.text().chars().count() {
                        let mut audio = PronunciationAudio::prepare(
                            PronunciationSource::Recorded,
                            clips,
                            PronunciationRequirement::PreferWaveform,
                            Vec::new(),
                        )
                        .await;
                        audio.reference_readings = readings;
                        return Ok(PreparedPronunciation {
                            request: Rc::new(target),
                            payload: PronunciationPayload::Audio(audio),
                        });
                    }
                }
            }
        }
        self.prepare_mandarin(target.text(), target.reading()).await
    }

    pub async fn prepare_mandarin(
        &self,
        text: &str,
        reading: Option<&str>,
    ) -> Result<PreparedPronunciation, SpeechError> {
        let request = Rc::new(
            PronunciationRequest::new(text, "zh-CN", reading).ok_or(SpeechError::InvalidText)?,
        );
        if self.mode == SpeechMode::Silent {
            return Ok(PreparedPronunciation {
                request,
                payload: PronunciationPayload::Silent,
            });
        }
        let plan = self.pronunciation_plan(&request)?;
        self.resolve_pronunciation(request, plan, PronunciationRequirement::PreferWaveform)
            .await
            .map(|result| result.prepared)
    }

    pub(super) async fn prepare_continuous_reference(
        &self,
        target: &PronunciationRequest,
    ) -> Result<PreparedPronunciation, SpeechError> {
        let plan = self.pronunciation_plan(target)?;
        self.resolve_pronunciation(
            Rc::new(target.clone()),
            plan,
            PronunciationRequirement::ContinuousReference,
        )
        .await
        .map(|result| result.prepared)
    }

    pub async fn prepare_waveform_mandarin(
        &self,
        text: &str,
        reading: Option<&str>,
    ) -> Result<PreparedPronunciation, SpeechError> {
        let request = Rc::new(
            PronunciationRequest::new(text, "zh-CN", reading).ok_or(SpeechError::InvalidText)?,
        );
        if self.mode == SpeechMode::Silent {
            return Ok(PreparedPronunciation {
                request,
                payload: PronunciationPayload::Silent,
            });
        }
        let plan = self.pronunciation_plan(&request)?;
        self.resolve_pronunciation(request, plan, PronunciationRequirement::Waveform)
            .await
            .map(|result| result.prepared)
    }

    pub async fn prepare_optional_mandarin(
        &self,
        text: &str,
        reading: Option<&str>,
    ) -> Result<Option<PreparedPronunciation>, SpeechError> {
        let Some(_ticket) = self.state.optional_preparation.try_begin() else {
            return Ok(None);
        };
        self.prepare_waveform_mandarin(text, reading)
            .await
            .map(Some)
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

    pub fn inspect_pronunciation(
        &self,
        text: &str,
        reading: Option<&str>,
    ) -> Result<PronunciationPlayback, SpeechError> {
        let (sender, completion) = oneshot::channel();
        self.start_pronunciation(text, "zh-CN", reading, Some(sender))?;
        Ok(PronunciationPlayback {
            ticket: self.state.current_ticket(),
            completion,
        })
    }

    pub fn recording_ranges(&self, ticket: PlaybackTicket) -> Vec<Clip> {
        if self.state.is_current(ticket) {
            self.state.recording_ranges.borrow().clone()
        } else {
            Vec::new()
        }
    }

    pub fn play_exact_recording(&self, asset: RecordingAsset) -> PronunciationPlayback {
        let (sender, completion) = oneshot::channel();
        let ticket = self.begin_pronunciation(Some(sender));
        let service = self.clone();
        let (abort, registration) = AbortHandle::new_pair();
        self.state.register_preparation(ticket, abort);
        spawn_local(async move {
            let loaded = Abortable::new(service.recorded.exact_blob(&asset), registration).await;
            if !service.state.is_current(ticket) {
                return;
            }
            let result = match loaded {
                Ok(Ok(blob)) => {
                    service
                        .state
                        .source
                        .set(Some(PronunciationSource::Recorded));
                    service
                        .notifications
                        .publish(SpeechNotification::PlaybackSourceSelected);
                    *service.state.recording_ranges.borrow_mut() = vec![asset.clip()];
                    service
                        .audio_player
                        .play(&blob, || {})
                        .await
                        .map_err(SpeechError::AudioPlayback)
                }
                Ok(Err(error)) => Err(SpeechError::RecordedPlayback(error)),
                Err(_) => Err(SpeechError::Cancelled),
            };
            service.state.complete_playback(ticket, result);
        });
        PronunciationPlayback { ticket, completion }
    }

    pub fn latest_pronunciation_source(&self) -> Option<PronunciationSource> {
        self.state.source.get()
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
        let request = Rc::new(
            PronunciationRequest::new(text, language, reading).ok_or(SpeechError::InvalidText)?,
        );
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
        if plan.first() == Some(PronunciationSource::Browser) {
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
                service.resolve_pronunciation(request, plan, PronunciationRequirement::Playback),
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
        self.notifications
            .publish(SpeechNotification::PlaybackSourceSelected);
        *self.state.recording_ranges.borrow_mut() = match &prepared.payload {
            PronunciationPayload::Audio(audio) => audio.recording_ranges.clone(),
            _ => Vec::new(),
        };
        let PreparedPronunciation { request, payload } = prepared;
        match payload {
            PronunciationPayload::Silent => {
                self.record(SpeechEvent::Cancel);
                self.record(SpeechEvent::Speak {
                    text: request.text().to_owned(),
                    language: request.language().to_owned(),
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
                    let plan = remaining.clone();
                    Some(Rc::new(move || {
                        if let Err(error) =
                            service.start_candidates(request.clone(), plan.clone(), ticket)
                        {
                            service.finish_pronunciation(ticket, error);
                        }
                    }) as Rc<dyn Fn()>)
                };
                let result = self.browser.speak(
                    request.text(),
                    request.language(),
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
                                .map_err(|error| {
                                    if zipeek_browser::audio::playback_was_cancelled(&error) {
                                        SpeechError::Cancelled
                                    } else {
                                        SpeechError::AudioPlayback(error)
                                    }
                                })?;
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
                            if error != SpeechError::Cancelled
                                && !matches!(&error, SpeechError::AudioPlayback(error) if {
                                    use wasm_bindgen::JsCast;
                                    error.dyn_ref::<js_sys::Error>().is_some_and(|error| error.name() == "PlaybackCoordinationError")
                                })
                                && !started.get()
                                && !remaining.is_empty()
                            {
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
