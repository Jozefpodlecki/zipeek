use serde_json::Value;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use tokio::net::TcpStream;
use zipeek_ai_core::ToolCall;
use zipeek_ai_core::ToolSupport;
use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};
use zipeek_ai_protocol::realtime::ServerFrame;
use zipeek_ai_protocol::realtime::{ClientFrame, RealtimeGenerationRequest};

use super::RunningAiServer;
use std::time::Duration;
mod fixture {
    use zipeek_ai_core::{
        GenerationBackend, GenerationCancellation, GenerationError, GenerationEvent,
        GenerationFuture, GenerationRequest,
    };

    pub struct FixtureBackend;

    impl GenerationBackend for FixtureBackend {
        fn generate<'a>(
            &'a self,
            request: GenerationRequest,
            cancellation: GenerationCancellation,
            on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
        ) -> GenerationFuture<'a> {
            Box::pin(async move {
                request.validate()?;
                if cancellation.is_cancelled() {
                    return Err(GenerationError::Cancelled);
                }
                on_event(GenerationEvent::Content("你好".to_owned()));
                on_event(GenerationEvent::Complete);
                Ok(())
            })
        }
    }
}

use fixture::FixtureBackend;
use std::sync::Arc;

use super::AiServer;
use zipeek_ai_core::{
    GenerationBackend, GenerationCancellation, GenerationError, GenerationEvent, GenerationFuture,
    GenerationRequest,
};

struct SceneBackend {
    chunks: Vec<String>,
}

impl GenerationBackend for SceneBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            if cancellation.is_cancelled() {
                return Err(GenerationError::Cancelled);
            }
            for chunk in &self.chunks {
                if cancellation.is_cancelled() {
                    return Err(GenerationError::Cancelled);
                }
                on_event(GenerationEvent::Content(chunk.clone()));
            }
            on_event(GenerationEvent::Complete);
            Ok(())
        })
    }
}

struct EmptyCompletionBackend;

impl GenerationBackend for EmptyCompletionBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        _cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            on_event(GenerationEvent::Content(" ".into()));
            on_event(GenerationEvent::Complete);
            Ok(())
        })
    }
}

struct InvalidResponseBackend;

impl GenerationBackend for InvalidResponseBackend {
    fn generate<'a>(
        &'a self,
        _request: GenerationRequest,
        _cancellation: GenerationCancellation,
        _on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            Err(GenerationError::InvalidResponse(
                "schema story_sentences: $.sentences[0]".into(),
            ))
        })
    }
}

#[tokio::test]
async fn invalid_response_retains_class_in_buffered_and_streaming_transport() {
    for streaming in [false, true] {
        let body = serde_json::json!({
            "model": "fixture", "messages": [{"role":"user", "content":"你好"}],
            "stream": streaming
        })
        .to_string();
        let response = send_with_backend(
            "POST",
            "/v1/chat/completions",
            &body,
            None,
            Arc::new(InvalidResponseBackend),
        )
        .await;
        let status = if streaming {
            "HTTP/1.1 200"
        } else {
            "HTTP/1.1 502"
        };
        assert!(response.starts_with(status), "{response}");
        assert!(
            response.contains("\"code\":\"invalid_response\""),
            "{response}"
        );
        assert!(response.contains("schema story_sentences"), "{response}");
        assert!(!response.contains("\"finish_reason\""), "{response}");
    }
}

struct MissingCompletionBackend;

impl GenerationBackend for MissingCompletionBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            if cancellation.is_cancelled() {
                return Err(GenerationError::Cancelled);
            }
            on_event(GenerationEvent::Content("unfinished".to_owned()));
            Ok(())
        })
    }
}

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn send(method: &str, path: &str, body: &str) -> String {
    send_with_origin(method, path, body, None).await
}

#[tokio::test]
async fn unsupported_backends_reject_tools_before_generation() {
    let response = send("POST", "/v1/chat/completions", &serde_json::json!({
        "model":"fixture",
        "messages":[{"role":"user","content":"Read one entry"}],
        "tools":[{"type":"function","function":{"name":"lookup","description":"Fixture","parameters":{"type":"object","properties":{},"additionalProperties":false}}}],
        "tool_choice":"auto"
    }).to_string()).await;
    assert!(response.starts_with("HTTP/1.1 501"), "{response}");
    assert!(response.contains("unsupported capability"), "{response}");
}

