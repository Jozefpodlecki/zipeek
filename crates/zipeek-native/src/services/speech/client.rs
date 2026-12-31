use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    time::Duration,
};
use zipeek_local_tls::SPEECH_PORT;

use serde::Serialize;

use crate::services::native_http::{HttpRequest, HttpResponse, Transport, request as http_request};

use super::{error::SpeechError, model::SpeechOperation};

const SPEECH: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, SPEECH_PORT));

enum SpeechEndpoint {
    Managed,
    #[cfg(feature = "paired-speech")]
    Paired {
        client: crate::services::remote::RemoteHttpClient,
        authorization: String,
    },
}

#[derive(Serialize)]
pub struct SpeechReply {
    pub status: u16,
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
}

pub async fn request(operation: String, bytes: Vec<u8>) -> Result<SpeechReply, SpeechError> {
    request_using(operation, bytes, SpeechEndpoint::Managed).await
}

#[cfg(feature = "paired-speech")]
pub(super) async fn request_paired(
    profile: &crate::pairing::PairingBundle,
    operation: String,
    bytes: Vec<u8>,
) -> Result<SpeechReply, SpeechError> {
    let name = operation
        .split_once(':')
        .map_or(operation.as_str(), |(name, _)| name);
    if !matches!(
        name,
        "capabilities"
            | "tts"
            | "tts-test"
            | "tts-regenerate"
            | "tts-expressive"
            | "tts-expressive-test"
    ) {
        return Err(SpeechError::UnsupportedOperation);
    }
    let client = profile.client().map_err(SpeechError::Transport)?;
    request_using(
        operation,
        bytes,
        SpeechEndpoint::Paired {
            client,
            authorization: profile.authorization(),
        },
    )
    .await
}

async fn request_using(
    operation: String,
    bytes: Vec<u8>,
    endpoint: SpeechEndpoint,
) -> Result<SpeechReply, SpeechError> {
    let (name, speaker) = operation
        .split_once(':')
        .map_or((operation.as_str(), None), |(name, speaker)| {
            (name, Some(speaker))
        });
    let operation = SpeechOperation::parse(name)?;
    let path = if let Some(speaker) = speaker {
        if !matches!(
            operation,
            SpeechOperation::Tts
                | SpeechOperation::TtsRegenerate
                | SpeechOperation::TtsTest
                | SpeechOperation::TtsExpressive
                | SpeechOperation::TtsExpressiveTest
        ) || speaker.is_empty()
            || speaker.len() > 64
            || !speaker
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(SpeechError::UnsupportedOperation);
        }
        format!("{}?speaker={speaker}", operation.path())
    } else {
        operation.path().to_owned()
    };
    if bytes.len() > operation.max_input_bytes() {
        return Err(SpeechError::PayloadTooLarge);
    }
    tokio::task::spawn_blocking(move || {
        let HttpResponse {
            status,
            body: response,
        } = match endpoint {
            SpeechEndpoint::Managed => http_request(
                Transport::ManagedTls,
                SPEECH,
                HttpRequest {
                    method: operation.method(),
                    path: &path,
                    content_type: operation.request_content_type(),
                    payload: &bytes,
                    extra_headers: &[],
                    max_body: operation
                        .max_input_bytes()
                        .max(operation.max_response_bytes()),
                    timeout: Duration::from_secs(
                        if matches!(operation, SpeechOperation::Capabilities) {
                            5
                        } else {
                            120
                        },
                    ),
                },
            ),
            #[cfg(feature = "paired-speech")]
            SpeechEndpoint::Paired {
                client,
                authorization,
            } => client.request(HttpRequest {
                method: operation.method(),
                path: &path,
                content_type: operation.request_content_type(),
                payload: &bytes,
                extra_headers: &[("Authorization", &authorization)],
                max_body: operation
                    .max_input_bytes()
                    .max(operation.max_response_bytes()),
                timeout: Duration::from_secs(
                    if matches!(operation, SpeechOperation::Capabilities) {
                        10
                    } else {
                        120
                    },
                ),
            }),
        }
        .map_err(|error| SpeechError::Transport(error.to_string()))?;
        if status != 200
            && !matches!(
                operation,
                SpeechOperation::TtsCache
                    | SpeechOperation::TtsCacheAudio
                    | SpeechOperation::TtsCachePage
            )
        {
            return Err(SpeechError::Http(status));
        }
        if response.len() > operation.max_response_bytes() {
            return Err(SpeechError::ResponseTooLarge);
        }
        if status == 200 && operation.audio_response() && response.len() < 44 {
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
