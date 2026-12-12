use std::{cell::RefCell, rc::Rc};

use js_sys::{Array, ArrayBuffer, Date, Function, Promise, global};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioContext, Blob, BlobEvent, MediaRecorder, MediaStream, MediaStreamConstraints};

use super::{
    browser_api::{decode_audio, invoke, property},
    error::SpeechError,
    lifecycle::RecorderListeners,
    media::RecordingDeadline,
    operation::{
        LOCAL, OperationKind, SpeechGeneration, active, finish_microphone_recording, rejected,
        release_audio_meter, speech_environment,
    },
    vad::{SpeechStopDetector, VadConfig},
};
use crate::microphone::stop_tracks;

pub fn microphone_auto_stop_tick() -> bool {
    let analyser = LOCAL.with(|cell| {
        let state = cell.borrow();
        if state.operation_kind() != OperationKind::Recording
            || state.capture.recording_stop.is_none()
            || state.capture.finishing
            || state.capture.vad.is_none()
        {
            return None;
        }
        state.capture.analyser.clone()
    });
    let Some(analyser) = analyser else {
        return false;
    };
    let mut samples = vec![0.0_f32; 512];
    analyser.get_float_time_domain_data(&mut samples);
    let now_ms = property(&global(), "performance")
        .ok()
        .and_then(|clock| invoke(&clock, "now", &[]).ok())
        .and_then(|time| time.as_f64())
        .unwrap_or_else(Date::now);
    let should_stop = LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        state
            .capture
            .vad
            .as_mut()
            .is_some_and(|vad| vad.observe(&samples, now_ms))
    });
    should_stop && finish_microphone_recording()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AutoStopMode {
    HskWord,
    CustomSentence,
}

impl AutoStopMode {
    pub(super) fn settings(self) -> (i32, VadConfig) {
        match self {
            Self::HskWord => (9_000, VadConfig { silence_ms: 900.0 }),
            Self::CustomSentence => (
                28_000,
                VadConfig {
                    silence_ms: 1_500.0,
                },
            ),
        }
    }
}

pub fn microphone_recording() -> bool {
    LOCAL.with(|cell| cell.borrow().capture.recording_stop.is_some())
}

pub fn microphone_processing() -> bool {
    LOCAL.with(|cell| cell.borrow().capture.finishing)
}

pub fn microphone_level() -> Option<f32> {
    let analyser = LOCAL.with(|cell| cell.borrow().capture.analyser.clone())?;
    let mut samples = vec![0.0_f32; 256];
    analyser.get_float_time_domain_data(&mut samples);
    let rms = (samples.iter().map(|v| v * v).sum::<f32>() / samples.len() as f32).sqrt();
    Some((rms * 5.0).clamp(0.0, 1.0))
}

pub fn microphone_waveform() -> Option<Vec<f32>> {
    let analyser = LOCAL.with(|cell| cell.borrow().capture.analyser.clone())?;
    let mut samples = vec![0.0_f32; 512];
    analyser.get_float_time_domain_data(&mut samples);
    Some(microphone_rms_peaks(&samples, 32))
}

