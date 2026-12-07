use serde_json::{Value, json};
use std::{
    cell::Cell,
    io::{Read, Write},
    net::TcpListener,
    rc::Rc,
    sync::mpsc,
    thread,
    time::Duration,
};
use zipeek_ai_client::{AiClient, AiClientError};
use zipeek_ai_protocol::tool_calling::{
    FunctionDefinition, ToolDefinition, ToolMessage, ToolRole, ToolType,
};
use zipeek_ai_tools::{
    ToolCancellation, ToolExecutionLimits, ToolExecutor, ToolRegistry, ToolSessionRequest,
};

struct Reply {
    body: String,
    content_type: &'static str,
}

fn calls(ids: &[(&str, u32)]) -> Reply {
    Reply { body: json!({"choices":[{"message":{"role":"assistant","content":null,"tool_calls":ids.iter().map(|(id, value)| json!({"id":id,"type":"function","function":{"name":"lookup","arguments":json!({"id":value}).to_string()}})).collect::<Vec<_>>()},"finish_reason":"tool_calls"}]}).to_string(), content_type: "application/json" }
}

fn final_reply() -> Reply {
    Reply {
        body: format!(
            "data: {}\n\ndata: [DONE]\n\n",
            json!({"choices":[{"index":0,"delta":{"content":"{\"ok\":true}"},"finish_reason":"stop"}]})
        ),
        content_type: "text/event-stream",
    }
}

fn server(replies: Vec<Reply>) -> (AiClient, mpsc::Receiver<Value>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        for reply in replies {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut data = Vec::new();
            let mut chunk = [0; 8192];
            loop {
                let bytes = stream.read(&mut chunk).unwrap();
                assert_ne!(bytes, 0);
                data.extend_from_slice(&chunk[..bytes]);
                if let Some(end) = data.windows(4).position(|window| window == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&data[..end]);
                    let length: usize = headers
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(str::trim)
                                .map(str::to_owned)
                        })
                        .unwrap()
                        .parse()
                        .unwrap();
                    if data.len() >= end + 4 + length {
                        sender
                            .send(serde_json::from_slice(&data[end + 4..end + 4 + length]).unwrap())
                            .unwrap();
                        break;
                    }
                }
            }
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", reply.content_type, reply.body.len(), reply.body).unwrap();
        }
    });
    (
        AiClient::new(&format!("http://{address}/v1/"), "fixture").unwrap(),
        receiver,
        worker,
    )
}

fn definition() -> ToolDefinition {
    ToolDefinition {
        kind: ToolType::Function,
        function: FunctionDefinition {
            name: "lookup".into(),
            description: "Read-only fixture lookup".into(),
            parameters: json!({"type":"object","properties":{"id":{"type":"integer","minimum":1,"maximum":10}},"required":["id"],"additionalProperties":false}),
            strict: Some(true),
        },
    }
}

fn registry(counter: Rc<Cell<usize>>) -> ToolRegistry {
    let mut registry = ToolRegistry::default();
    registry
        .register(definition(), move |arguments| {
            counter.set(counter.get() + 1);
            async move { Ok(json!({"entry_id":arguments["id"],"meaning":"fixture"})) }
        })
        .unwrap();
    registry
}

fn request(registry: &ToolRegistry, limits: ToolExecutionLimits) -> ToolSessionRequest<'_> {
    ToolSessionRequest {
        messages: vec![ToolMessage::text(
            ToolRole::User,
            "Read two fixture entries",
        )],
        registry,
        api_key: "",
        limits,
    }
}

fn parse_final(content: &str) -> Result<Value, AiClientError> {
    let value: Value = serde_json::from_str(content)
        .map_err(|_| AiClientError("Invalid final fixture JSON".into()))?;
    if value != json!({"ok":true}) {
        return Err(AiClientError("Final fixture contract failed".into()));
    }
    Ok(value)
}

