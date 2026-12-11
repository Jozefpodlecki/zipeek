use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    time::Duration,
};

use serde::Serialize;

use crate::services::native_http;

use super::{error::SpeechError, model::SpeechOperation};

const SPEECH: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 8799));

#[derive(Serialize)]
pub struct SpeechReply {
    pub status: u16,
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
}

pub async fn request(operation: String, bytes: Vec<u8>) -> Result<SpeechReply, SpeechError> {
    let operation = SpeechOperation::parse(&operation)?;
    if bytes.len() > operation.max_input_bytes() {
        return Err(SpeechError::PayloadTooLarge);
    }
    tokio::task::spawn_blocking(move || {
        let (status, response) = native_http::request(
            SPEECH,
            operation.path(),
            operation.method(),
            operation.request_content_type(),
            &bytes,
            &[],
            // native_http uses one limit for both request and response.
            operation
                .max_input_bytes()
                .max(operation.max_response_bytes()),
            Duration::from_secs(120),
        )
        .map_err(|error| SpeechError::Transport(error.to_string()))?;
        if status != 200 && !matches!(operation, SpeechOperation::TtsCache) {
            return Err(SpeechError::Http(status));
        }
        if response.len() > operation.max_response_bytes() {
            return Err(SpeechError::ResponseTooLarge);
        }
        if operation.audio_response() && response.len() < 44 {
            return Err(SpeechError::InvalidAudio);
        }
        Ok(SpeechReply {
            status,
            bytes: response,
            content_type: operation.response_content_type(),
        })
    })
    .await
    .map_err(|_| SpeechError::TaskFailed)?
}
