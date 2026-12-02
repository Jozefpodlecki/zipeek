use zipeek_ai_protocol::sentence_analysis::messages as sentence_analysis_messages;

use std::path::Path;
use std::process::id;
use std::str::from_utf8;
use zipeek_ai_protocol::evaluation_json_schema;
use zipeek_ai_protocol::sentence_analysis::json_schema as sentence_analysis_schema;
use zipeek_ai_protocol::sentence_pair_json_schema;

use zipeek_ai_protocol::structured_schema::story_sentences;
use zipeek_ai_protocol::structured_schema::reading_draft;
use zipeek_ai_protocol::structured_schema::conversation_draft;
use zipeek_ai_protocol::structured_schema::matching as matching_schema;

use std::env;
use std::{
    collections::BTreeSet,
    fs::{self, File},
    net::{SocketAddr, TcpListener},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::Arc,
    time::{Duration, Instant},
};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zipeek_ai_core::{
    GenerationBackend, GenerationCancellation, GenerationError, GenerationEvent, GenerationFuture,
    GenerationRequest,
};
use zipeek_ai_protocol::image_scene::{image_prompt, json_schema, messages};
use zipeek_ai_protocol::matching::parse_generated_matching;
use zipeek_ai_protocol::prompts::conversation_practice::{ConversationDraft, ConversationPlan};
use zipeek_ai_protocol::prompts::reading_comprehension::{ReadingDraft, ReadingPlan};
use zipeek_ai_protocol::prompts::story_builder::{StoryPlan, StorySentences};
use zipeek_ai_protocol::{
    evaluation_messages_for_direction, generation_messages_for_direction, parse_evaluation,
    parse_sentence_for_direction, starter_set,
};
use zipeek_ai_server::AiServer;
use zipeek_exercises::ai_narrative::{ConversationPractice, ReadingComprehension, StoryBuilder};
use zipeek_exercises::image_questions::{ImageQuestion, ImageQuestionMode, VisualWord};
use zipeek_exercises::translation::TranslationDirection;

struct ScriptedBackend {
    chunks: Vec<String>,
}

impl GenerationBackend for ScriptedBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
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

fn question() -> ImageQuestion {
    ImageQuestion {
        mode: ImageQuestionMode::SelectAll,
        options: vec![
            VisualWord {
                id: 1,
                hanzi: "猫".into(),
                english: "cat".into(),
            },
            VisualWord {
                id: 2,
                hanzi: "狗".into(),
                english: "dog".into(),
            },
            VisualWord {
                id: 3,
                hanzi: "车".into(),
                english: "car".into(),
            },
        ],
        correct_ids: BTreeSet::from([1, 2]),
        prompt: String::new(),
    }
}

fn request_body(question: &ImageQuestion, streaming: bool) -> String {
    serde_json::json!({
        "model": "local-gguf",
        "messages": messages(question),
        "temperature": 0.2,
        "max_tokens": 1024,
        "response_format": {
            "type": "json_schema",
            "json_schema": {"name": "image_scene", "strict": true, "schema": json_schema()}
        },
        "stream": streaming
    })
    .to_string()
}

fn decode_chunked(mut bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    loop {
        let end = bytes
            .windows(2)
            .position(|window| window == b"\r\n")
            .ok_or("incomplete chunk size")?;
        let size = from_utf8(&bytes[..end])
            .map_err(|error| error.to_string())?
            .split(';')
            .next()
            .ok_or("missing chunk size")?;
        let size = usize::from_str_radix(size, 16).map_err(|error| error.to_string())?;
        bytes = &bytes[end + 2..];
        if size == 0 {
            return Ok(output);
        }
        if bytes.len() < size + 2 || &bytes[size..size + 2] != b"\r\n" {
            return Err("incomplete chunk data".into());
        }
        output.extend_from_slice(&bytes[..size]);
        bytes = &bytes[size + 2..];
    }
}