#[tokio::test]
async fn real_http_exchange_returns_correlated_results_and_validated_final_sse() {
    let (client, requests, worker) = server(vec![calls(&[("a", 1), ("b", 2)]), final_reply()]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let result = ToolExecutor::new(client)
        .run(
            request(&registry, ToolExecutionLimits::default()),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
            parse_final,
        )
        .await
        .unwrap();
    assert_eq!(result.tool_calls, 2);
    assert_eq!(result.value, json!({"ok":true}));
    assert_eq!(counter.get(), 2);
    let initial = requests.recv().unwrap();
    assert_eq!(initial["tools"][0]["function"]["name"], "lookup");
    assert_eq!(initial["stream"], true);
    let followup = requests.recv().unwrap();
    assert!(followup["messages"][1]["content"].is_null());
    assert_eq!(followup["messages"][2]["role"], "tool");
    assert_eq!(followup["messages"][2]["tool_call_id"], "a");
    assert_eq!(followup["messages"][3]["tool_call_id"], "b");
    worker.join().unwrap();
}

#[tokio::test]
async fn schema_and_invocation_limits_fail_before_dispatch() {
    for (reply, limits) in [
        (calls(&[("a", 0)]), ToolExecutionLimits::default()),
        (
            calls(&[("a", 1), ("b", 2)]),
            ToolExecutionLimits {
                max_calls: 1,
                ..ToolExecutionLimits::default()
            },
        ),
    ] {
        let (client, _requests, worker) = server(vec![reply]);
        let counter = Rc::new(Cell::new(0));
        let registry = registry(counter.clone());
        let (_, cancellation) = ToolCancellation::new();
        assert!(
            ToolExecutor::new(client)
                .run(
                    request(&registry, limits),
                    cancellation,
                    tokio::time::sleep(Duration::from_secs(5)),
                    parse_final
                )
                .await
                .is_err()
        );
        assert_eq!(counter.get(), 0);
        worker.join().unwrap();
    }
}

#[tokio::test]
async fn repeated_lookups_and_oversized_results_stop_the_loop() {
    for (replies, limits) in [
        (
            vec![calls(&[("a", 1)]), calls(&[("b", 1)])],
            ToolExecutionLimits::default(),
        ),
        (
            vec![calls(&[("a", 1)])],
            ToolExecutionLimits {
                max_result_bytes: 4,
                ..ToolExecutionLimits::default()
            },
        ),
    ] {
        let (client, _requests, worker) = server(replies);
        let counter = Rc::new(Cell::new(0));
        let registry = registry(counter.clone());
        let (_, cancellation) = ToolCancellation::new();
        assert!(
            ToolExecutor::new(client)
                .run(
                    request(&registry, limits),
                    cancellation,
                    tokio::time::sleep(Duration::from_secs(5)),
                    parse_final
                )
                .await
                .is_err()
        );
        assert_eq!(counter.get(), 1);
        worker.join().unwrap();
    }
}

#[tokio::test]
async fn cancellation_and_deadline_drop_an_awaiting_handler() {
    for cancel in [false, true] {
        let (client, _requests, worker) = server(vec![calls(&[("a", 1)])]);
        let invoked = Rc::new(Cell::new(false));
        let dropped = Rc::new(Cell::new(false));
        let mut registry = ToolRegistry::default();
        let seen = invoked.clone();
        let released = dropped.clone();
        registry
            .register(definition(), move |_| {
                seen.set(true);
                let released = released.clone();
                async move {
                    let _guard = DropGuard(released);
                    std::future::pending::<Result<Value, AiClientError>>().await
                }
            })
            .unwrap();
        let (handle, cancellation) = ToolCancellation::new();
        let deadline = async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            if cancel {
                handle.cancel();
                std::future::pending::<()>().await;
            }
        };
        let result = ToolExecutor::new(client)
            .run(
                request(&registry, ToolExecutionLimits::default()),
                cancellation,
                deadline,
                parse_final,
            )
            .await;
        assert!(result.is_err());
        assert!(invoked.get());
        assert!(dropped.get());
        worker.join().unwrap();
    }
}

struct DropGuard(Rc<Cell<bool>>);
impl Drop for DropGuard {
    fn drop(&mut self) {
        self.0.set(true);
    }
}