async fn send_with_origin(method: &str, path: &str, body: &str, origin: Option<&str>) -> String {
    send_with_backend(method, path, body, origin, Arc::new(FixtureBackend)).await
}

async fn send_with_backend(
    method: &str,
    path: &str,
    body: &str,
    origin: Option<&str>,
    backend: Arc<dyn GenerationBackend>,
) -> String {
    let server = AiServer::new(backend, "fixture", 2).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, server.router()).await.unwrap();
    });
    let mut stream = TcpStream::connect(address).await.unwrap();
    let origin_header = origin
        .map(|value| format!("Origin: {value}\r\n"))
        .unwrap_or_default();
    let message = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: application/json\r\n{origin_header}Content-Length: {}\r\n\r\n{body}",
        body.len(),
    );
    stream.write_all(message.as_bytes()).await.unwrap();
    let mut data = Vec::new();
    tokio::time::timeout(Duration::from_secs(5), stream.read_to_end(&mut data))
        .await
        .unwrap()
        .unwrap();
    task.abort();
    String::from_utf8(data).unwrap()
}

#[tokio::test]
async fn lists_only_the_configured_model() {
    let response = send("GET", "/v1/models", "").await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains("\"id\":\"fixture\""), "{response}");
}

#[tokio::test]
async fn validates_model_identity_before_running_a_backend() {
    let body = r#"{"model":"missing","messages":[{"role":"user","content":"你好"}]}"#;
    let response = send("POST", "/v1/chat/completions", body).await;
    assert!(response.starts_with("HTTP/1.1 400"), "{response}");
    assert!(response.contains("model unavailable"), "{response}");
}

#[tokio::test]
async fn returns_openai_compatible_json_completion() {
    let body =
        r#"{"model":"fixture","messages":[{"role":"user","content":"你好"}],"stream":false}"#;
    let response = send("POST", "/v1/chat/completions", body).await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains("chat.completion"), "{response}");
    assert!(response.contains("你好"), "{response}");
}

#[tokio::test]
async fn nonstreaming_rejects_backend_without_completion_marker() {
    let body =
        r#"{"model":"fixture","messages":[{"role":"user","content":"你好"}],"stream":false}"#;
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        body,
        None,
        Arc::new(MissingCompletionBackend),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 502"), "{response}");
    assert!(
        response.contains("without a completion marker"),
        "{response}"
    );
    assert!(!response.contains("finish_reason"), "{response}");
}

#[tokio::test]
async fn sends_sse_deltas_and_done_marker() {
    let body = r#"{"model":"fixture","messages":[{"role":"user","content":"你好"}],"stream":true}"#;
    let response = send("POST", "/v1/chat/completions", body).await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains("text/event-stream"), "{response}");
    assert!(response.contains("你好"), "{response}");
    assert!(response.contains("[DONE]"), "{response}");
}

#[tokio::test]
async fn rejects_untrusted_browser_origins() {
    let response =
        send_with_origin("GET", "/v1/models", "", Some("https://untrusted.example")).await;
    assert!(response.starts_with("HTTP/1.1 403"), "{response}");
}

