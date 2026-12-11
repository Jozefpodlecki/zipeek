use super::*;
use crate::failure::{AiFailure, AiFailureClass};

fn request() -> RealtimeGenerationRequest {
    RealtimeGenerationRequest {
        messages: vec![RealtimeMessage {
            role: RealtimeRole::User,
            content: "你好".into(),
        }],
        format: RealtimeFormat::SentencePair,
        max_output_tokens: Some(512),
        temperature: Some(0.2),
        reasoning: RealtimeReasoningMode::Auto,
    }
}

#[test]
fn postcard_round_trips_every_command() {
    for frame in [
        ClientFrame::Start {
            request_id: "start_1".into(),
            request: request(),
        },
        ClientFrame::Ping {
            request_id: "ping_1".into(),
        },
        ClientFrame::Cancel {
            request_id: "cancel_1".into(),
        },
    ] {
        assert_eq!(ClientFrame::parse(&frame.encode().unwrap()).unwrap(), frame);
    }
    for frame in [
        ServerFrame::Started {
            request_id: "r".into(),
        },
        ServerFrame::ReasoningDelta {
            request_id: "r".into(),
            text: "think".into(),
        },
        ServerFrame::Delta {
            request_id: "r".into(),
            text: "你好".into(),
        },
        ServerFrame::Completed {
            request_id: "r".into(),
        },
        ServerFrame::Cancelled {
            request_id: "r".into(),
        },
        ServerFrame::Failed {
            request_id: "r".into(),
            failure: AiFailure::new(AiFailureClass::Permanent, "error"),
        },
        ServerFrame::Pong {
            request_id: "r".into(),
        },
    ] {
        let encoded = postcard::to_allocvec(&frame).unwrap();
        assert_eq!(
            postcard::from_bytes::<ServerFrame>(&encoded).unwrap(),
            frame
        );
    }
}

#[test]
fn postcard_rejects_invalid_frames_and_requests() {
    let invalid_id = ClientFrame::Ping {
        request_id: "../bad".into(),
    };
    assert!(invalid_id.encode().is_err());
    let invalid = postcard::to_allocvec(&invalid_id).unwrap();
    assert!(ClientFrame::parse(&invalid).is_err());
    assert!(ClientFrame::parse(&[255, 255, 255]).is_err());
    assert!(ClientFrame::parse(&vec![0; MAX_REALTIME_FRAME_BYTES + 1]).is_err());
    let mut invalid_request = request();
    invalid_request.temperature = Some(f32::NAN);
    assert!(invalid_request.validate().is_err());
    invalid_request = request();
    invalid_request.messages[0].content.clear();
    assert!(invalid_request.validate().is_err());
}

#[test]
fn typed_validation_and_decode_errors() {
    assert!(matches!(
        ClientFrame::parse(&vec![0; MAX_REALTIME_FRAME_BYTES + 1]),
        Err(RealtimeProtocolError::FrameTooLarge)
    ));
    assert!(matches!(
        ClientFrame::Ping {
            request_id: "!".into()
        }
        .encode(),
        Err(RealtimeProtocolError::InvalidRequestId)
    ));
    let mut invalid = request();
    invalid.temperature = Some(f32::NAN);
    assert!(matches!(
        invalid.validate(),
        Err(RealtimeProtocolError::InvalidTemperature)
    ));
}
