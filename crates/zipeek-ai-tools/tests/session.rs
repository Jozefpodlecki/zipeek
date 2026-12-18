use mpsc::Receiver;
use serde_json::{Value, json};
use std::future;
use std::{
    cell::{Cell, RefCell},
    io::{Read, Write},
    net::TcpListener,
    rc::Rc,
    sync::mpsc,
    thread,
    time::Duration,
};
use thread::JoinHandle;
use zipeek_ai_client::ContextBudget;
use zipeek_ai_client::*;
use zipeek_ai_tools::*;

struct Reply {
    body: String,
    content_type: &'static str,
}

#[tokio::test]
async fn observer_captures_effective_turns_without_changing_validation() {
    let (client, requests, worker) = server(vec![final_reply()]);
    let registry = ToolRegistry::default();
    let (_, cancellation) = ToolCancellation::new();
    let observed = Rc::new(RefCell::new(Vec::new()));
    let output = observed.clone();
    let result = ToolExecutor::new(client)
        .run_observed(
            request(&registry, ToolExecutionLimits::default()),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
            parse_final,
            Rc::new(move |event| match event {
                ToolSessionEvent::Request { turn, payload } => {
                    output.borrow_mut().push((turn, "request", payload))
                }
                ToolSessionEvent::Response { turn, payload } => {
                    output.borrow_mut().push((turn, "response", payload))
                }
                ToolSessionEvent::Update(_) => {}
            }),
        )
        .await
        .unwrap();
    assert_eq!(result.value, json!({"ok":true}));
    let actual = requests.recv().unwrap();
    let events = observed.borrow();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].0, 1);
    assert_eq!(events[0].2["messages"], actual["messages"]);
    assert_eq!(events[0].2["tools"], actual["tools"]);
    assert_eq!(events[1].2["message"]["content"], "{\"ok\":true}");
    worker.join().unwrap();
}

#[tokio::test]
async fn malformed_final_json_requests_a_constrained_tool_free_turn() {
    let malformed = Reply { body: json!({"choices":[{"message":{"role":"assistant","content":"{\"ok\":true"},"finish_reason":"stop"}]}).to_string(), content_type:"application/json" };
    let (client, requests, worker) = server(vec![malformed, final_reply()]);
    let registry = registry(Rc::new(Cell::new(0)));
    let (_, cancellation) = ToolCancellation::new();
    let mut input = request(&registry, ToolExecutionLimits::default());
    input.options.final_response_format = Some(ResponseFormat::strict_schema("fixture", json!({"type":"object","additionalProperties":false,"required":["ok"],"properties":{"ok":{"type":"boolean"}}})));
    let result = ToolExecutor::new(client).run(input, cancellation, tokio::time::sleep(Duration::from_secs(5)), parse_final).await.unwrap();
    assert_eq!(result.inference_requests, 2);
    assert_eq!(result.tool_calls, 0);
    requests.recv().unwrap();
    let final_request = requests.recv().unwrap();
    assert_eq!(final_request["tool_choice"], "none");
    assert_eq!(final_request["tools"], json!([]));
    assert_eq!(final_request["response_format"]["type"], "json_schema");
    worker.join().unwrap();
}

fn calls(ids: &[(&str, u32)]) -> Reply {
    Reply { body: json!({"choices":[{"message":{"role":"assistant","content":null,"tool_calls":ids.iter().map(|(id, value)| json!({"id":id,"type":"function","function":{"name":"lookup","arguments":json!({"id":value}).to_string()}})).collect::<Vec<_>>()},"finish_reason":"tool_calls"}]}).to_string(), content_type: "application/json" }
}