#[tokio::test]
async fn allows_explicit_local_browser_origin() {
    let response = send_with_origin(
        "OPTIONS",
        "/v1/chat/completions",
        "",
        Some("http://localhost:1420"),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 204"), "{response}");
    assert!(
        response
            .to_ascii_lowercase()
            .contains("access-control-allow-origin: http://localhost:1420"),
        "{response}"
    );
}

#[tokio::test]
async fn rejects_invalid_roles_and_empty_content_without_calling_backend() {
    for payload in [
        r#"{"model":"fixture","messages":[{"role":"tool","content":"你好"}]}"#,
        r#"{"model":"fixture","messages":[{"role":"user","content":"  "}]}"#,
        r#"{"model":"fixture","messages":[]}"#,
    ] {
        let response = send("POST", "/v1/chat/completions", payload).await;
        assert!(response.starts_with("HTTP/1.1 400"), "{response}");
    }
}

#[tokio::test]
async fn rejects_invalid_generation_options_and_unsupported_response_formats() {
    for payload in [
        r#"{"model":"fixture","messages":[{"role":"user","content":"你好"}],"max_tokens":0}"#,
        r#"{"model":"fixture","messages":[{"role":"user","content":"你好"}],"temperature":2.5}"#,
        r#"{"model":"fixture","messages":[{"role":"user","content":"你好"}],"response_format":{"type":"json_schema"}}"#,
    ] {
        let response = send("POST", "/v1/chat/completions", payload).await;
        assert!(response.starts_with("HTTP/1.1 400"), "{response}");
    }
}

fn scene_request(streaming: bool) -> String {
    serde_json::json!({
        "model": "fixture",
        "messages": [
            {"role": "system", "content": "Return exactly {\"sentence\":\"...\"} as JSON."},
            {"role": "user", "content": "REQUIRED SUBJECTS: cat; dog"}
        ],
        "temperature": 0.2,
        "stream": streaming
    })
    .to_string()
}

fn scene_backend(chunks: &[&str]) -> Arc<dyn GenerationBackend> {
    Arc::new(SceneBackend {
        chunks: chunks.iter().map(|chunk| (*chunk).to_owned()).collect(),
    })
}

#[tokio::test]
async fn scene_json_completion_preserves_a_valid_model_json_object() {
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        &scene_request(false),
        None,
        scene_backend(&[r#"{"sentence":"A cat watches a dog by a tree."}"#]),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    let (_, body) = response.split_once("\r\n\r\n").unwrap();
    let envelope: Value = serde_json::from_str(body).unwrap();
    assert_eq!(envelope["object"], "chat.completion");
    assert_eq!(envelope["choices"][0]["finish_reason"], "stop");
    let content = envelope["choices"][0]["message"]["content"]
        .as_str()
        .unwrap();
    let scene: Value = serde_json::from_str(content).unwrap();
    assert_eq!(scene["sentence"], "A cat watches a dog by a tree.");
    assert_eq!(scene.as_object().unwrap().len(), 1);
}

#[tokio::test]
async fn scene_sse_stream_assembles_fragmented_json_without_changing_content() {
    let chunks = [
        r#"{"sen"#,
        r#"tence":"A cat "#,
        r#"watches a dog by a tree."}"#,
    ];
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        &scene_request(true),
        None,
        scene_backend(&chunks),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains("text/event-stream"), "{response}");
    let mut assembled = String::new();
    let mut finished = false;
    let mut done = false;
    for line in response.lines() {
        let Some(data) = line.strip_prefix("data: ") else {
            continue;
        };
        if data == "[DONE]" {
            done = true;
            continue;
        }
        let event: Value = serde_json::from_str(data).unwrap();
        if let Some(delta) = event["choices"][0]["delta"]["content"].as_str() {
            assembled.push_str(delta);
        }
        if event["choices"][0]["finish_reason"] == "stop" {
            finished = true;
        }
    }
    assert!(done && finished, "missing final SSE markers: {response}");
    assert_eq!(assembled, chunks.concat());
    let scene: Value = serde_json::from_str(&assembled).unwrap();
    assert_eq!(scene["sentence"], "A cat watches a dog by a tree.");
}

#[tokio::test]
async fn malformed_scene_is_transported_as_text_not_silently_made_valid() {
    let invalid = "I cannot generate that scene.";
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        &scene_request(false),
        None,
        scene_backend(&[invalid]),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    let (_, body) = response.split_once("\r\n\r\n").unwrap();
    let envelope: Value = serde_json::from_str(body).unwrap();
    let content = envelope["choices"][0]["message"]["content"]
        .as_str()
        .unwrap();
    assert_eq!(content, invalid);
    assert!(serde_json::from_str::<serde_json::Value>(content).is_err());
}

async fn websocket_client(origin: &str) -> (TcpStream, String, RunningAiServer) {
    websocket_client_with_backend(origin, Arc::new(FixtureBackend)).await
}

async fn websocket_client_with_backend(
    origin: &str,
    backend: Arc<dyn GenerationBackend>,
) -> (TcpStream, String, RunningAiServer) {
    let server = AiServer::new(backend, "fixture", 1)
        .unwrap()
        .run("127.0.0.1:0".parse().unwrap())
        .await
        .unwrap();
    let mut connection = TcpStream::connect(server.address()).await.unwrap();
    let request = format!(
        "GET /v1/realtime HTTP/1.1\r\nHost: localhost\r\nOrigin: {origin}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    connection.write_all(request.as_bytes()).await.unwrap();
    let mut headers = Vec::new();
    loop {
        let mut byte = [0u8; 1];
        tokio::time::timeout(Duration::from_secs(5), connection.read_exact(&mut byte))
            .await
            .unwrap()
            .unwrap();
        headers.push(byte[0]);
        if headers.ends_with(b"\r\n\r\n") {
            break;
        }
        assert!(headers.len() < 4096);
    }
    let status = String::from_utf8(headers).unwrap();
    (connection, status, server)
}

async fn send_ws_fixture(connection: &mut TcpStream, text: &str) {
    let json: Value = serde_json::from_str(text).unwrap();
    let request_id = json["request_id"].as_str().unwrap().to_owned();
    let input = match json["type"].as_str().unwrap() {
        "start" => ClientFrame::Start {
            request_id,
            request: serde_json::from_value::<RealtimeGenerationRequest>(json["request"].clone())
                .unwrap(),
        },
        "cancel" => ClientFrame::Cancel { request_id },
        "ping" => ClientFrame::Ping { request_id },
        other => panic!("unexpected fixture frame: {other}"),
    };
    let body = input.encode().unwrap();
    let mut frame = vec![0x82];
    if body.len() < 126 {
        frame.push(0x80 | body.len() as u8);
    } else {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(body.len() as u16).to_be_bytes());
    }
    let mask = [1u8, 2, 3, 4];
    frame.extend_from_slice(&mask);
    frame.extend(
        body.iter()
            .enumerate()
            .map(|(index, byte)| *byte ^ mask[index % 4]),
    );
    connection.write_all(&frame).await.unwrap();
}

async fn recv_ws_binary(connection: &mut TcpStream) -> Vec<u8> {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let mut header = [0u8; 2];
            connection.read_exact(&mut header).await.unwrap();
            let len = match header[1] & 0x7f {
                126 => {
                    let mut len = [0u8; 2];
                    connection.read_exact(&mut len).await.unwrap();
                    u16::from_be_bytes(len) as usize
                }
                127 => panic!("test does not support 64-bit frames"),
                value => value as usize,
            };
            assert_eq!(header[1] & 0x80, 0);
            let mut body = vec![0u8; len];
            connection.read_exact(&mut body).await.unwrap();
            if header[0] & 0x0f == 2 {
                return body;
            }
            assert_eq!(header[0] & 0x0f, 0x8);
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn websocket_upgrades_and_delivers_typed_completion() {
    let (mut stream, status, _server) = websocket_client("http://localhost:1420").await;
    assert!(status.starts_with("HTTP/1.1 101"), "{status}");
    send_ws_fixture(&mut stream, r#"{"type":"ping","request_id":"check"}"#).await;
    let pong: ServerFrame = postcard::from_bytes(&recv_ws_binary(&mut stream).await).unwrap();
    assert_eq!(
        pong,
        ServerFrame::Pong {
            request_id: "check".into()
        }
    );
    send_ws_fixture(
        &mut stream,
        r#"{"type":"start","request_id":"r1","request":{"messages":[{"role":"user","content":"hello"}]}}"#,
    )
    .await;
    let started: ServerFrame = postcard::from_bytes(&recv_ws_binary(&mut stream).await).unwrap();
    assert_eq!(
        started,
        ServerFrame::Started {
            request_id: "r1".into()
        }
    );
    let delta: ServerFrame = postcard::from_bytes(&recv_ws_binary(&mut stream).await).unwrap();
    assert_eq!(
        delta,
        ServerFrame::Delta {
            request_id: "r1".into(),
            text: "你好".into()
        }
    );
    let completed: ServerFrame = postcard::from_bytes(&recv_ws_binary(&mut stream).await).unwrap();
    assert_eq!(
        completed,
        ServerFrame::Completed {
            request_id: "r1".into()
        }
    );
}

struct ReasoningBackend;

impl GenerationBackend for ReasoningBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        _cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            on_event(GenerationEvent::Reasoning("internal analysis".into()));
            on_event(GenerationEvent::Content("你好".into()));
            on_event(GenerationEvent::Complete);
            Ok(())
        })
    }
}