async fn completion(address: SocketAddr, body: &str, streaming: bool) -> Result<String, String> {
    let mut stream = tokio::time::timeout(
        Duration::from_secs(10),
        tokio::net::TcpStream::connect(address),
    )
    .await
    .map_err(|_| "connect timed out".to_owned())?
    .map_err(|error| format!("connect failed: {error}"))?;
    let request = format!(
        "POST /v1/chat/completions HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|error| error.to_string())?;
    let mut data = Vec::new();
    tokio::time::timeout(Duration::from_secs(300), stream.read_to_end(&mut data))
        .await
        .map_err(|_| "generation timed out after 300 seconds".to_owned())?
        .map_err(|error| error.to_string())?;
    let split = data
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or("HTTP response missing header separator")?;
    let headers = from_utf8(&data[..split]).map_err(|error| error.to_string())?;
    let body_bytes = &data[split + 4..];
    let body_bytes = if headers
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        decode_chunked(body_bytes)?
    } else {
        body_bytes.to_vec()
    };
    let body = String::from_utf8(body_bytes).map_err(|error| error.to_string())?;
    if !headers.starts_with("HTTP/1.1 200") {
        return Err(format!(
            "HTTP response {}: {}",
            headers.lines().next().unwrap_or("unknown"),
            body.chars().take(800).collect::<String>()
        ));
    }
    if !streaming {
        let envelope: serde_json::Value = serde_json::from_str(&body)
            .map_err(|error| format!("invalid response envelope: {error}"))?;
        if envelope["object"] != "chat.completion" {
            return Err("unexpected completion envelope object".into());
        }
        return envelope["choices"][0]["message"]["content"]
            .as_str()
            .map(str::to_owned)
            .ok_or("completion has no assistant content".into());
    }
    let mut content = String::new();
    let mut done = false;
    let mut finished = false;
    for line in body.lines() {
        let Some(event) = line.strip_prefix("data: ") else {
            continue;
        };
        if event == "[DONE]" {
            done = true;
            continue;
        }
        let event: serde_json::Value =
            serde_json::from_str(event).map_err(|error| format!("invalid SSE event: {error}"))?;
        if let Some(error) = event.get("error") {
            return Err(format!("server error event: {error}"));
        }
        if let Some(delta) = event["choices"][0]["delta"]["content"].as_str() {
            content.push_str(delta);
        }
        if event["choices"][0]["finish_reason"] == "stop" {
            finished = true;
        }
    }
    if !(done && finished) {
        return Err("stream has no finish_reason=stop and [DONE] terminator".into());
    }
    Ok(content)
}

fn assert_web_contract(question: &ImageQuestion, raw: &str) {
    let (sentence, prompt) = image_prompt(question, raw).unwrap_or_else(|error| {
        panic!(
            "zipeek-web image scene contract failed: {error}; raw model content: {:?}",
            raw.chars().take(800).collect::<String>()
        )
    });
    assert!(sentence.to_ascii_lowercase().contains("cat"));
    assert!(sentence.to_ascii_lowercase().contains("dog"));
    assert!(!sentence.to_ascii_lowercase().contains("car"));
    assert!(prompt.chars().count() <= 500);
}

async fn scripted_completion(chunks: &[&str], streaming: bool) -> String {
    let backend = Arc::new(ScriptedBackend {
        chunks: chunks.iter().map(|chunk| (*chunk).to_owned()).collect(),
    });
    let server = AiServer::new(backend, "local-gguf", 1).unwrap();
    let running = server.run("127.0.0.1:0".parse().unwrap()).await.unwrap();
    let body = request_body(&question(), streaming);
    let raw = completion(running.address(), &body, streaming)
        .await
        .unwrap();
    running.stop().await.unwrap();
    raw
}

async fn scripted_text_completion(chunks: &[&str], streaming: bool) -> String {
    let backend = Arc::new(ScriptedBackend {
        chunks: chunks.iter().map(|chunk| (*chunk).to_owned()).collect(),
    });
    let server = AiServer::new(backend, "local-gguf", 1).unwrap();
    let running = server.run("127.0.0.1:0".parse().unwrap()).await.unwrap();
    let body = serde_json::json!({
        "model": "local-gguf",
        "messages": [{"role": "user", "content": "Generate exercise output"}],
        "stream": streaming,
    })
    .to_string();
    let raw = completion(running.address(), &body, streaming)
        .await
        .unwrap();
    running.stop().await.unwrap();
    raw
}