#[tokio::test]
async fn unavailable_lookup_can_retry_and_only_success_is_reused() {
    let (client, requests, worker) = server(vec![calls(&[("a", 1)]), calls(&[("b", 1)]), final_reply()]);
    let attempts = Rc::new(Cell::new(0));
    let counter = attempts.clone();
    let mut registry = ToolRegistry::default();
    registry.register_with_rejections(definition(), move |_| {
        counter.set(counter.get() + 1);
        let attempt = counter.get();
        async move {
            Ok(if attempt == 1 {
                ToolOutcome::Unavailable(json!({"status":"unavailable"}))
            } else {
                ToolOutcome::Success(json!({"meaning":"recovered evidence"}))
            })
        }
    }).unwrap();
    let (_, cancellation) = ToolCancellation::new();
    let result = ToolExecutor::new(client).run(request(&registry, ToolExecutionLimits::default()), cancellation,
        tokio::time::sleep(Duration::from_secs(5)), parse_final).await.unwrap();
    assert_eq!(attempts.get(), 2);
    assert_eq!(result.tool_calls, 1);
    assert_eq!(result.rejected_calls, 1);
    requests.recv().unwrap();
    requests.recv().unwrap();
    let final_request = requests.recv().unwrap();
    assert!(final_request["messages"].to_string().contains("recovered evidence"));
    worker.join().unwrap();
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

fn reasoning_only_stop(streaming: bool) -> Reply {
    if streaming {
        Reply {
            body: format!(
                "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
                json!({"choices":[{"index":0,"delta":{"reasoning_content":"fixture reasoning"},"finish_reason":null}]}),
                json!({"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]})
            ),
            content_type: "text/event-stream",
        }
    } else {
        Reply {
            body: json!({"choices":[{"message":{"role":"assistant","content":null,"reasoning_content":"fixture reasoning"},"finish_reason":"stop"}]}).to_string(),
            content_type: "application/json",
        }
    }
}

fn server(replies: Vec<Reply>) -> (AiClient, Receiver<Value>, JoinHandle<()>) {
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
        options: Default::default(),
    }
}

fn parse_final(content: &str) -> Result<Value, AiClientError> {
    let value: Value = serde_json::from_str(content)
        .map_err(|_| AiClientError::Message("Invalid final fixture JSON".into()))?;
    if value != json!({"ok":true}) {
        return Err(AiClientError::Message(
            "Final fixture contract failed".into(),
        ));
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
async fn empty_completion_retries_once_without_dispatching_a_handler() {
    let empty = Reply {
        body: json!({"choices":[{"message":{"role":"assistant","content":null},"finish_reason":"stop"}]}).to_string(),
        content_type: "application/json",
    };
    let (client, requests, worker) = server(vec![empty, calls(&[("a", 1)]), final_reply()]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let mut input = request(&registry, ToolExecutionLimits::default());
    input.options.retry_empty_turn = true;
    input.options.require_initial_tool = true;
    let result = ToolExecutor::new(client)
        .run(
            input,
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
            parse_final,
        )
        .await
        .unwrap();
    assert_eq!(result.tool_calls, 1);
    assert_eq!(counter.get(), 1);
    let initial = requests.recv().unwrap();
    let retry = requests.recv().unwrap();
    assert_eq!(initial["messages"][0], retry["messages"][0]);
    assert_eq!(retry["messages"].as_array().unwrap().len(), 2);
    assert!(
        retry["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("previous completion was empty")
    );
    assert_eq!(initial["tools"], retry["tools"]);
    assert_eq!(retry["tool_choice"], "required");
    assert_eq!(initial["tool_choice"], "required");
    let followup = requests.recv().unwrap();
    assert_eq!(followup["tool_choice"], "auto");
    assert!(
        followup["messages"]
            .as_array()
            .unwrap()
            .iter()
            .any(|message| message["role"] == "tool" && message["tool_call_id"] == "a")
    );
    worker.join().unwrap();
}

#[tokio::test]
async fn evidence_collection_retains_tool_result_on_reasoning_only_stop() {
    for streaming in [true, false] {
        let (client, requests, worker) =
            server(vec![calls(&[("a", 1)]), reasoning_only_stop(streaming)]);
        let counter = Rc::new(Cell::new(0));
        let registry = registry(counter.clone());
        let (_, cancellation) = ToolCancellation::new();
        let mut input = request(&registry, ToolExecutionLimits::default());
        input.options.streaming = streaming;
        input.options.retry_empty_turn = true;
        input.options.require_initial_tool = true;
        let result = ToolExecutor::new(client)
            .collect_evidence(
                input,
                cancellation,
                tokio::time::sleep(Duration::from_secs(5)),
            )
            .await
            .unwrap();
        assert_eq!(
            result.termination,
            ToolSessionTermination::EmptyStopAfterTools
        );
        assert_eq!(result.tool_calls, 1);
        assert_eq!(counter.get(), 1);
        assert_eq!(result.history.len(), 3);
        assert_eq!(result.history[2].role, ToolRole::Tool);
        assert_eq!(result.history[2].tool_call_id.as_deref(), Some("a"));
        assert_eq!(
            serde_json::from_str::<Value>(result.history[2].content.as_deref().unwrap()).unwrap()["entry_id"],
            1
        );
        zipeek_ai_protocol::tool_calling::validate_conversation(&result.history).unwrap();
        assert_eq!(requests.recv().unwrap()["tool_choice"], "required");
        assert_eq!(requests.recv().unwrap()["messages"][2]["tool_call_id"], "a");
        worker.join().unwrap();
        assert!(requests.try_recv().is_err());
    }
}

#[tokio::test]
async fn strict_final_text_session_rejects_reasoning_only_stop_after_tools() {
    let (client, _requests, worker) = server(vec![calls(&[("a", 1)]), reasoning_only_stop(true)]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let mut input = request(&registry, ToolExecutionLimits::default());
    input.options.retry_empty_turn = false;
    let result = ToolExecutor::new(client)
        .run(
            input,
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
            parse_final,
        )
        .await;
    assert!(result.is_err());
    assert_eq!(counter.get(), 1);
    worker.join().unwrap();
}

#[tokio::test]
async fn evidence_collection_does_not_accept_provider_errors_as_clean_stops() {
    let provider_error = Reply {
        body: format!(
            "data: {}\n\n",
            json!({"error":{"message":"empty response"}})
        ),
        content_type: "text/event-stream",
    };
    let (client, _requests, worker) = server(vec![calls(&[("a", 1)]), provider_error]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let mut input = request(&registry, ToolExecutionLimits::default());
    input.options.retry_empty_turn = false;
    let result = ToolExecutor::new(client)
        .collect_evidence(
            input,
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await;
    assert!(result.is_err());
    assert_eq!(counter.get(), 1);
    worker.join().unwrap();
}

#[tokio::test]
async fn evidence_collection_requires_an_actual_tool_invocation() {
    for reply in [reasoning_only_stop(true), final_reply()] {
        let (client, _requests, worker) = server(vec![reply]);
        let counter = Rc::new(Cell::new(0));
        let registry = registry(counter.clone());
        let (_, cancellation) = ToolCancellation::new();
        let mut input = request(&registry, ToolExecutionLimits::default());
        input.options.retry_empty_turn = false;
        let result = ToolExecutor::new(client)
            .collect_evidence(
                input,
                cancellation,
                tokio::time::sleep(Duration::from_secs(5)),
            )
            .await;
        assert!(result.is_err());
        assert_eq!(counter.get(), 0);
        worker.join().unwrap();
    }
}

#[tokio::test]
async fn invalid_schema_fails_before_dispatch() {
    let (client, _requests, worker) = server(vec![calls(&[("a", 0)])]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    assert!(
        ToolExecutor::new(client)
            .run(
                request(&registry, ToolExecutionLimits::default()),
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

#[tokio::test]
async fn excess_tool_batch_is_discarded_and_final_answer_requested() {
    let (client, requests, worker) = server(vec![calls(&[("a", 1), ("b", 2)]), final_reply()]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let limits = ToolExecutionLimits {
        max_calls: 1,
        ..Default::default()
    };
    let result = ToolExecutor::new(client)
        .run(
            request(&registry, limits),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
            parse_final,
        )
        .await
        .unwrap();
    assert_eq!(result.tool_calls, 0);
    assert_eq!(counter.get(), 0);
    assert_eq!(requests.recv().unwrap()["tool_choice"], "auto");
    let final_request = requests.recv().unwrap();
    assert_eq!(final_request["tool_choice"], "none");
    assert_eq!(final_request["messages"].as_array().unwrap().len(), 2);
    assert_eq!(result.value, json!({"ok":true}));
    worker.join().unwrap();
}

#[tokio::test]
async fn exhausted_budget_preserves_correlated_results_for_final_answer() {
    let (client, requests, worker) = server(vec![calls(&[("a", 1)]), final_reply()]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let limits = ToolExecutionLimits {
        max_calls: 1,
        ..Default::default()
    };
    let result = ToolExecutor::new(client)
        .run(
            request(&registry, limits),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
            parse_final,
        )
        .await
        .unwrap();
    assert_eq!(result.tool_calls, 1);
    assert_eq!(counter.get(), 1);
    let _ = requests.recv().unwrap();
    let final_request = requests.recv().unwrap();
    assert_eq!(final_request["tool_choice"], "none");
    assert_eq!(final_request["messages"][2]["tool_call_id"], "a");
    assert_eq!(final_request["messages"][3]["role"], "user");
    worker.join().unwrap();
}

#[tokio::test]
async fn oversized_result_stops_final_text_session() {
    let (client, _requests, worker) = server(vec![calls(&[("a", 1)])]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let limits = ToolExecutionLimits { max_result_bytes: 4, ..ToolExecutionLimits::default() };
    assert!(ToolExecutor::new(client).run(request(&registry, limits), cancellation,
        tokio::time::sleep(Duration::from_secs(5)), parse_final).await.is_err());
    assert_eq!(counter.get(), 1);
    worker.join().unwrap();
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
                    future::pending::<Result<Value, AiClientError>>().await
                }
            })
            .unwrap();
        let (handle, cancellation) = ToolCancellation::new();
        let deadline = async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            if cancel {
                handle.cancel();
                future::pending::<()>().await;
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

#[tokio::test]
async fn evidence_collection_retains_success_and_correlates_correctable_lookup_rejection() {
    let (client, requests, worker) = server(vec![
        calls(&[("a", 1), ("b", 2)]),
        reasoning_only_stop(true),
    ]);
    let counter = Rc::new(Cell::new(0));
    let mut registry = ToolRegistry::default();
    let invoked = counter.clone();
    registry
        .register_with_rejections(definition(), move |arguments| {
            invoked.set(invoked.get() + 1);
            async move {
                if arguments["id"] == 2 {
                    Ok(ToolOutcome::Rejected(ToolRejection::InvalidArguments(
                        "Supply a written form or Pinyin".into(),
                    )))
                } else {
                    Ok(ToolOutcome::Success(json!({"entry_id":1})))
                }
            }
        })
        .unwrap();
    let (_, cancellation) = ToolCancellation::new();
    let result = ToolExecutor::new(client)
        .collect_evidence(
            request(&registry, ToolExecutionLimits::default()),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await
        .unwrap();
    assert_eq!(counter.get(), 2);
    assert_eq!(result.tool_calls, 1);
    assert_eq!(result.rejected_calls, 1);
    assert_eq!(
        result.termination,
        ToolSessionTermination::EmptyStopAfterTools
    );
    assert_eq!(result.history[2].tool_call_id.as_deref(), Some("a"));
    assert_eq!(result.history[3].tool_call_id.as_deref(), Some("b"));
    zipeek_ai_protocol::tool_calling::validate_conversation(&result.history).unwrap();
    let _ = requests.recv().unwrap();
    let followup = requests.recv().unwrap();
    let rejection: Value =
        serde_json::from_str(followup["messages"][3]["content"].as_str().unwrap()).unwrap();
    assert_eq!(rejection["tool_error"]["code"], "invalid_arguments");
    worker.join().unwrap();
}

#[tokio::test]
async fn evidence_collection_rejects_bad_schema_and_allows_corrected_call() {
    let (client, requests, worker) = server(vec![
        calls(&[("a", 0)]),
        calls(&[("b", 1)]),
        reasoning_only_stop(true),
    ]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let result = ToolExecutor::new(client)
        .collect_evidence(
            request(&registry, ToolExecutionLimits::default()),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await
        .unwrap();
    assert_eq!(counter.get(), 1);
    assert_eq!(result.tool_calls, 1);
    assert_eq!(result.rejected_calls, 1);
    let _ = requests.recv().unwrap();
    let correction = requests.recv().unwrap();
    let rejection: Value =
        serde_json::from_str(correction["messages"][2]["content"].as_str().unwrap()).unwrap();
    assert_eq!(rejection["tool_error"]["code"], "invalid_arguments");
    let _ = requests.recv().unwrap();
    worker.join().unwrap();
}

#[tokio::test]
async fn rejected_only_session_cannot_become_evidence() {
    let (client, _requests, worker) = server(vec![calls(&[("a", 0)]), reasoning_only_stop(true)]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let result = ToolExecutor::new(client)
        .collect_evidence(
            request(&registry, ToolExecutionLimits::default()),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await;
    assert!(result.is_err());
    assert_eq!(counter.get(), 0);
    worker.join().unwrap();
}

#[tokio::test]
async fn repeated_lookup_counts_against_budget_without_redispatch() {
    let (client, _requests, worker) = server(vec![
        calls(&[("a", 1)]),
        calls(&[("b", 1)]),
        reasoning_only_stop(true),
    ]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let limits = ToolExecutionLimits {
        max_calls: 2,
        ..ToolExecutionLimits::default()
    };
    let result = ToolExecutor::new(client)
        .collect_evidence(
            request(&registry, limits),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await
        .unwrap();
    assert_eq!(counter.get(), 1);
    assert_eq!(result.tool_calls, 1);
    assert_eq!(result.rejected_calls, 1);
    let correction: Value =
        serde_json::from_str(result.history[4].content.as_deref().unwrap()).unwrap();
    assert_eq!(correction["tool_error"]["code"], "repeated_lookup");
    worker.join().unwrap();
}

#[tokio::test]
async fn final_text_duplicate_lookup_uses_existing_evidence_without_restarting_attempt() {
    let (client, requests, worker) = server(vec![calls(&[("a", 1)]), calls(&[("b", 1)]), final_reply()]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let result = ToolExecutor::new(client).run(
        request(&registry, ToolExecutionLimits::default()), cancellation,
        tokio::time::sleep(Duration::from_secs(5)), parse_final,
    ).await.unwrap();
    assert_eq!(counter.get(), 1);
    assert_eq!(result.tool_calls, 1);
    assert_eq!(result.rejected_calls, 1);
    assert_eq!(result.inference_requests, 3);
    assert_eq!(result.value, json!({"ok":true}));
    requests.recv().unwrap();
    requests.recv().unwrap();
    let final_request = requests.recv().unwrap();
    assert_eq!(final_request["tool_choice"], "none");
    let correction: Value = serde_json::from_str(final_request["messages"][4]["content"].as_str().unwrap()).unwrap();
    assert_eq!(correction["tool_error"]["code"], "repeated_lookup");
    worker.join().unwrap();
}

#[tokio::test]
async fn rejected_requests_count_against_invocation_limit() {
    let (client, _requests, worker) = server(vec![calls(&[("a", 0)]), calls(&[("b", 1)])]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let limits = ToolExecutionLimits {
        max_calls: 1,
        ..ToolExecutionLimits::default()
    };
    let result = ToolExecutor::new(client)
        .collect_evidence(
            request(&registry, limits),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await;
    assert!(result.is_err());
    assert_eq!(counter.get(), 0);
    worker.join().unwrap();
}

#[tokio::test]
async fn oversized_evidence_result_is_rejected_and_can_be_narrowed() {
    let (client, _requests, worker) = server(vec![
        calls(&[("a", 1)]),
        calls(&[("b", 2)]),
        reasoning_only_stop(true),
    ]);
    let mut registry = ToolRegistry::default();
    registry
        .register(definition(), |arguments| async move {
            Ok(if arguments["id"] == 1 {
                json!({"value":"x".repeat(1024)})
            } else {
                json!({"value":"narrow"})
            })
        })
        .unwrap();
    let (_, cancellation) = ToolCancellation::new();
    let limits = ToolExecutionLimits {
        max_result_bytes: 256,
        ..ToolExecutionLimits::default()
    };
    let result = ToolExecutor::new(client)
        .collect_evidence(
            request(&registry, limits),
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await
        .unwrap();
    assert_eq!(result.tool_calls, 1);
    assert_eq!(result.rejected_calls, 1);
    let correction: Value =
        serde_json::from_str(result.history[2].content.as_deref().unwrap()).unwrap();
    assert_eq!(correction["tool_error"]["code"], "result_too_large");
    worker.join().unwrap();
}

#[tokio::test]
async fn evidence_compaction_keeps_exact_results_outside_provider_window() {
    let (client, requests, worker) = server(vec![
        calls(&[("old", 1)]),
        calls(&[("recent", 2)]),
        reasoning_only_stop(true),
    ]);
    let mut registry = ToolRegistry::default();
    registry
        .register(definition(), |arguments| async move {
            Ok(json!({"entry_id":arguments["id"],"meaning":"x".repeat(1100)}))
        })
        .unwrap();
    let mut input = request(
        &registry,
        ToolExecutionLimits {
            max_total_bytes: 2300,
            max_result_bytes: 1800,
            ..ToolExecutionLimits::default()
        },
    );
    input.options.context_budget = Some(ContextBudget {
        window_tokens: 20_000,
        reserve_tokens: 1024,
    });
    let (_, cancellation) = ToolCancellation::new();
    let result = ToolExecutor::new(client)
        .collect_evidence(
            input,
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await
        .unwrap();
    assert_eq!(result.tool_calls, 2);
    let ids: Vec<_> = result
        .history
        .iter()
        .filter_map(|message| message.tool_call_id.as_deref())
        .collect();
    assert_eq!(ids, vec!["old", "recent"]);
    let _first = requests.recv().unwrap();
    let _second = requests.recv().unwrap();
    let third = requests.recv().unwrap();
    let messages = third["messages"].as_array().unwrap();
    assert!(
        !messages
            .iter()
            .any(|message| message["tool_call_id"] == "old")
    );
    assert!(
        messages
            .iter()
            .any(|message| message["tool_call_id"] == "recent")
    );
    worker.join().unwrap();
}

#[tokio::test]
async fn optional_research_accepts_initial_clean_empty_stop_without_retry() {
    for streaming in [true, false] {
        let (client, requests, worker) = server(vec![reasoning_only_stop(streaming)]);
        let counter = Rc::new(Cell::new(0));
        let registry = registry(counter.clone());
        let (_, cancellation) = ToolCancellation::new();
        let mut input = request(&registry, ToolExecutionLimits::default());
        input.options.streaming = streaming;
        input.options.retry_empty_turn = true;
        input.options.require_initial_tool = true;
        let result = ToolExecutor::new(client)
            .collect_supplementary_evidence(
                input,
                cancellation,
                tokio::time::sleep(Duration::from_secs(5)),
            )
            .await
            .unwrap();
        assert_eq!(
            result.termination,
            ToolSessionTermination::NoSupplementaryEvidence
        );
        assert_eq!(result.tool_calls, 0);
        assert_eq!(result.rejected_calls, 0);
        assert_eq!(counter.get(), 0);
        assert_eq!(result.history.len(), 1);
        assert_eq!(requests.recv().unwrap()["tool_choice"], "required");
        worker.join().unwrap();
        assert!(requests.try_recv().is_err());
    }
}

#[tokio::test]
async fn mandatory_evidence_still_rejects_initial_clean_empty_stop() {
    let (client, _requests, worker) = server(vec![reasoning_only_stop(true)]);
    let counter = Rc::new(Cell::new(0));
    let registry = registry(counter.clone());
    let (_, cancellation) = ToolCancellation::new();
    let mut input = request(&registry, ToolExecutionLimits::default());
    input.options.retry_empty_turn = false;
    let result = ToolExecutor::new(client)
        .collect_evidence(
            input,
            cancellation,
            tokio::time::sleep(Duration::from_secs(5)),
        )
        .await;
    assert!(result.is_err());
    assert_eq!(counter.get(), 0);
    worker.join().unwrap();
}