#[tokio::test]
async fn websocket_separates_reasoning_from_answer() {
    let (mut stream, status, _server) =
        websocket_client_with_backend("http://localhost:1420", Arc::new(ReasoningBackend)).await;
    assert!(status.starts_with("HTTP/1.1 101"), "{status}");
    send_ws_fixture(
        &mut stream,
        r#"{"type":"start","request_id":"r1","request":{"messages":[{"role":"user","content":"hello"}]}}"#,
    )
    .await;
    for expected in [
        ServerFrame::Started {
            request_id: "r1".into(),
        },
        ServerFrame::ReasoningDelta {
            request_id: "r1".into(),
            text: "internal analysis".into(),
        },
        ServerFrame::Delta {
            request_id: "r1".into(),
            text: "你好".into(),
        },
        ServerFrame::Completed {
            request_id: "r1".into(),
        },
    ] {
        let actual: ServerFrame = postcard::from_bytes(&recv_ws_binary(&mut stream).await).unwrap();
        assert_eq!(actual, expected);
    }
}

#[tokio::test]
async fn http_completion_excludes_reasoning() {
    let body = r#"{"model":"fixture","messages":[{"role":"user","content":"hello"}]}"#;
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        body,
        None,
        Arc::new(ReasoningBackend),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    let (_, body) = response.split_once("\r\n\r\n").unwrap();
    let response: Value = serde_json::from_str(body).unwrap();
    assert_eq!(response["choices"][0]["message"]["content"], "你好");
}

