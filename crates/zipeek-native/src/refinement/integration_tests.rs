use super::*;
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zipeek_db::native::Parameters;
use zipeek_lexical_sources::*;

fn inference(
    replies: Vec<(u16, Value)>,
) -> (String, mpsc::Receiver<Value>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}/v1", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::channel();
    let server = thread::spawn(move || {
        for (status, body) in replies {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut bytes = Vec::new();
            let mut chunk = [0; 4096];
            let (header, length) = loop {
                let size = stream.read(&mut chunk).unwrap();
                assert!(size > 0);
                bytes.extend_from_slice(&chunk[..size]);
                if let Some(index) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
                    let header = String::from_utf8_lossy(&bytes[..index]);
                    let length = header
                        .lines()
                        .find_map(|line| {
                            line.split_once(':')
                                .filter(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                                .map(|(_, value)| value.trim().parse::<usize>().unwrap())
                        })
                        .unwrap();
                    break (index + 4, length);
                }
            };
            while bytes.len() < header + length {
                let size = stream.read(&mut chunk).unwrap();
                assert!(size > 0);
                bytes.extend_from_slice(&chunk[..size]);
            }
            tx.send(serde_json::from_slice(&bytes[header..header + length]).unwrap())
                .unwrap();
            let body = body.to_string();
            write!(stream,"HTTP/1.1 {status} Fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
    });
    (endpoint, rx, server)
}

fn final_reply(decision: &str) -> (u16, Value) {
    (
        200,
        json!({"choices":[{"message":{"role":"assistant","content":decision},"finish_reason":"stop"}]}),
    )
}

fn lookup_reply(id: &str, query: &str) -> (u16, Value) {
    (
        200,
        json!({"choices":[{"message":{"role":"assistant","content":null,"tool_calls":[{
        "id":id,"type":"function","function":{"name":"lookup_lexical_source","arguments":json!({
            "provider":"kaikki","query":query,"evidence_gap":"Resolve a controlled fixture sense ambiguity"}).to_string()}}]},"finish_reason":"tool_calls"}]}),
    )
}

fn fixture() -> (NativeRefinement, PathBuf) {
    let root = std::env::temp_dir().join(format!(
        "zipeek-native-refinement-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("kaikki.jsonl");
    fs::write(&source,json!({"word":"责备","lang_code":"cmn","pos":"verb","senses":[{"glosses":["controlled corroborating evidence"]}]}).to_string()).unwrap();
    let sources = LexicalSources::new(SourceConfig {
        cache_dir: root.join("cache"),
        kaikki_path: Some(source),
        taiwan_mandarin_enabled: false,
        shufa_enabled: false,
    });
    let database = NativeDatabase::refinement_fixture(|connection| {
        for sql in zipeek_db::dictionary::SCHEMA_SQL
            .split(';')
            .map(str::trim)
            .filter(|sql| !sql.is_empty())
        {
            connection.execute(sql, Parameters::None).unwrap();
        }
        for sql in [
            "INSERT INTO lexical_entries (id,simplified,traditional,pinyin,pinyin_numeric,kind,review_status,hanzi_count,character_count) VALUES (1,'责备','責備','zé bèi','ze2 bei4','word','pending',2,2),(2,'负有','負有','fù yǒu','fu4 you3','word','pending',2,2)",
            "INSERT INTO lexical_metadata VALUES (3,6,repeat('a',64),repeat('b',64),2,5,0,repeat('c',64))",
            "INSERT INTO lexical_senses (id,entry_id,sense_order) VALUES (1,1,1),(2,1,2),(3,1,3),(4,1,4),(5,2,1)",
            "INSERT INTO lexical_glosses VALUES (1,1,'to blame'),(2,1,'to criticize'),(3,1,'condemnation'),(4,1,'reproach'),(5,1,'to be responsible for')",
            "INSERT INTO lexical_source_snapshots VALUES (1,'cc_cedict','cedict_ts.u8',repeat('d',64),'CC-CEDICT','CC-BY-SA-4.0',NULL,2,'approved')",
            "INSERT INTO lexical_raw_records VALUES (1,103638,0,'責備 责备 [[ze2bei4]] /to blame/to criticize/condemnation/reproach/',repeat('e',64)),(1,103377,100,'負有 负有 [[fu4you3]] /to be responsible for/',repeat('e',64))",
            "INSERT INTO lexical_source_references VALUES (1,NULL,NULL,1,1,103638,NULL),(2,NULL,NULL,1,1,103377,NULL)",
        ] {
            connection.execute(sql, Parameters::None).unwrap();
        }
        let method: Value = serde_json::from_str(include_str!(
            "../../../zipeek-data-compiler/data/visual/methodology.json"
        ))
        .unwrap();
        let quoted = |value: &Value| format!("'{}'", value.as_str().unwrap().replace('\'', "''"));
        for sql in [
            "INSERT INTO visual_representation_kinds VALUES(1,'object'),(2,'action'),(3,'attribute'),(4,'scene'),(5,'metaphor')".to_owned(),
            "INSERT INTO visual_interpretation_types VALUES(1,'standalone'),(2,'contextual')".to_owned(),
            "INSERT INTO visual_assessment_outcomes VALUES(1,'representable'),(2,'not_representable')".to_owned(),
            format!("INSERT INTO visual_methodologies VALUES({},{},{},{},{},{},{},{},{})",quoted(&method["methodology_id"]),method["version"],quoted(&method["description"]),method["max_subject_chars"],method["max_rationale_chars"],method["max_family_memberships"],method["max_representations"],quoted(&method["fingerprint_contract"]),quoted(&method["definition_sha256"])),
        ] { connection.execute(&sql,Parameters::None).unwrap(); }
        for kind in method["classifications"].as_array().unwrap() {
            connection.execute(&format!("INSERT INTO visual_methodology_kinds SELECT {},{},id,{} FROM visual_representation_kinds WHERE code={}",quoted(&method["methodology_id"]),method["version"],quoted(&kind["description"]),quoted(&kind["kind"])),Parameters::None).unwrap();
        }
    });
    let worker = NativeRefinement::new(
        database,
        NativeLexicalSources::refinement_fixture(sources, root.clone()),
        Arc::new(InferenceGate::new()),
        Handle::current(),
    );
    (worker, root)
}

async fn run(worker: &NativeRefinement, endpoint: String, entry: u32) {
    run_capability(worker, endpoint, entry, RefinementCapability::Lexical).await;
}

async fn run_capability(
    worker: &NativeRefinement,
    endpoint: String,
    entry: u32,
    capability: RefinementCapability,
) {
    let config = WorkerConfig {
        endpoint,
        key: String::new(),
        model: "fixture".into(),
        context_tokens: 20000,
        deadline_seconds: 60,
        enabled_capabilities: vec![capability],
    };
    let (_cancel_tx, cancel) = watch::channel(false);
    scheduler::run(
        worker,
        config,
        RunOptions {
            limit: Some(1),
            entry_id: Some(entry),
            ..Default::default()
        },
        cancel,
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn native_visual_capability_runs_structured_inference_and_persists_without_image_service() {
    let (worker, _root) = fixture();
    let (endpoint, requests, server) = inference(vec![final_reply(
        r#"{"assessment":{"outcome":"not_representable","rationale":"Controlled fixture has no unambiguous depiction","representations":[]}}"#,
    )]);
    run_capability(
        &worker,
        endpoint,
        1,
        RefinementCapability::VisualRepresentation,
    )
    .await;
    let request = requests.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(request["response_format"]["type"], "json_schema");
    assert!(request["messages"].to_string().contains("methodology"));
    assert_eq!(worker.worker_status().completed, 1);
    let coverage = worker
        .0
        .database
        .refinement_queue()
        .await
        .unwrap()
        .visual_coverage
        .unwrap();
    assert_eq!(coverage.current_pending, 1);
    assert_eq!(coverage.missing, 4);
    server.join().unwrap();
}

#[tokio::test]
async fn native_unavailable_provider_results_return_to_inference_without_success_cache() {
    let (worker, _root) = fixture();
    let disabled = |id: &str| {
        let mut response = lookup_reply(id, "责备");
        let arguments =
            &mut response.1["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"];
        let mut value: Value = serde_json::from_str(arguments.as_str().unwrap()).unwrap();
        value["provider"] = json!("shufa");
        *arguments = json!(value.to_string());
        response
    };
    let (endpoint, requests, server) = inference(vec![
        disabled("first"),
        disabled("retry"),
        final_reply(r#"{"decision":"defer","reason":"Required provider is unavailable"}"#),
    ]);
    run(&worker, endpoint, 1).await;
    requests.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(
        requests.recv_timeout(Duration::from_secs(5)).unwrap()["messages"]
            .to_string()
            .contains("unavailable")
    );
    requests.recv_timeout(Duration::from_secs(5)).unwrap();
    let status = worker.worker_status();
    assert_eq!(status.tool_calls, 2);
    assert_eq!(status.deferred, 1);
    assert_eq!(
        worker
            .0
            .sources
            .sources()
            .unwrap()
            .status()
            .await
            .unwrap()
            .shufa_request_count,
        0
    );
    assert_eq!(
        status
            .events
            .iter()
            .filter(|event| event.stage == "source_unavailable")
            .count(),
        2
    );
    server.join().unwrap();
}

#[tokio::test]
async fn native_primary_evidence_fixtures_complete_without_supplementary_dispatch() {
    for (entry, primary) in [
        (1, "/to blame/to criticize/condemnation/reproach/"),
        (2, "/to be responsible for/"),
    ] {
        let (worker, _root) = fixture();
        let (endpoint, requests, server) = inference(vec![final_reply(
            r#"{"decision":"unchanged","rationale":"Attached primary evidence is sufficient"}"#,
        )]);
        run(&worker, endpoint, entry).await;
        let request = requests.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(request["messages"].to_string().contains(primary));
        assert_eq!(worker.worker_status().tool_calls, 0);
        let sources = worker.0.sources.sources().unwrap().status().await.unwrap();
        assert_eq!(
            (
                sources.local_lookup_count,
                sources.taiwan_request_count,
                sources.shufa_request_count
            ),
            (0, 0, 0)
        );
        assert_eq!(worker.worker_status().completed, 1);
        server.join().unwrap();
    }
}

#[tokio::test]
async fn native_gap_dispatches_provider_reuses_cache_and_incorporates_evidence() {
    let (worker, _root) = fixture();
    let (endpoint, requests, server) = inference(vec![
        lookup_reply("first", "责备"),
        lookup_reply("equivalent", " 责备 "),
        final_reply(
            r#"{"decision":"unchanged","rationale":"Corroborating evidence resolves the fixture gap"}"#,
        ),
    ]);
    run(&worker, endpoint, 1).await;
    requests.recv_timeout(Duration::from_secs(5)).unwrap();
    let second = requests.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(
        second["messages"]
            .to_string()
            .contains("controlled corroborating evidence")
    );
    let third = requests.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(
        third["messages"]
            .to_string()
            .contains("controlled corroborating evidence")
    );
    let status = worker.worker_status();
    assert_eq!(status.tool_calls, 1);
    assert_eq!(
        worker
            .0
            .sources
            .sources()
            .unwrap()
            .status()
            .await
            .unwrap()
            .local_lookup_count,
        1
    );
    assert_eq!(status.completed, 1);
    assert!(
        status
            .events
            .iter()
            .any(|event| event.stage == "source_cache_hit")
    );
    server.join().unwrap();
}

#[tokio::test]
async fn native_http_timeout_is_retryable_transport_failure_before_session_deadline() {
    let (worker, _root) = fixture();
    let (endpoint, _requests, server) = inference(vec![(
        408,
        json!({"error":{"message":"controlled transport timeout"}}),
    )]);
    run(&worker, endpoint, 1).await;
    let status = worker.worker_status();
    assert_eq!(status.failed, 1);
    assert!(
        status
            .events
            .iter()
            .any(|event| event.detail.contains("transport timeout"))
    );
    server.join().unwrap();
}
