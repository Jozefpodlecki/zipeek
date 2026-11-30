use wasm_bindgen::JsValue;

const FRAME_SAMPLES: usize = 1_600;

pub(super) struct Packetizer {
    sample_rate: f64,
    input_position: u64,
    next_position: f64,
    previous: f32,
    pcm: Vec<i16>,
}

impl Packetizer {
    pub(super) fn new(sample_rate: f64) -> Result<Self, JsValue> {
        if !sample_rate.is_finite() || !(16_000.0..=192_000.0).contains(&sample_rate) {
            return Err(JsValue::from_str("Unsupported microphone sample rate"));
        }
        Ok(Self {
            sample_rate,
            input_position: 0,
            next_position: 0.0,
            previous: 0.0,
            pcm: Vec::new(),
        })
    }

    pub(super) fn append(&mut self, samples: &[f32]) {
        let step = self.sample_rate / 16_000.0;
        for &sample in samples {
            let position = self.input_position as f64;
            while self.next_position <= position {
                let t = (self.next_position - (position - 1.0)).clamp(0.0, 1.0) as f32;
                let value = self.previous * (1.0 - t) + sample * t;
                self.pcm
                    .push((value.clamp(-1.0, 1.0) * 32767.0).round() as i16);
                self.next_position += step;
            }
            self.previous = sample;
            self.input_position += 1;
        }
    }

    pub(super) fn take_packet(&mut self, finish: bool) -> Option<Vec<u8>> {
        if self.pcm.len() < FRAME_SAMPLES && (!finish || self.pcm.is_empty()) {
            return None;
        }
        let count = self.pcm.len().min(FRAME_SAMPLES);
        let mut frame = Vec::with_capacity(count * 2 + 1);
        frame.push(3);
        for sample in self.pcm.drain(..count) {
            frame.extend_from_slice(&sample.to_le_bytes());
        }
        Some(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packetizer_bounds_frame_sizes_and_preserves_duration() {
        let mut packetizer = Packetizer::new(48_000.0).unwrap();
        packetizer.append(&vec![0.25; 48_000]);
        let mut bytes = 0;
        while let Some(packet) = packetizer.take_packet(true) {
            assert_eq!(packet[0], 3);
            assert!(packet.len() <= 3_201);
            bytes += packet.len() - 1;
        }
        assert!((bytes / 2).abs_diff(16_000) <= 1);
    }
}