#[tokio::test]
async fn websocket_rejects_untrusted_origin_before_upgrade() {
    let (_stream, status, _server) = websocket_client("https://untrusted.example").await;
    assert!(status.starts_with("HTTP/1.1 403"), "{status}");
}

struct WaitForCancellationBackend;

impl GenerationBackend for WaitForCancellationBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        _on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            loop {
                if cancellation.is_cancelled() {
                    return Err(GenerationError::Cancelled);
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
    }
}

#[tokio::test]
async fn websocket_cancellation_terminates_active_generation() {
    let (mut stream, status, _server) = websocket_client_with_backend(
        "http://localhost:1420",
        Arc::new(WaitForCancellationBackend),
    )
    .await;
    assert!(status.starts_with("HTTP/1.1 101"), "{status}");
    send_ws_fixture(
        &mut stream,
        r#"{"type":"start","request_id":"first","request":{"messages":[{"role":"user","content":"hello"}]}}"#,
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Started {
            request_id: "first".into()
        }
    );
    send_ws_fixture(
        &mut stream,
        r#"{"type":"start","request_id":"second","request":{"messages":[{"role":"user","content":"hello"}]}}"#,
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Failed {
            request_id: "second".into(),
            failure: AiFailure::new(
                AiFailureClass::Busy,
                "connection already has an active request"
            )
        }
    );
    send_ws_fixture(&mut stream, r#"{"type":"cancel","request_id":"first"}"#).await;
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Cancelled {
            request_id: "first".into()
        }
    );
}

#[tokio::test]
async fn websocket_rejects_empty_successful_generation() {
    let (mut stream, status, _server) =
        websocket_client_with_backend("http://localhost:1420", Arc::new(EmptyCompletionBackend))
            .await;
    assert!(status.starts_with("HTTP/1.1 101"), "{status}");
    send_ws_fixture(
        &mut stream,
        r#"{"type":"start","request_id":"empty","request":{"messages":[{"role":"user","content":"hello"}]}}"#,
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Started {
            request_id: "empty".into(),
        }
    );
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Delta {
            request_id: "empty".into(),
            text: " ".into(),
        }
    );
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Failed {
            request_id: "empty".into(),
            failure: AiFailure::new(
                AiFailureClass::EmptyCompletion,
                "model returned an empty response"
            ),
        }
    );
}

struct DeltaThenWaitBackend;

