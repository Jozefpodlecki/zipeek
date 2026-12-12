use std::rc::Rc;
use zipeek_browser::local_speech::{PreparedSpeechAudio, recorded_wav_waveform};

use super::state::RecordingId;

pub struct RecordedAudio {
    id: RecordingId,
    wav: Rc<Vec<u8>>,
    waveform: Vec<f32>,
}

#[derive(Default)]
pub struct AudioResources {
    recording: Option<RecordedAudio>,
    reference: Option<PreparedSpeechAudio>,
}

impl AudioResources {
    pub fn clear(&mut self) {
        self.recording = None;
        self.clear_reference();
    }

    pub fn clear_reference(&mut self) {
        self.reference = None;
    }

    pub fn clear_recording(&mut self) {
        self.recording = None;
    }

    pub fn store_reference(&mut self, reference: PreparedSpeechAudio) {
        self.reference = Some(reference);
    }

    pub fn reference(&self) -> Option<PreparedSpeechAudio> {
        self.reference.clone()
    }

    pub fn store(&mut self, id: RecordingId, wav: Vec<u8>) {
        let waveform = recorded_wav_waveform(&wav);
        self.recording = Some(RecordedAudio {
            id,
            wav: Rc::new(wav),
            waveform,
        });
    }

    pub fn replay(&self, id: Option<RecordingId>) -> Option<Rc<Vec<u8>>> {
        self.recording
            .as_ref()
            .and_then(|recording| (id == Some(recording.id)).then(|| recording.wav.clone()))
    }

    pub fn waveform(&self, id: Option<RecordingId>) -> Vec<f32> {
        self.recording
            .as_ref()
            .and_then(|recording| (id == Some(recording.id)).then(|| recording.waveform.clone()))
            .unwrap_or_default()
    }
}