pub(super) async fn capture(
    generation: SpeechGeneration,
    maximum_ms: i32,
    vad_config: Option<VadConfig>,
) -> Result<Vec<u8>, JsValue> {
    let environment = speech_environment()?;
    let navigator = environment.navigator;
    let devices = navigator.media_devices()?;
    let constraints = MediaStreamConstraints::new();
    constraints.set_audio_bool(true);
    constraints.set_video_bool(false);
    let stream = JsFuture::from(
        devices
            .get_user_media_with_constraints(&constraints)
            .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?,
    )
    .await
    .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?
    .dyn_into::<MediaStream>()?;
    LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation == generation {
            state.capture.microphone = Some(stream.clone());
        }
    });
    if !active(generation) {
        stop_tracks(&stream);
        return Err(SpeechError::Cancelled.into());
    }
    if let Ok(context) = AudioContext::new() {
        if let (Ok(source), Ok(analyser)) = (
            context.create_media_stream_source(&stream),
            context.create_analyser(),
        ) {
            analyser.set_fft_size(512);
            if source.connect_with_audio_node(&analyser).is_ok() {
                LOCAL.with(|cell| {
                    let mut state = cell.borrow_mut();
                    if state.generation == generation {
                        state.capture.audio_context = Some(context.clone());
                        state.capture.audio_source = Some(source);
                        state.capture.analyser = Some(analyser);
                        state.capture.vad = vad_config.map(SpeechStopDetector::new);
                    }
                });
            }
        }
        if !LOCAL.with(|cell| cell.borrow().capture.audio_context.is_some()) {
            let _ = context.close();
        }
    }
    let recorder = MediaRecorder::new_with_media_stream(&stream)
        .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?;
    let chunks = Rc::new(RefCell::new(Vec::<Blob>::new()));
    let on_data = {
        let chunks = chunks.clone();
        Closure::<dyn FnMut(BlobEvent)>::new(move |event: BlobEvent| {
            if let Some(blob) = event.data() {
                if blob.size() > 0.0 {
                    chunks.borrow_mut().push(blob);
                }
            }
        })
    };
    let mut listeners = RecorderListeners::new(&recorder, on_data);
    recorder.start()?;
    let window = environment.window;
    let mut deadline = None;
    let timer = Promise::new(&mut |resolve, reject| {
        LOCAL.with(|cell| {
            let mut state = cell.borrow_mut();
            if state.generation == generation {
                state.capture.recording_stop = Some(resolve.clone());
            }
        });
        match RecordingDeadline::new(&window, &resolve, maximum_ms) {
            Ok(timer) => deadline = Some(timer),
            Err(error) => {
                let _ = reject.call1(&JsValue::UNDEFINED, &error);
            }
        }
    });
    let deadline_result = JsFuture::from(timer).await;
    drop(deadline);
    deadline_result?;
    let no_speech = LOCAL.with(|cell| {
        let state = cell.borrow();
        state.generation == generation
            && state
                .capture
                .vad
                .as_ref()
                .is_some_and(|vad| !vad.heard_speech())
    });
    release_audio_meter(generation);
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    let resolver = Rc::new(RefCell::new(None::<Function>));
    let stopped = Promise::new(&mut {
        let resolver = resolver.clone();
        move |resolve, _reject| {
            *resolver.borrow_mut() = Some(resolve);
        }
    });
    let on_stop = Closure::<dyn FnMut()>::new(move || {
        if let Some(resolve) = resolver.borrow().as_ref() {
            let _ = resolve.call0(&JsValue::NULL);
        }
    });
    listeners.on_stop(on_stop);
    recorder.stop()?;
    JsFuture::from(stopped).await?;
    drop(listeners);
    stop_tracks(&stream);
    LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation == generation {
            state.capture.microphone = None;
        }
    });
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    if no_speech {
        return Err(rejected("No speech detected"));
    }
    let parts = Array::new();
    for chunk in chunks.borrow().iter() {
        parts.push(chunk.as_ref());
    }
    let blob = Blob::new_with_blob_sequence(&parts)?;
    let data = JsFuture::from(blob.array_buffer())
        .await?
        .dyn_into::<ArrayBuffer>()?;
    if data.byte_length() == 0 || data.byte_length() > 8_000_000 {
        return Err(SpeechError::InvalidAudio.into());
    }
    decode_audio(data).await
}

fn microphone_rms_peaks(samples: &[f32], columns: usize) -> Vec<f32> {
    if samples.is_empty() || columns == 0 {
        return Vec::new();
    }
    (0..columns)
        .map(|column| {
            let start = column * samples.len() / columns;
            let end = ((column + 1) * samples.len() / columns)
                .max(start + 1)
                .min(samples.len());
            let window = &samples[start..end];
            let power = window
                .iter()
                .copied()
                .filter(|sample| sample.is_finite())
                .map(|sample| sample * sample)
                .sum::<f32>()
                / window.len() as f32;
            ((power.sqrt() - 0.012).max(0.0) * 6.0).clamp(0.0, 1.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::microphone_rms_peaks;
    use crate::audio::WaveformPeaks;

    #[test]
    fn peaks_are_normalized_and_bounded() {
        assert!(WaveformPeaks::from_samples(&[], 32).as_slice().is_empty());
        assert!(
            microphone_rms_peaks(&[0.0; 512], 32)
                .iter()
                .all(|value| *value == 0.0)
        );
        assert!(
            microphone_rms_peaks(&[0.005; 512], 32)
                .iter()
                .all(|value| *value == 0.0)
        );
        assert!(
            microphone_rms_peaks(&[0.3; 512], 32)
                .iter()
                .all(|value| *value > 0.0)
        );
        assert!(
            WaveformPeaks::from_samples(&[0.0; 64], 4)
                .as_slice()
                .iter()
                .all(|value| *value == 0.0)
        );
        assert_eq!(
            WaveformPeaks::from_samples(&[0.0, 0.5, 1.0, -0.25], 2).as_slice(),
            &[0.5, 1.0]
        );
        assert!(
            WaveformPeaks::from_samples(&[f32::NAN, 0.3], 4)
                .as_slice()
                .iter()
                .all(|value| value.is_finite())
        );
    }
}