impl GenerationBackend for DeltaThenWaitBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            on_event(GenerationEvent::Content("first".into()));
            on_event(GenerationEvent::Content("second".into()));
            loop {
                if cancellation.is_cancelled() {
                    return Err(GenerationError::Cancelled);
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
    }
}

#[tokio::test]
async fn websocket_cancellation_discards_pending_deltas_and_terminates() {
    let (mut stream, status, _server) =
        websocket_client_with_backend("http://localhost:1420", Arc::new(DeltaThenWaitBackend))
            .await;
    assert!(status.starts_with("HTTP/1.1 101"), "{status}");
    send_ws_fixture(
        &mut stream,
        r#"{"type":"start","request_id":"r","request":{"messages":[{"role":"user","content":"hello"}]}}"#,
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Started {
            request_id: "r".into()
        }
    );
    send_ws_fixture(&mut stream, r#"{"type":"cancel","request_id":"r"}"#).await;
    let mut terminal = false;
    for _ in 0..4 {
        match postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap() {
            ServerFrame::Cancelled { request_id } => {
                assert_eq!(request_id, "r");
                terminal = true;
                break;
            }
            ServerFrame::Delta { request_id, .. } => assert_eq!(request_id, "r"),
            frame => panic!("unexpected cancellation frame: {frame:?}"),
        }
    }
    assert!(terminal);
}

#[tokio::test]
async fn sse_empty_generation_emits_error_instead_of_stop() {
    let request =
        r#"{"model":"fixture","messages":[{"role":"user","content":"hello"}],"stream":true}"#;
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        request,
        None,
        Arc::new(EmptyCompletionBackend),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(
        response.contains("model returned an empty response"),
        "{response}"
    );
    assert!(
        !response.contains("\"finish_reason\":\"stop\""),
        "{response}"
    );
}

#[tokio::test]
async fn websocket_can_start_another_request_after_cancellation() {
    let (mut stream, status, _server) = websocket_client_with_backend(
        "http://localhost:1420",
        Arc::new(WaitForCancellationBackend),
    )
    .await;
    assert!(status.starts_with("HTTP/1.1 101"), "{status}");
    for request_id in ["first", "second"] {
        send_ws_fixture(
            &mut stream,
            &serde_json::json!({
                "type": "start", "request_id": request_id,
                "request": { "messages": [{ "role": "user", "content": "hello" }] }
            })
            .to_string(),
        )
        .await;
        assert_eq!(
            postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
            ServerFrame::Started {
                request_id: request_id.into()
            }
        );
        send_ws_fixture(
            &mut stream,
            &serde_json::json!({
                "type": "cancel", "request_id": request_id
            })
            .to_string(),
        )
        .await;
        assert_eq!(
            postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
            ServerFrame::Cancelled {
                request_id: request_id.into()
            }
        );
    }
}

struct OverflowBackend;

impl GenerationBackend for OverflowBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            for _ in 0..200 {
                on_event(GenerationEvent::Content("x".repeat(2048)));
                if cancellation.is_cancelled() {
                    return Err(GenerationError::Cancelled);
                }
            }
            on_event(GenerationEvent::Complete);
            Ok(())
        })
    }
}

#[tokio::test]
async fn websocket_backpressure_is_failure_not_user_cancellation() {
    let (mut stream, status, _server) =
        websocket_client_with_backend("http://localhost:1420", Arc::new(OverflowBackend)).await;
    assert!(status.starts_with("HTTP/1.1 101"), "{status}");
    send_ws_fixture(
        &mut stream,
        r#"{"type":"start","request_id":"overflow","request":{"messages":[{"role":"user","content":"hello"}]}}"#,
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Started {
            request_id: "overflow".into()
        }
    );
    let mut failure = None;
    for _ in 0..40 {
        match postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap() {
            ServerFrame::Delta { request_id, .. } => assert_eq!(request_id, "overflow"),
            ServerFrame::Failed {
                request_id,
                failure: error,
            } => {
                assert_eq!(request_id, "overflow");
                failure = Some(error.detail);
                break;
            }
            other => panic!("expected backpressure failure, received {other:?}"),
        }
    }
    assert!(
        failure
            .as_deref()
            .is_some_and(|message| message.contains("consumer capacity")),
        "expected explicit backpressure failure, got {failure:?}"
    );
}