#[tokio::test]
async fn spawned_server_returns_scene_accepted_by_web_contract() {
    let raw = scripted_completion(
        &[r#"{"scene_lines":["A cat rests on a red rug.","A dog stands beside a blue bench."]}"#],
        false,
    )
    .await;
    assert_web_contract(&question(), &raw);
}

#[tokio::test]
async fn spawned_server_streams_fragmented_scene_accepted_by_web_contract() {
    let raw = scripted_completion(
        &[
            r#"{"scene_"#,
            r#"lines":["A cat rests on a rug.","#,
            r#""A dog stands by a bench."]}"#,
        ],
        true,
    )
    .await;
    assert_web_contract(&question(), &raw);
}

#[tokio::test]
async fn spawned_server_rejects_empty_model_output_with_http_error() {
    let server = AiServer::new(
        Arc::new(ScriptedBackend { chunks: vec![] }),
        "local-gguf",
        1,
    )
    .unwrap();
    let running = server.run("127.0.0.1:0".parse().unwrap()).await.unwrap();
    let result = completion(running.address(), &request_body(&question(), false), false)
        .await
        .unwrap_err();
    assert!(result.contains("502"), "{result}");
    assert!(
        result.contains("model returned an empty response"),
        "{result}"
    );
    running.stop().await.unwrap();
}

#[tokio::test]
async fn spawned_server_preserves_invalid_model_output_for_contract_rejection() {
    for invalid in [
        "This is not JSON",
        "```json\n{\"sentence\":\"A cat watches a dog.\"}\n```",
        r#"{"sentence":"A cat sits under a tree."}"#,
        r#"{"sentence":"A cat and dog stand together.","extra":true}"#,
    ] {
        let raw = scripted_text_completion(&[invalid], false).await;
        assert_eq!(raw, invalid);
        assert!(image_prompt(&question(), &raw).is_err(), "{raw:?}");
    }
}

#[tokio::test]
async fn spawned_server_transports_valid_translation_and_feedback_contracts() {
    let set = starter_set("travel").unwrap();
    let raw = scripted_text_completion(
        &[r#"{"chinese":"我坐地铁。","english":"I take the subway.","pinyin":"Wǒ zuò dì tiě."}"#],
        false,
    )
    .await;
    for direction in [
        TranslationDirection::ChineseToEnglish,
        TranslationDirection::EnglishToChinese,
    ] {
        let sentence = parse_sentence_for_direction(&raw, set, direction).unwrap();
        assert_eq!(sentence.target_words, vec!["地铁".to_owned()]);
    }
    let feedback = scripted_text_completion(
        &[r#"{"accurate":true,"feedback":"Correct.","suggested_translation":"I take the subway."}"#],
        true,
    )
    .await;
    assert!(parse_evaluation(&feedback).unwrap().accurate);
    assert!(parse_evaluation("<think>Not JSON</think>").is_err());
}

#[tokio::test]
async fn spawned_server_transports_narrative_contracts_without_rewriting_them() {
    let story = serde_json::json!({
        "sentences": ["他每天____。", "天气很好。", "她喜欢____。", "大家都很高兴。", "明天是星期日。"],
        "sentence_pinyin": ["tā měi tiān gōng zuò", "tiān qì hěn hǎo", "tā xǐ huān xué xí", "dà jiā dōu hěn gāo xìng", "míng tiān shì xīng qī rì"],
        "gaps": [{"id":0,"sentence_index":0,"answer":"工作"},{"id":1,"sentence_index":2,"answer":"学习"}],
        "word_bank": ["工作", "学习", "天气"]
    }).to_string();
    let raw = scripted_text_completion(&[&story], false).await;
    let parsed: StoryBuilder = serde_json::from_str(&raw).unwrap();
    parsed.validate(5).unwrap();
    let invalid = scripted_text_completion(&["<think>not valid JSON</think>"], false).await;
    assert!(serde_json::from_str::<StoryBuilder>(&invalid).is_err());
}

struct ServerProcess {
    child: Child,
    diagnostics_path: PathBuf,
    preserve_diagnostics: bool,
}

impl ServerProcess {
    fn diagnostics(&self) -> String {
        match fs::read_to_string(&self.diagnostics_path) {
            Ok(log) => {
                let lines = log.lines().collect::<Vec<_>>();
                let tail = lines
                    .iter()
                    .rev()
                    .take(60)
                    .rev()
                    .copied()
                    .collect::<Vec<_>>()
                    .join("\n");
                format!("server stderr (last 60 lines):\n{tail}")
            }
            Err(error) => format!("could not read server stderr: {error}"),
        }
    }

    fn failure_details(&mut self, error: &str) -> String {
        self.preserve_diagnostics = true;
        let exit = match self.child.try_wait() {
            Ok(Some(status)) => format!("server exited with {status}"),
            Ok(None) => "server still running".to_owned(),
            Err(check_error) => format!("could not check server exit: {check_error}"),
        };
        format!(
            "{error}; {exit}; diagnostic log: {}; {}",
            self.diagnostics_path.display(),
            self.diagnostics()
        )
    }
}

impl Drop for ServerProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if !self.preserve_diagnostics {
            let _ = fs::remove_file(&self.diagnostics_path);
        }
    }
}

fn available_loopback_address() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap()
}

