use std::path::PathBuf;

use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::TcpListener,
};
use zipeek_local_tls::TlsFixture;
use zipeek_tts_stt::{server::SpeechServer, speech::Speech};
use zipeek_tts_stt_client::live_protocol::{LiveClientFrame, LiveServerFrame};

fn speech_without_models() -> Speech {
    Speech::with_paths(
        PathBuf::from("zipeek-live-test-missing-espeak"),
        PathBuf::from("zipeek-live-test-missing-data"),
        PathBuf::from("zipeek-live-test-missing-asr/model.safetensors"),
    )
}

async fn handshake(stream: &mut (impl AsyncRead + AsyncWrite + Unpin), host: &str, origin: &str) -> String {
    let request = format!(
        "GET /v1/stt/live HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nOrigin: {origin}\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut bytes = Vec::new();
    loop {
        let mut byte = [0u8; 1];
        stream.read_exact(&mut byte).await.unwrap();
        bytes.push(byte[0]);
        if bytes.ends_with(b"\r\n\r\n") {
            break;
        }
        assert!(bytes.len() < 8192);
    }
    String::from_utf8(bytes).unwrap()
}

async fn message(stream: &mut (impl AsyncRead + AsyncWrite + Unpin)) -> Vec<u8> {
    let mut header = [0; 2];
    stream.read_exact(&mut header).await.unwrap();
    assert_eq!(header[0] & 0x0f, 2);
    let length = match header[1] & 0x7f {
        n @ 0..=125 => n as usize,
        126 => {
            let mut bytes = [0; 2];
            stream.read_exact(&mut bytes).await.unwrap();
            u16::from_be_bytes(bytes) as usize
        }
        _ => panic!("unexpected large server frame"),
    };
    let mut data = vec![0; length];
    stream.read_exact(&mut data).await.unwrap();
    data
}

async fn send_binary(stream: &mut (impl AsyncRead + AsyncWrite + Unpin), payload: &[u8]) {
    let length = payload.len();
    assert!(length <= 65535);
    let mut bytes = vec![0x82];
    if length < 126 {
        bytes.push(0x80 | length as u8);
    } else {
        bytes.push(0x80 | 126);
        bytes.extend_from_slice(&(length as u16).to_be_bytes());
    }
    let mask = [1, 2, 3, 4];
    bytes.extend_from_slice(&mask);
    for (idx, byte) in payload.iter().enumerate() {
        bytes.push(byte ^ mask[idx % 4]);
    }
    stream.write_all(&bytes).await.unwrap();
}

#[tokio::test]
async fn websocket_connects_and_rejects_no_speech_without_model() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fixture = TlsFixture::new().unwrap();
    let server = SpeechServer::start_with_tls(listener, speech_without_models(), fixture.server.clone())
        .await
        .unwrap();
    let mut stream = fixture.client.connect(server.address()).await.unwrap();
    let host = format!("127.0.0.1:{}", server.address().port());
    let result = handshake(&mut stream, &host, "http://localhost:1420").await;
    assert!(result.starts_with("HTTP/1.1 101"), "{result}");
    assert_eq!(
        postcard::from_bytes::<LiveServerFrame>(&message(&mut stream).await).unwrap(),
        LiveServerFrame::Connected {
            sample_rate: 16_000,
            max_seconds: 30,
            channels: 1
        }
    );
    send_binary(
        &mut stream,
        &postcard::to_allocvec(&LiveClientFrame::Start {
            sample_rate: 16_000,
        })
        .unwrap(),
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<LiveServerFrame>(&message(&mut stream).await).unwrap(),
        LiveServerFrame::Ready
    );
    send_binary(
        &mut stream,
        &postcard::to_allocvec(&LiveClientFrame::Finish).unwrap(),
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<LiveServerFrame>(&message(&mut stream).await).unwrap(),
        LiveServerFrame::Error { code: 1 }
    );
    drop(stream);
    server.shutdown().await.unwrap();
}

#[tokio::test]
async fn websocket_rejects_external_browser_origin() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fixture = TlsFixture::new().unwrap();
    let server = SpeechServer::start_with_tls(listener, speech_without_models(), fixture.server.clone())
        .await
        .unwrap();
    let mut stream = fixture.client.connect(server.address()).await.unwrap();
    let host = format!("127.0.0.1:{}", server.address().port());
    let response = handshake(&mut stream, &host, "https://evil.example").await;
    assert!(!response.starts_with("HTTP/1.1 101"));
    drop(stream);
    server.shutdown().await.unwrap();
}

#[tokio::test]
async fn websocket_rejects_audio_before_start() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fixture = TlsFixture::new().unwrap();
    let server = SpeechServer::start_with_tls(listener, speech_without_models(), fixture.server.clone())
        .await
        .unwrap();
    let mut stream = fixture.client.connect(server.address()).await.unwrap();
    let host = format!("127.0.0.1:{}", server.address().port());
    assert!(
        handshake(&mut stream, &host, "http://localhost:1420")
            .await
            .starts_with("HTTP/1.1 101")
    );
    assert!(matches!(
        postcard::from_bytes::<LiveServerFrame>(&message(&mut stream).await).unwrap(),
        LiveServerFrame::Connected { .. }
    ));
    send_binary(
        &mut stream,
        &postcard::to_allocvec(&LiveClientFrame::Audio(vec![0, 0])).unwrap(),
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<LiveServerFrame>(&message(&mut stream).await).unwrap(),
        LiveServerFrame::Error { code: 5 }
    );
    drop(stream);
    server.shutdown().await.unwrap();
}

#[tokio::test]
async fn websocket_rejects_invalid_sample_rate() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fixture = TlsFixture::new().unwrap();
    let server = SpeechServer::start_with_tls(listener, speech_without_models(), fixture.server.clone())
        .await
        .unwrap();
    let mut stream = fixture.client.connect(server.address()).await.unwrap();
    let host = format!("127.0.0.1:{}", server.address().port());
    assert!(
        handshake(&mut stream, &host, "http://localhost:1420")
            .await
            .starts_with("HTTP/1.1 101")
    );
    assert!(matches!(
        postcard::from_bytes::<LiveServerFrame>(&message(&mut stream).await).unwrap(),
        LiveServerFrame::Connected { .. }
    ));
    send_binary(
        &mut stream,
        &postcard::to_allocvec(&LiveClientFrame::Start {
            sample_rate: 48_000,
        })
        .unwrap(),
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<LiveServerFrame>(&message(&mut stream).await).unwrap(),
        LiveServerFrame::Error { code: 5 }
    );
    drop(stream);
    server.shutdown().await.unwrap();
}