struct CancellationObservedBackend(Arc<AtomicBool>);

impl GenerationBackend for CancellationObservedBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        _on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            loop {
                if cancellation.is_cancelled() {
                    self.0.store(true, Ordering::SeqCst);
                    return Err(GenerationError::Cancelled);
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
    }
}

#[tokio::test]
async fn websocket_disconnect_cancels_generation_worker() {
    let cancelled = Arc::new(AtomicBool::new(false));
    let (mut stream, status, _server) = websocket_client_with_backend(
        "http://localhost:1420",
        Arc::new(CancellationObservedBackend(cancelled.clone())),
    )
    .await;
    assert!(status.starts_with("HTTP/1.1 101"), "{status}");
    send_ws_fixture(
        &mut stream,
        r#"{"type":"start","request_id":"gone","request":{"messages":[{"role":"user","content":"hello"}]}}"#,
    )
    .await;
    assert_eq!(
        postcard::from_bytes::<ServerFrame>(&recv_ws_binary(&mut stream).await).unwrap(),
        ServerFrame::Started {
            request_id: "gone".into()
        }
    );
    drop(stream);
    tokio::time::timeout(Duration::from_secs(3), async {
        while !cancelled.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("disconnect should cancel the active generation");
}

struct ToolBackend {
    calls: Vec<ToolCall>,
}

impl GenerationBackend for ToolBackend {
    fn tool_support(&self) -> ToolSupport {
        ToolSupport::Supported
    }

    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            if cancellation.is_cancelled() {
                return Err(GenerationError::Cancelled);
            }
            if request
                .messages
                .last()
                .is_some_and(|message| message.tool_call_id.is_some())
            {
                let message = request.messages.last().unwrap();
                assert_eq!(message.tool_call_id.as_deref(), Some("call_fixture"));
                assert_eq!(message.content, r#"{"entry_id":17}"#);
                assert_eq!(request.messages[1].tool_calls[0].name, "lookup");
                on_event(GenerationEvent::Content("Grounded final response".into()));
            } else if !self.calls.is_empty() {
                on_event(GenerationEvent::ToolCalls(self.calls.clone()));
            } else {
                on_event(GenerationEvent::Content("Ignored tool choice".into()));
            }
            on_event(GenerationEvent::Complete);
            Ok(())
        })
    }
}

fn lookup_call() -> ToolCall {
    ToolCall {
        id: "call_fixture".into(),
        name: "lookup".into(),
        arguments: r#"{"text":"你好"}"#.into(),
    }
}

fn tool_request(stream: bool) -> Value {
    serde_json::json!({"model":"fixture","stream":stream,"messages":[{"role":"user","content":"Read an entry"}],"tools":[{"type":"function","function":{"name":"lookup","description":"Read an entry","parameters":{"type":"object","properties":{"text":{"type":"string"}},"required":["text"],"additionalProperties":false}}}],"tool_choice":"required"})
}

