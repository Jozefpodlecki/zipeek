use serde::{Deserialize, Serialize};

pub const MAX_PCM_BYTES: usize = 6_400;
pub const MAX_PACKET_BYTES: usize = 6_416;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LiveClientFrame {
    Start { sample_rate: u32 },
    Finish,
    Audio(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LiveServerFrame {
    Connected {
        sample_rate: u32,
        max_seconds: u16,
        channels: u8,
    },
    Ready,
    Partial {
        samples: u32,
        text: String,
    },
    Final {
        samples: u32,
        text: String,
    },
    Error {
        code: u8,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_round_trip_via_postcard() {
        for frame in [
            LiveClientFrame::Start {
                sample_rate: 16_000,
            },
            LiveClientFrame::Audio(vec![0x00, 0xff, 0x80, 0x7f]),
            LiveClientFrame::Finish,
        ] {
            let bytes = postcard::to_allocvec(&frame).unwrap();
            assert_eq!(
                postcard::from_bytes::<LiveClientFrame>(&bytes).unwrap(),
                frame
            );
        }
        for frame in [
            LiveServerFrame::Connected {
                sample_rate: 16_000,
                max_seconds: 30,
                channels: 1,
            },
            LiveServerFrame::Ready,
            LiveServerFrame::Partial {
                samples: 16_000,
                text: "你好".into(),
            },
            LiveServerFrame::Final {
                samples: 16_000,
                text: "你好".into(),
            },
            LiveServerFrame::Error { code: 3 },
        ] {
            let bytes = postcard::to_allocvec(&frame).unwrap();
            assert_eq!(
                postcard::from_bytes::<LiveServerFrame>(&bytes).unwrap(),
                frame
            );
        }
    }
}