async fn spawn_real_server_with_context(context: u32) -> (ServerProcess, SocketAddr) {
    let model = env::var_os("ZIPEEK_AI_MODEL_PATH")
        .expect("set ZIPEEK_AI_MODEL_PATH to a real GGUF file; test launches its own AI server");
    assert!(
        Path::new(&model).is_file(),
        "ZIPEEK_AI_MODEL_PATH is not an existing model file"
    );
    let address = available_loopback_address();
    let diagnostics_path = env::temp_dir().join(format!(
        "zipeek-ai-server-contract-{}-{}.stderr.log",
        id(),
        address.port()
    ));
    let diagnostics = File::create(&diagnostics_path).expect("create AI server diagnostic log");
    let child = Command::new(env!("CARGO_BIN_EXE_zipeek-ai-server"))
        .args(["--bind", &address.to_string()])
        .env("ZIPEEK_AI_MODEL_PATH", model)
        .env("ZIPEEK_AI_CONTEXT", context.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(diagnostics))
        .spawn()
        .expect("spawn zipeek-ai-server executable");
    let mut child = ServerProcess {
        child,
        diagnostics_path,
        preserve_diagnostics: false,
    };
    let deadline = Instant::now() + Duration::from_secs(180);
    loop {
        if let Some(status) = child.child.try_wait().expect("check AI server process") {
            panic!(
                "zipeek-ai-server exited before listening: {status}; {}",
                child.diagnostics()
            );
        }
        if tokio::net::TcpStream::connect(address).await.is_ok() {
            return (child, address);
        }
        assert!(
            Instant::now() < deadline,
            "AI server did not start within 180 seconds; {}",
            child.diagnostics()
        );
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
}

#[tokio::test]
#[ignore = "requires GGUF; starts one AI server, validates web exercise contracts, then stops it"]
async fn real_gguf_server_matches_web_exercise_contracts() {
    let selected = env::var("ZIPEEK_AI_TEST_CASE").unwrap_or_else(|_| "all".to_owned());
    assert!(
        matches!(
            selected.as_str(),
            "all" | "scene" | "translation" | "analysis" | "narrative" | "matching"
        ),
        "ZIPEEK_AI_TEST_CASE must be all, scene, translation, analysis, narrative, or matching"
    );
    let context = match selected.as_str() {
        "scene" | "matching" | "analysis" => 1024,
        "translation" => 2048,
        _ => 4096,
    };
    let (mut server, address) = spawn_real_server_with_context(context).await;
    if selected == "all" || selected == "scene" {
        let question = question();
        for streaming in [false, true] {
            let body = request_body(&question, streaming);
            let raw = completion(address, &body, streaming)
                .await
                .unwrap_or_else(|error| {
                    panic!(
                        "image-scene inference failure (streaming={streaming}): {}",
                        server.failure_details(&error)
                    )
                });
            assert_web_contract(&question, &raw);
        }
    }
    if selected == "all" || selected == "translation" {
        check_translation_and_evaluation(&mut server, address).await;
    }
    if selected == "all" || selected == "analysis" {
        check_sentence_analysis_schema_support(&mut server, address).await;
    }
    if selected == "all" || selected == "narrative" {
        check_narrative_contracts(&mut server, address).await;
    }
    if selected == "all" || selected == "matching" {
        check_matching_contract(&mut server, address).await;
    }
}

fn require_contract<T>(label: &str, raw: &str, result: Result<T, String>) -> T {
    result.unwrap_or_else(|error| {
        panic!(
            "{label} contract failed: {error}; model output prefix: {:?}",
            raw.chars().take(1000).collect::<String>()
        )
    })
}

async fn generated_translation_json(
    server: &mut ServerProcess,
    address: SocketAddr,
    label: &str,
    messages: Vec<serde_json::Value>,
    evaluation: bool,
    streaming: bool,
) -> String {
    let (name, schema) = if evaluation {
        (
            "translation_evaluation",
            evaluation_json_schema(),
        )
    } else {
        (
            "sentence_pair",
            sentence_pair_json_schema(),
        )
    };
    let body = serde_json::json!({
        "model": "local-gguf", "messages": messages, "temperature": 0.2,
        "max_tokens": 1024, "stream": streaming,
        "response_format": {
            "type":"json_schema",
            "json_schema":{"name":name,"strict":true,"schema":schema}
        }
    })
    .to_string();
    completion(address, &body, streaming)
        .await
        .unwrap_or_else(|error| panic!("{label}: {}", server.failure_details(&error)))
}

async fn check_translation_and_evaluation(server: &mut ServerProcess, address: SocketAddr) {
    let set = starter_set("travel").unwrap();
    for direction in [
        TranslationDirection::ChineseToEnglish,
        TranslationDirection::EnglishToChinese,
    ] {
        let raw = generated_translation_json(
            server,
            address,
            "sentence-translation",
            generation_messages_for_direction(set, direction),
            false,
            direction == TranslationDirection::ChineseToEnglish,
        )
        .await;
        let sentence = require_contract(
            "sentence-translation",
            &raw,
            parse_sentence_for_direction(&raw, set, direction),
        );
        assert!(!sentence.solution.is_empty());
        let (source, reference, answer) = match direction {
            TranslationDirection::ChineseToEnglish => (
                sentence.chinese.as_str(),
                sentence.english.as_str(),
                sentence.english.as_str(),
            ),
            TranslationDirection::EnglishToChinese => (
                sentence.english.as_str(),
                sentence.chinese.as_str(),
                sentence.chinese.as_str(),
            ),
        };
        let feedback = generated_translation_json(
            server,
            address,
            "translation-evaluation",
            evaluation_messages_for_direction(direction, source, reference, answer),
            true,
            direction == TranslationDirection::EnglishToChinese,
        )
        .await;
        let evaluation = require_contract(
            "translation-evaluation",
            &feedback,
            parse_evaluation(&feedback),
        );
        assert!(!evaluation.feedback.trim().is_empty());
    }
}

async fn check_sentence_analysis_schema_support(server: &mut ServerProcess, address: SocketAddr) {
    let body = serde_json::json!({
        "model": "local-gguf",
        "messages": sentence_analysis_messages("我明天去图书馆。", "zh-en"),
        "stream": false,
        "temperature": 0.2,
        "max_tokens": 512,
        "response_format": {
            "type": "json_schema",
            "json_schema": {
                "name": "sentence_analysis",
                "strict": true,
                "schema": sentence_analysis_schema()
            }
        }
    })
    .to_string();
    let result = completion(address, &body, false)
        .await
        .expect_err("sentence-analysis schema should be rejected until supported");
    assert!(
        result.contains("400"),
        "{}",
        server.failure_details(&result)
    );
    assert!(result.contains("unsupported response_format"), "{result}");
}

async fn generated_exercise_json(
    server: &mut ServerProcess,
    address: SocketAddr,
    label: &str,
    messages: Vec<serde_json::Value>,
    name: &str,
    schema: serde_json::Value,
    max_tokens: u32,
) -> String {
    let body = serde_json::json!({
        "model":"local-gguf", "messages":messages, "temperature":0.2,
        "max_tokens":max_tokens, "stream":false,
        "response_format": {
            "type":"json_schema", "json_schema": {
                "name":name, "strict":true, "schema":schema
            }
        }
    })
    .to_string();
    completion(address, &body, false)
        .await
        .unwrap_or_else(|error| panic!("{label}: {}", server.failure_details(&error)))
}

async fn check_narrative_contracts(server: &mut ServerProcess, address: SocketAddr) {
    for exercise in [
        "story-builder",
        "reading-comprehension",
        "conversation-practice",
    ] {
        let messages = if exercise == "reading-comprehension" {
            ReadingPlan::new(5, &["朋友", "今天", "学习"].map(str::to_owned), 1)
                .expect("test reading plan")
                .messages("natural HSK-level grammar")
        } else if exercise == "story-builder" {
            StoryPlan::new(
                5, 3,
                &["朋友", "今天", "学习", "昨天", "明天"].map(str::to_owned),
            )
            .expect("test vocabulary")
            .messages("natural HSK-level grammar")
        } else {
            ConversationPlan::new(5, &["朋友".into(), "今天".into(), "学习".into()], 1)
                .expect("test conversation plan")
                .messages("natural HSK-level grammar")
        };
        let (name, schema) = match exercise {
            "story-builder" => (
                "story_sentences",
                story_sentences(),
            ),
            "reading-comprehension" => (
                "reading_comprehension",
                reading_draft(),
            ),
            _ => (
                "conversation_practice",
                conversation_draft(),
            ),
        };
        let raw =
            generated_exercise_json(server, address, exercise, messages, name, schema, 2048).await;
        assert!(
            raw.len() <= 262_144,
            "{exercise} response exceeds web size limit"
        );
        match exercise {
            "story-builder" => {
                let generated: StorySentences = require_contract(
                    exercise,
                    &raw,
                    serde_json::from_str(&raw).map_err(|error| error.to_string()),
                );
                let plan = StoryPlan::new(
                    5, 3,
                    &["朋友", "今天", "学习", "昨天", "明天"].map(str::to_owned),
                )
                .expect("test vocabulary");
                let story: StoryBuilder = require_contract(exercise, &raw, plan.build(generated));
                require_contract(exercise, &raw, story.validate(5).map_err(str::to_owned));
            }
            "reading-comprehension" => {
                let draft: ReadingDraft = require_contract(
                    exercise,
                    &raw,
                    serde_json::from_str(&raw).map_err(|error| error.to_string()),
                );
                let plan = ReadingPlan::new(5, &["朋友", "今天", "学习"].map(str::to_owned), 1)
                    .expect("test reading plan");
                let reading: ReadingComprehension =
                    require_contract(exercise, &raw, plan.build(draft));
                require_contract(exercise, &raw, reading.validate(5).map_err(str::to_owned));
            }
            "conversation-practice" => {
                let draft: ConversationDraft = require_contract(
                    exercise,
                    &raw,
                    serde_json::from_str(&raw).map_err(|error| error.to_string()),
                );
                let plan =
                    ConversationPlan::new(5, &["朋友".into(), "今天".into(), "学习".into()], 1)
                        .expect("test conversation plan");
                let dialogue: ConversationPractice =
                    require_contract(exercise, &raw, plan.build(draft));
                require_contract(exercise, &raw, dialogue.validate(5).map_err(str::to_owned));
            }
            _ => unreachable!(),
        }
    }
}

async fn check_matching_contract(server: &mut ServerProcess, address: SocketAddr) {
    let messages = vec![
        serde_json::json!({"role":"system","content":"Generate accurate educational Mandarin vocabulary. Return only a JSON object with a words array, no Markdown. Each item must have exactly hanzi, pinyin with tone marks, and a concise English meaning. All meanings and words must be unique. Never include IDs or additional fields."}),
        serde_json::json!({"role":"user","content":"Create exactly 2 distinct beginner Mandarin vocabulary pairs, each 1 to 6 Chinese characters. The JSON format is an object with one words array and each word contains exactly hanzi, pinyin and meaning fields. No extra text."}),
    ];
    let raw = generated_exercise_json(
        server,
        address,
        "matching",
        messages,
        "matching",
        matching_schema(),
        768,
    )
    .await;
    let words = require_contract("matching", &raw, parse_generated_matching(&raw, 2));
    assert_eq!(words.len(), 2);
}

#[tokio::test]
async fn spawned_server_matching_uses_the_exact_web_validator() {
    let valid = r#"{"words":[{"hanzi":"猫","pinyin":"māo","meaning":"cat"},{"hanzi":"狗","pinyin":"gǒu","meaning":"dog"}]}"#;
    let raw = scripted_text_completion(&[valid], false).await;
    assert_eq!(parse_generated_matching(&raw, 2).unwrap().len(), 2);
    let invalid = r#"{"words":[{"hanzi":"猫","pinyin":"māo","meaning":"cat"},{"hanzi":"猫","pinyin":"māo","meaning":"cat"}]}"#;
    let raw = scripted_text_completion(&[invalid], false).await;
    assert!(parse_generated_matching(&raw, 2).is_err());
}