#[tokio::test]
async fn native_tool_json_and_sse_preserve_calls_and_correlated_history() {
    for streaming in [false, true] {
        let request = tool_request(streaming);
        let response = send_with_backend(
            "POST",
            "/v1/chat/completions",
            &request.to_string(),
            None,
            Arc::new(ToolBackend {
                calls: vec![lookup_call()],
            }),
        )
        .await;
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        assert!(
            response.contains("call_fixture")
                && response.contains("tool_calls")
                && response.contains("lookup"),
            "{response}"
        );
        assert!(!response.contains("empty response"), "{response}");
        if streaming {
            assert!(response.contains("[DONE]"), "{response}");
        }
        let mut followup = tool_request(streaming);
        followup["tool_choice"] = serde_json::json!("none");
        followup["messages"].as_array_mut().unwrap().extend([
            serde_json::json!({"role":"assistant","content":null,"tool_calls":[{"id":"call_fixture","type":"function","function":{"name":"lookup","arguments":r#"{"text":"你好"}"#}}]}),
            serde_json::json!({"role":"tool","tool_call_id":"call_fixture","content":r#"{"entry_id":17}"#}),
        ]);
        let response = send_with_backend(
            "POST",
            "/v1/chat/completions",
            &followup.to_string(),
            None,
            Arc::new(ToolBackend {
                calls: vec![lookup_call()],
            }),
        )
        .await;
        assert!(
            response.starts_with("HTTP/1.1 200") && response.contains("Grounded final response"),
            "{response}"
        );
    }
}

#[tokio::test]
async fn tool_outputs_reject_malformed_unknown_duplicate_and_prohibited_calls() {
    let mut unknown = lookup_call();
    unknown.name = "unknown".into();
    let mut malformed = lookup_call();
    malformed.arguments = "[1]".into();
    for streaming in [false, true] {
        for calls in [
            vec![unknown.clone()],
            vec![malformed.clone()],
            vec![lookup_call(), lookup_call()],
        ] {
            let response = send_with_backend(
                "POST",
                "/v1/chat/completions",
                &tool_request(streaming).to_string(),
                None,
                Arc::new(ToolBackend { calls }),
            )
            .await;
            if streaming {
                assert!(
                    response.contains("error")
                        && !response.contains("\"finish_reason\":\"tool_calls\""),
                    "{response}"
                );
            } else {
                assert!(response.starts_with("HTTP/1.1 502"), "{response}");
            }
        }
        let mut request = tool_request(streaming);
        request["tool_choice"] = serde_json::json!("none");
        let response = send_with_backend(
            "POST",
            "/v1/chat/completions",
            &request.to_string(),
            None,
            Arc::new(ToolBackend {
                calls: vec![lookup_call()],
            }),
        )
        .await;
        assert!(
            response.contains("invalid or repeated tool calls"),
            "{response}"
        );
        let response = send_with_backend(
            "POST",
            "/v1/chat/completions",
            &tool_request(streaming).to_string(),
            None,
            Arc::new(ToolBackend { calls: vec![] }),
        )
        .await;
        assert!(
            response.contains("did not honor required tool choice"),
            "{response}"
        );
    }
}

#[tokio::test]
async fn tool_input_rejects_orphans_and_combined_structured_generation() {
    let mut request = tool_request(false);
    request["messages"] =
        serde_json::json!([{"role":"tool","content":"orphan","tool_call_id":"missing"}]);
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        &request.to_string(),
        None,
        Arc::new(ToolBackend { calls: vec![] }),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 400"), "{response}");
    let mut request = tool_request(false);
    request["response_format"] = serde_json::json!({"type":"json_schema","json_schema":{"name":"sentence_pair","strict":true,"schema":crate::contract_schema::schema_for(&zipeek_ai_core::GenerationFormat::SentencePair).unwrap()}});
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        &request.to_string(),
        None,
        Arc::new(ToolBackend { calls: vec![] }),
    )
    .await;
    assert!(
        response.starts_with("HTTP/1.1 501") && response.contains("separate turns"),
        "{response}"
    );
}

#[tokio::test]
async fn tool_sse_preserves_multibyte_argument_fragments() {
    let mut call = lookup_call();
    call.arguments = serde_json::json!({"text":"\u{4f60}".repeat(6000)}).to_string();
    let expected = call.arguments.clone();
    let response = send_with_backend(
        "POST",
        "/v1/chat/completions",
        &tool_request(true).to_string(),
        None,
        Arc::new(ToolBackend { calls: vec![call] }),
    )
    .await;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    let mut arguments = String::new();
    let mut named_fragments = 0;
    let mut fragments = 0;
    for line in response
        .lines()
        .filter_map(|line| line.strip_prefix("data: "))
    {
        if line == "[DONE]" {
            continue;
        }
        let event: Value = serde_json::from_str(line).unwrap();
        assert!(event.get("error").is_none(), "{event}");
        if let Some(calls) = event["choices"][0]["delta"]["tool_calls"].as_array() {
            for call in calls {
                assert_eq!(call["index"], 0);
                if call["function"].get("name").is_some() {
                    named_fragments += 1;
                }
                arguments.push_str(call["function"]["arguments"].as_str().unwrap());
                fragments += 1;
            }
        }
    }
    assert_eq!(arguments, expected);
    assert_eq!(named_fragments, 1);
    assert!(fragments > 1);
}
