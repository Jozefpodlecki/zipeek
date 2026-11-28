use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    time::Duration,
};

use serde::Serialize;

use crate::services::native_http;

use super::{error::SpeechError, model::SpeechOperation};

const SPEECH: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 8799));
const MAX_RESPONSE: usize = 8 * 1024 * 1024;

#[derive(Serialize)]
pub struct SpeechReply {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
}

pub(super) async fn request(
    operation: String,
    bytes: Vec<u8>,
) -> Result<SpeechReply, SpeechError> {
    let operation = SpeechOperation::parse(&operation)?;
    if bytes.len() > operation.max_input_bytes() {
        return Err(SpeechError::PayloadTooLarge);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let (status, response) = native_http::request(
            SPEECH,
            operation.path(),
            operation.method(),
            operation.request_content_type(),
            &bytes,
            &[],
            MAX_RESPONSE,
            Duration::from_secs(120),
        ).map_err(SpeechError::Transport)?;
        if status != 200 {
            return Err(SpeechError::Http(status));
        }
        if operation.audio_response() && !(44..=MAX_RESPONSE).contains(&response.len()) {
            return Err(SpeechError::InvalidAudio);
        }
        Ok(SpeechReply {
            bytes: response,
            content_type: operation.response_content_type(),
        })
    })
    .await
    .map_err(|_| SpeechError::TaskFailed)?
}
