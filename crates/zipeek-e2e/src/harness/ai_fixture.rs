use super::fixture_client::FixtureScenario;
use super::image_fixture::ImageFixture;
use super::narrative_fixture::NarrativeKind;
use crate::fixture_backend;
use std::io::Result as IoResult;

use std::io::ErrorKind;
use std::str::from_utf8;

use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use super::HarnessResult;

const MAX_REQUEST_SIZE: usize = 65_536;

pub(super) struct AiFixtureServer {
    port: u16,
    running: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl AiFixtureServer {
    pub(super) fn start() -> HarnessResult<Self> {
        let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
        let port = listener.local_addr()?.port();
        listener.set_nonblocking(true)?;
        let running = Arc::new(AtomicBool::new(true));
        let signal = Arc::clone(&running);
        let worker = thread::Builder::new()
            .name("zipeek-ai-fixture".to_owned())
            .spawn(move || serve(listener, &signal))?;
        Ok(Self {
            port,
            running,
            worker: Some(worker),
        })
    }

    pub(super) fn url(&self) -> String {
        format!("http://127.0.0.1:{}/v1/", self.port)
    }

    pub(super) fn stop(&mut self) -> HarnessResult<()> {
        self.running.store(false, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker
                .join()
                .map_err(|_| "Rust AI fixture server thread panicked")?;
        }
        Ok(())
    }
}

impl Drop for AiFixtureServer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[derive(Default)]
struct FixtureState {
    scenario: String,
    records: Vec<Value>,
    images: ImageFixture,
}

fn serve(listener: TcpListener, running: &AtomicBool) {
    let state = Arc::new(Mutex::new(FixtureState {
        scenario: "success".to_owned(),
        records: Vec::new(),
        images: ImageFixture::default(),
    }));
    let mut workers: Vec<JoinHandle<()>> = Vec::new();
    while running.load(Ordering::Acquire) {
        let mut index = 0;
        while index < workers.len() {
            if workers[index].is_finished() {
                workers
                    .swap_remove(index)
                    .join()
                    .expect("AI fixture connection panicked");
            } else {
                index += 1;
            }
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                if workers.len() >= 16 {
                    let _ = respond(
                        &mut stream,
                        503,
                        json!({"error":"Fixture connection limit reached"}),
                    );
                    continue;
                }
                let state = Arc::clone(&state);
                match thread::Builder::new()
                    .name("zipeek-fixture-request".to_owned())
                    .spawn(move || {
                        let result = stream
                            .set_nonblocking(false)
                            .and_then(|()| stream.set_write_timeout(Some(Duration::from_secs(5))));
                        if let Err(error) = result {
                            eprintln!("Fixture socket setup failed: {error}");
                            return;
                        }
                        if let Err(error) = handle(&mut stream, &state) {
                            eprintln!("Rust AI fixture request failed: {error}");
                        }
                    }) {
                    Ok(worker) => workers.push(worker),
                    Err(error) => eprintln!("Fixture connection worker unavailable: {error}"),
                }
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(15))
            }
            Err(error) => {
                eprintln!("Rust AI fixture listener failed: {error}");
                break;
            }
        }
    }
    for worker in workers {
        worker
            .join()
            .expect("AI fixture connection panicked during shutdown");
    }
}

fn request(stream: &mut TcpStream) -> Result<(String, String, Value), String> {
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut buffer = Vec::new();
    let mut bytes = [0u8; 4096];
    let header_end = loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("Fixture request timed out after 10 seconds".to_owned());
        }
        stream
            .set_read_timeout(Some(remaining))
            .map_err(|error| error.to_string())?;
        let count = stream.read(&mut bytes).map_err(|error| error.to_string())?;
        if count == 0 {
            return Err("Browser closed the fixture connection before sending headers".to_owned());
        }
        buffer.extend_from_slice(&bytes[..count]);
        if buffer.len() > MAX_REQUEST_SIZE {
            return Err("Fixture request exceeds 64 KiB".to_owned());
        }
        if let Some(index) = buffer.windows(4).position(|part| part == b"\r\n\r\n") {
            break index + 4;
        }
    };
    let headers = from_utf8(&buffer[..header_end]).map_err(|error| error.to_string())?;
    let mut lines = headers.lines();
    let first = lines.next().ok_or("Missing HTTP request line")?;
    let mut request_line = first.split_whitespace();
    let method = request_line.next().ok_or("Missing HTTP method")?.to_owned();
    let path = request_line
        .next()
        .ok_or("Missing HTTP path")?
        .split('?')
        .next()
        .unwrap_or("/")
        .to_owned();
    let length = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .map(|(_, value)| value.trim().parse::<usize>())
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or(0);
    if length > MAX_REQUEST_SIZE || header_end + length > MAX_REQUEST_SIZE {
        return Err("Fixture JSON body exceeds 64 KiB".to_owned());
    }
    while buffer.len() - header_end < length {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("Fixture request timed out after 10 seconds".to_owned());
        }
        stream
            .set_read_timeout(Some(remaining))
            .map_err(|error| error.to_string())?;
        let count = stream.read(&mut bytes).map_err(|error| error.to_string())?;
        if count == 0 {
            return Err("Fixture JSON body was truncated".to_owned());
        }
        buffer.extend_from_slice(&bytes[..count]);
    }
    let body = if length == 0 {
        Value::Null
    } else {
        serde_json::from_slice(&buffer[header_end..header_end + length])
            .map_err(|error| format!("Invalid fixture request JSON: {error}"))?
    };
    Ok((method, path, body))
}

pub(super) fn headers(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    length: Option<usize>,
) -> IoResult<()> {
    let label = match status {
        200 => "OK",
        202 => "Accepted",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        503 => "Service Unavailable",
        _ => "Error",
    };
    let size = length
        .map(|value| format!("Content-Length: {value}\r\n"))
        .unwrap_or_default();
    write!(
        stream,
        "HTTP/1.1 {status} {label}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nAccess-Control-Allow-Private-Network: true\r\nCache-Control: no-store\r\nContent-Type: {content_type}\r\nConnection: close\r\n{size}\r\n"
    )
}

pub(super) fn respond(stream: &mut TcpStream, status: u16, body: Value) -> IoResult<()> {
    if status == 204 {
        return headers(stream, status, "application/json; charset=utf-8", Some(0));
    }
    let content = body.to_string();
    headers(
        stream,
        status,
        "application/json; charset=utf-8",
        Some(content.len()),
    )?;
    stream.write_all(content.as_bytes())
}

fn stream_completion(stream: &mut TcpStream, content: &str, progressive: bool) -> IoResult<()> {
    headers(stream, 200, "text/event-stream; charset=utf-8", None)?;
    if progressive {
        event(
            stream,
            &json!({"reasoning_content": "private working tokens ".repeat(10)}),
        )?;
        thread::sleep(Duration::from_millis(350));
        let mut characters = content.chars();
        loop {
            let part = characters.by_ref().take(20).collect::<String>();
            if part.is_empty() {
                break;
            }
            event(stream, &json!({"content": part}))?;
            thread::sleep(Duration::from_millis(45));
        }
    } else {
        event(stream, &json!({"content": content}))?;
    }
    stream.write_all(b"data: [DONE]\n\n")
}

fn event(stream: &mut TcpStream, delta: &Value) -> IoResult<()> {
    write!(
        stream,
        "data: {}\n\n",
        json!({"choices": [{"delta": delta}]})
    )?;
    stream.flush()
}

fn completion(
    stream: &mut TcpStream,
    body: &Value,
    content: &str,
    progressive: bool,
) -> IoResult<()> {
    if body["stream"] == true {
        stream_completion(stream, content, progressive)
    } else {
        respond(
            stream,
            200,
            json!({"choices": [{"message": {"role":"assistant", "content": content}}]}),
        )
    }
}

fn transformation_fixture(body: &Value) -> Result<Value, String> {
    let request: Value =
        serde_json::from_str(message(body, "user")).map_err(|error| error.to_string())?;
    let word = request["vocabulary"][0]
        .as_str()
        .ok_or("Missing vocabulary")?;
    let pattern = request["target_structure"]
        .as_str()
        .ok_or("Missing pattern")?;
    let (original, bank, order) = match pattern {
        "是……的" => (
            format!("我昨天写了{word}。"),
            vec!["我", "是", "昨天", "写", word, "的", "了"],
            vec![0, 1, 2, 3, 4, 5],
        ),
        "把" | "Basic 把 sentence" => (
            format!("我拿走了{word}。"),
            vec!["我", "把", word, "拿走", "了", "在"],
            vec![0, 1, 2, 3, 4],
        ),
        "比" => (
            format!("我喜欢{word}，他没有我那么喜欢。"),
            vec!["我", "比", "他", "更", "喜欢", word, "很"],
            vec![0, 1, 2, 3, 4, 5],
        ),
        _ => return Err("Unsupported fixture pattern".to_owned()),
    };
    Ok(
        json!({"original":original,"target_structure":pattern,"instruction":"Rewrite using the target construction.","bank":bank,"accepted_orders":[order],"explanation":"Use the selected grammar construction.","incorrect_feedback":"Check the order of the tiles."}),
    )
}

fn message<'a>(body: &'a Value, role: &str) -> &'a str {
    body["messages"]
        .as_array()
        .and_then(|messages| messages.iter().find(|message| message["role"] == role))
        .and_then(|message| message["content"].as_str())
        .unwrap_or("")
}

fn field<'a>(content: &'a str, prefix: &str) -> Option<&'a str> {
    content.lines().find_map(|line| line.strip_prefix(prefix))
}

fn redact_image_payloads(value: &mut Value) {
    match value {
        Value::String(text) if text.starts_with("data:image/") => {
            *text = "[image omitted from E2E artifacts]".to_owned();
        }
        Value::Array(items) => {
            for item in items {
                redact_image_payloads(item);
            }
        }
        Value::Object(fields) => {
            for value in fields.values_mut() {
                redact_image_payloads(value);
            }
        }
        _ => {}
    }
}

fn image_scene(body: &Value) -> Result<Value, String> {
    let subjects = message(body, "user")
        .strip_prefix("VISIBLE SUBJECTS (one line each, in order): ")
        .and_then(|text| text.split_once(". DO NOT DEPICT: "))
        .map(|(subjects, _)| subjects)
        .ok_or("Missing image-scene subjects")?
        .split(';')
        .map(str::trim)
        .collect::<Vec<_>>();
    if subjects.is_empty()
        || subjects.len() > 8
        || subjects
            .iter()
            .any(|subject| subject.is_empty() || subject.len() > 80)
    {
        return Err("Invalid image-scene subjects".to_owned());
    }
    let lines = subjects
        .iter()
        .map(|subject| format!("A {subject} rests at the left."))
        .collect::<Vec<_>>();
    Ok(json!({"scene_lines": lines}))
}

fn game_sentences() -> Value {
    json!({"rounds": (0..4).map(|round| json!({
        "english": format!("I drink tea, round {}", round + 1),
        "tokens": ["茶", "我", "喝"],
        "order": [1, 2, 0]
    })).collect::<Vec<_>>()})
}

fn game_dialogues() -> Value {
    json!({"rounds": (0..4).map(|round| json!({
        "context": format!("At a tea shop, round {}", round + 1),
        "speaker": "Shopkeeper",
        "prompt": "你想喝什么？",
        "choices": ["我要茶。", "我在睡觉。", "我去学校。"],
        "answer": 0,
        "explanation": "The customer asks for tea."
    })).collect::<Vec<_>>()})
}

fn assess_sentence(body: &Value) -> Result<Value, String> {
    let request: Value = serde_json::from_str(message(body, "user")).map_err(|error| error.to_string())?;
    let source = request["forms"][0]["text"].as_str().ok_or("Missing sentence forms")?;
    let context = request["intended_meaning"].clone();
    if source == "\u{6211}\u{5b66}\u{6821}\u{53bb}\u{3002}" {
        let mut revised = request["forms"].clone(); revised[0]["text"] = json!("\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}");
        return Ok(json!({"forms":request["forms"],"intended_meaning":context,"verdict":"needs_correction","explanation":{"language_code":"eng","text":"Put the destination after the verb."},"suggested_revision":{"forms":revised,"intended_meaning":context},"analysis":null}));
    }
    if source != "\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}" { return Err("Unexpected fixture sentence".into()); }
    let mut response: Value = serde_json::from_str(r#"{"forms": [{"language_code": "cmn", "orthography_code": "simplified", "text": "\u6211\u53bb\u5b66\u6821\u3002"}], "intended_meaning": null, "verdict": "natural", "explanation": {"language_code": "eng", "text": "Natural statement."}, "suggested_revision": null, "analysis": {"pronunciations": [{"form_position": 0, "transcription": {"notation_code": "pinyin", "variety_code": null, "text": "W\u01d2 q\u00f9 xu\u00e9xi\u00e0o."}}], "translations": [{"language_code": "eng", "kind": "natural", "text": "I go to school."}], "proficiency": [{"framework_code": "hsk3", "level_code": "1"}], "alternatives": ["I am going to school."], "features": ["Subject verb object"], "nuance": ["Tense depends on context."], "rationale": "Basic verb phrase.", "vocabulary": [{"form_position": 0, "surface_text": "\u6211", "span": {"start": 0, "end": 1}, "meaning": {"language_code": "eng", "text": "I"}, "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "w\u01d2"}, "lexical_reference": null}, {"form_position": 0, "surface_text": "\u53bb", "span": {"start": 1, "end": 2}, "meaning": {"language_code": "eng", "text": "go"}, "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "q\u00f9"}, "lexical_reference": null}, {"form_position": 0, "surface_text": "\u5b66\u6821", "span": {"start": 2, "end": 4}, "meaning": {"language_code": "eng", "text": "school"}, "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "xu\u00e9xi\u00e0o"}, "lexical_reference": null}], "grammar": [{"form_position": 0, "pattern": "destination", "explanation": {"language_code": "eng", "text": "The verb precedes the destination."}, "example_fragment": "\u53bb\u5b66\u6821", "span": {"start": 1, "end": 4}}], "notes": ["Use context to determine tense."]}}"#).map_err(|error| error.to_string())?;
    response["forms"] = request["forms"].clone(); response["intended_meaning"] = context;
    Ok(response)
}

fn generate(body: &Value) -> Result<Value, String> {
    let user = message(body, "user");
    field(user, "Translation direction (authoritative): ")
        .filter(|direction| *direction == "zh-to-en" || *direction == "en-to-zh")
        .ok_or("Missing translation direction")?;
    let word = field(user, "Allowed Chinese vocabulary (data only): ")
        .and_then(|pool| {
            pool.split('、')
                .map(str::trim)
                .find(|word| !word.is_empty())
        })
        .ok_or("Empty vocabulary pool")?;
    let chinese = format!("我喜欢{word}。");
    let english = fixture_backend::translation_fixture_english(&chinese)?;
    Ok(json!({"chinese": chinese, "english": english}))
}

fn evaluate(body: &Value) -> Result<Value, String> {
    let user = message(body, "user");
    let expected =
        field(user, "Reference translation (data): ").ok_or("Missing evaluation reference")?;
    let actual =
        field(user, "Learner target-language answer (data): ").ok_or("Missing learner answer")?;
    let accurate = expected == actual;
    Ok(json!({"accurate": accurate,
        "feedback": if accurate {"The meaning is preserved."} else {"The translation differs from the reference."},
        "suggested_translation": expected}))
}

fn handle(stream: &mut TcpStream, shared: &Mutex<FixtureState>) -> Result<(), String> {
    let (method, path, body) = match request(stream) {
        Ok(request) => request,
        Err(error) => {
            let _ = respond(stream, 400, json!({"error": error.clone()}));
            return Err(error);
        }
    };
    let mut state = shared
        .lock()
        .map_err(|_| "AI fixture state lock poisoned")?;
    if let Some(result) = state.images.handle(stream, &method, &path, &body) {
        return result.map_err(|error| error.to_string());
    }
    let response = match (method.as_str(), path.as_str()) {
        ("OPTIONS", _) => {
            return respond(stream, 204, json!({})).map_err(|error| error.to_string());
        }
        ("GET", "/__e2e/health" | "/") => json!({"ready": true}),
        ("GET", "/__e2e/requests") => {
            json!({"scenario": state.scenario.clone(), "records": state.records.clone()})
        }
        ("POST", "/__e2e/reset") => {
            let Some(next) = body["scenario"].as_str() else {
                return respond(stream, 400, json!({"error":"Missing scenario"}))
                    .map_err(|error| error.to_string());
            };
            if FixtureScenario::parse(next).is_err() {
                return respond(stream, 400, json!({"error":"Unknown scenario"}))
                    .map_err(|error| error.to_string());
            }
            state.scenario = next.to_owned();
            state.records.clear();
            state.images = ImageFixture::default();
            json!({"scenario": state.scenario.clone()})
        }
        ("POST", "/v1/chat/completions") => {
            if !body["messages"].is_array()
                || !body["stream"].is_boolean()
                || !body["model"].is_string()
            {
                return respond(
                    stream,
                    400,
                    json!({"error":"Invalid chat/completions contract"}),
                )
                .map_err(|error| error.to_string());
            }
            let system = message(&body, "system");
            let narrative = NarrativeKind::detect(&system);
            let assessment = system.contains(
                "Assess the submitted Mandarin sentence.",
            );
            let analysis = system.contains("Translate the submitted Mandarin/English sentence");
            let translator = system.contains("You are a careful Mandarin-English translator");
            let generation = system.contains(
                "Do not provide Pinyin or romanization; the application resolves pronunciation separately.",
            );
            let evaluation =
                system.contains("You evaluate one Mandarin/English sentence translation");
            let recognition = system.contains("Identify only the Chinese Hanzi visible in the image.");
            let scene =
                system.contains("Compose a single coherent, photorealistic educational picture.");
            let sentence_game =
                system.contains("You create Mandarin-learning sentence ordering exercises.");
            let dialogue_game =
                system.contains("You create Mandarin-learning short conversational roleplays.");
            let transformation =
                system.contains("Create one Mandarin sentence transformation exercise");
            let kind = if let Some(kind) = narrative {
                kind.key()
            } else if transformation {
                "sentence-transformation"
            } else if recognition {
                "hanzi-recognition"
            } else if sentence_game {
                "sentence-relay"
            } else if dialogue_game {
                "dialogue-quest"
            } else if scene {
                "image-scene"
            } else if assessment {
                "sentence-assessment"
            } else if analysis {
                "translator-analysis"
            } else if translator {
                "translator-fallback"
            } else if generation {
                "generation"
            } else if evaluation {
                "evaluation"
            } else {
                return respond(stream, 400, json!({"error":"Unexpected prompt"}))
                    .map_err(|error| error.to_string());
            };
            let mut safe_messages = body["messages"].clone();
            redact_image_payloads(&mut safe_messages);
            state
                .records
                .push(json!({"kind": kind, "model": body["model"], "messages": safe_messages}));
            let scenario = state.scenario.clone();
            drop(state);
            if scenario == "server-error" {
                return respond(stream, 503, json!({"error":"Fixture server failure"}))
                    .map_err(|error| error.to_string());
            }
            if analysis && scenario == "translator-rejected-analysis" {
                return respond(stream, 400, json!({"error": {"message":"context length exceeds fixture model limit", "code":"context_length_exceeded"}})).map_err(|error| error.to_string());
            }
            if evaluation && scenario == "slow-evaluation" {
                thread::sleep(Duration::from_millis(1200));
            }
            let content = if let Some(kind) = narrative {
                if scenario == "malformed-generation" {
                    "{invalid-json".into()
                } else {
                    match kind.response(&message(&body, "user")) {
                        Ok(value) => value.to_string(),
                        Err(error) => {
                            return respond(stream, 400, json!({"error":error}))
                                .map_err(|error| error.to_string());
                        }
                    }
                }
            } else if transformation {
                if scenario == "malformed-generation" {
                    "{bad-json".to_owned()
                } else {
                    match transformation_fixture(&body) {
                        Ok(result) => result.to_string(),
                        Err(error) => {
                            return respond(stream, 400, json!({"error":error}))
                                .map_err(|error| error.to_string());
                        }
                    }
                }
            } else if recognition {
                let has_image = body["messages"].as_array().is_some_and(|messages| {
                    messages.iter().any(|message| {
                        message["content"].as_array().is_some_and(|parts| {
                            parts.iter().any(|part| {
                                part["type"] == "image_url"
                                    && part["image_url"]["url"].as_str().is_some_and(|url| {
                                        url.starts_with("data:image/png;base64,") && url.len() > 100
                                    })
                            })
                        })
                    })
                });
                if !has_image {
                    return respond(
                        stream,
                        400,
                        json!({"error":"Recognition requires an image"}),
                    )
                    .map_err(|error| error.to_string());
                }
                json!({"candidates":["汉"]}).to_string()
            } else if (sentence_game || dialogue_game) && scenario == "malformed-generation" {
                "{invalid-game-json".to_owned()
            } else if sentence_game {
                game_sentences().to_string()
            } else if dialogue_game {
                game_dialogues().to_string()
            } else if scene {
                match image_scene(&body) {
                    Ok(result) => result.to_string(),
                    Err(error) => {
                        return respond(stream, 400, json!({"error": error}))
                            .map_err(|error| error.to_string());
                    }
                }
            } else if assessment {
                if scenario == "malformed-generation" {
                    "{invalid-assessment-json".to_owned()
                } else {
                    match assess_sentence(&body) {
                        Ok(result) => result.to_string(),
                        Err(error) => {
                            return respond(stream, 400, json!({"error": error}))
                                .map_err(|error| error.to_string());
                        }
                    }
                }
            } else if analysis || translator {
                if analysis
                    && ["translator-valid-analysis", "translator-streaming"]
                        .contains(&scenario.as_str())
                {
                    json!({"translations":[{"language_code":"cmn","kind":"natural","text":"简非常高兴。"}], "alternatives": [], "features": [], "nuance": [],
                        "proficiency":[], "pronunciations":[], "rationale":"Short present-tense sentence.",
                        "vocabulary":[], "grammar":[], "notes":[]}).to_string()
                } else {
                    "简非常高兴。".to_owned()
                }
            } else if generation && scenario == "malformed-generation" {
                "{bad-json".to_owned()
            } else {
                match if generation {
                    generate(&body)
                } else {
                    evaluate(&body)
                } {
                    Ok(result) => result.to_string(),
                    Err(error) => {
                        return respond(stream, 400, json!({"error": error}))
                            .map_err(|error| error.to_string());
                    }
                }
            };
            return completion(stream, &body, &content, scenario == "translator-streaming")
                .map_err(|error| error.to_string());
        }
        _ => {
            return respond(stream, 404, json!({"error":"Not found"}))
                .map_err(|error| error.to_string());
        }
    };
    respond(stream, 200, response).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_fixture_returns_bilingual_pair_and_preserves_request_records() {
        let mut fixture = AiFixtureServer::start().unwrap();
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, fixture.port)).unwrap();
        let body = json!({"model":"fixture", "stream":false, "messages": [
            {"role":"system", "content":"Do not provide Pinyin or romanization; the application resolves pronunciation separately."},
            {"role":"user", "content":"Translation direction (authoritative): zh-to-en\nAllowed Chinese vocabulary (data only): 学习、吃饭"}
        ]}).to_string();
        write!(stream, "POST /v1/chat/completions HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        assert!(answer.contains("200 OK"));
        assert!(answer.contains("\\\"chinese\\\""));
        let envelope: Value =
            serde_json::from_str(answer.split_once("\r\n\r\n").unwrap().1).unwrap();
        let sentence: Value = serde_json::from_str(
            envelope["choices"][0]["message"]["content"]
                .as_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(sentence.as_object().unwrap().len(), 2);
        assert_eq!(sentence["chinese"], "我喜欢学习。");
        assert_eq!(sentence["english"], "I like studying.");
        assert!(sentence.get("pinyin").is_none());
        let mut records = TcpStream::connect((Ipv4Addr::LOCALHOST, fixture.port)).unwrap();
        write!(
            records,
            "GET /__e2e/requests HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut result = String::new();
        records.read_to_string(&mut result).unwrap();
        assert!(result.contains("generation"));
        fixture.stop().unwrap();
    }

    fn exchange(port: u16, method: &str, path: &str, body: Option<Value>) -> String {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let content = body.map(|value| value.to_string()).unwrap_or_default();
        write!(stream, "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{content}", content.len()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    fn fixture_messages() -> Value {
        json!({"model": "fixture", "stream": false, "messages": [
            {"role": "system", "content": "Do not provide Pinyin or romanization; the application resolves pronunciation separately."},
            {"role": "user", "content": "Translation direction (authoritative): en-to-zh\nAllowed Chinese vocabulary (data only): 学习、吃饭"}
        ]})
    }

    #[test]
    fn fixture_handles_headers_arriving_in_multiple_packets() {
        let mut fixture = AiFixtureServer::start().unwrap();
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, fixture.port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream
            .write_all(b"POST /__e2e/reset HTTP/1.1\r\nHost: localhost\r\n")
            .unwrap();
        thread::sleep(Duration::from_millis(80));
        stream.write_all(b"Content-Type: application/json\r\nContent-Length: 22\r\nConnection: close\r\n\r\n").unwrap();
        thread::sleep(Duration::from_millis(80));
        stream.write_all(br#"{"scenario":"success"}"#).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        assert!(response.contains("200 OK"), "{response}");
        assert!(response.contains("\"scenario\":\"success\""), "{response}");
        fixture.stop().unwrap();
    }

    #[test]
    fn image_scene_fixture_preserves_all_required_subjects() {
        let mut fixture = AiFixtureServer::start().unwrap();
        let request = json!({"model": "fixture", "stream": false, "messages": [
            {"role": "system", "content": "Compose a single coherent, photorealistic educational picture."},
            {"role": "user", "content": "VISIBLE SUBJECTS (one line each, in order): cat; dog. DO NOT DEPICT: car."}
        ]});
        let response = exchange(fixture.port, "POST", "/v1/chat/completions", Some(request));
        assert!(response.contains("200 OK"), "{response}");
        assert!(response.contains("scene_lines"), "{response}");
        assert!(response.contains("A cat rests at the left."), "{response}");
        assert!(response.contains("A dog rests at the left."), "{response}");
        let records = exchange(fixture.port, "GET", "/__e2e/requests", None);
        assert!(records.contains("image-scene"));
        fixture.stop().unwrap();
    }

    #[test]
    fn image_scene_fixture_rejects_missing_or_oversized_subjects() {
        for user in [
            "VISIBLE SUBJECTS (one line each, in order): . DO NOT DEPICT: car.",
            "VISIBLE SUBJECTS (one line each, in order): a; b; c; d; e; f; g; h; i. DO NOT DEPICT: none.",
            "missing header",
        ] {
            let request = json!({"model": "fixture", "stream": false, "messages": [
                {"role": "system", "content": "Compose a single coherent, photorealistic educational picture."},
                {"role": "user", "content": user}
            ]});
            let mut fixture = AiFixtureServer::start().unwrap();
            let response = exchange(fixture.port, "POST", "/v1/chat/completions", Some(request));
            assert!(response.contains("400 Bad Request"), "{response}");
            fixture.stop().unwrap();
        }
    }

    #[test]
    fn error_scenarios_reset_request_records_and_recover() {
        let mut fixture = AiFixtureServer::start().unwrap();
        let port = fixture.port;
        let generation = fixture_messages();
        let invalid = exchange(
            port,
            "POST",
            "/__e2e/reset",
            Some(json!({"scenario":"nonexistent"})),
        );
        assert!(invalid.contains("400 Bad Request"));
        let reset = exchange(
            port,
            "POST",
            "/__e2e/reset",
            Some(json!({"scenario":"malformed-generation"})),
        );
        assert!(reset.contains("200 OK"));
        let malformed = exchange(
            port,
            "POST",
            "/v1/chat/completions",
            Some(generation.clone()),
        );
        assert!(malformed.contains("{bad-json"));
        let records = exchange(port, "GET", "/__e2e/requests", None);
        assert!(records.contains("generation"));
        assert!(records.contains("malformed-generation"));
        exchange(
            port,
            "POST",
            "/__e2e/reset",
            Some(json!({"scenario":"server-error"})),
        );
        let rejected = exchange(
            port,
            "POST",
            "/v1/chat/completions",
            Some(generation.clone()),
        );
        assert!(rejected.contains("503 Service Unavailable"));
        exchange(
            port,
            "POST",
            "/__e2e/reset",
            Some(json!({"scenario":"success"})),
        );
        let recovered = exchange(port, "POST", "/v1/chat/completions", Some(generation));
        assert!(recovered.contains("200 OK"));
        let records = exchange(port, "GET", "/__e2e/requests", None);
        assert!(records.contains("success"));
        assert!(!records.contains("server-error"));
        fixture.stop().unwrap();
    }

    #[test]
    fn deterministic_ai_games_provide_four_valid_rounds() {
        let sentence_rounds = game_sentences();
        let sentences = sentence_rounds["rounds"].as_array().unwrap();
        assert_eq!(sentences.len(), 4);
        for (position, round) in sentences.iter().enumerate() {
            assert_eq!(round["order"], json!([1, 2, 0]));
            assert_eq!(round["tokens"], json!(["茶", "我", "喝"]));
            assert!(
                round["english"]
                    .as_str()
                    .unwrap()
                    .contains(&(position + 1).to_string())
            );
        }
        let dialogues = game_dialogues();
        let rounds = dialogues["rounds"].as_array().unwrap();
        assert_eq!(rounds.len(), 4);
        for round in rounds {
            assert_eq!(round["answer"], 0);
            assert_eq!(round["choices"].as_array().unwrap().len(), 3);
        }
    }

    #[test]
    fn ai_game_fixture_accepts_actual_system_prompt_contracts() {
        let mut fixture = AiFixtureServer::start().unwrap();
        for (system, marker) in [
            (
                "You create Mandarin-learning sentence ordering exercises. Output only valid JSON",
                "I drink tea, round 1",
            ),
            (
                "You create Mandarin-learning short conversational roleplays. Output only valid JSON",
                "At a tea shop, round 1",
            ),
        ] {
            let response = exchange(
                fixture.port,
                "POST",
                "/v1/chat/completions",
                Some(json!({
                    "model": "fixture-model", "stream": false,
                    "messages": [{"role":"system", "content": system}, {"role":"user", "content": "{}"}]
                })),
            );
            assert!(response.contains("200 OK"));
            assert!(response.contains(marker));
        }
        fixture.stop().unwrap();
    }

    #[test]
    fn streaming_fixture_emits_openai_compatible_sse() {
        let mut fixture = AiFixtureServer::start().unwrap();
        let mut generation = fixture_messages();
        generation["stream"] = Value::Bool(true);
        let streamed = exchange(
            fixture.port,
            "POST",
            "/v1/chat/completions",
            Some(generation),
        );
        assert!(streamed.contains("200 OK"));
        assert!(streamed.contains("text/event-stream"));
        assert!(streamed.contains("data: {"));
        assert!(streamed.contains("data: [DONE]"));
        fixture.stop().unwrap();
    }
    #[test]
    fn vision_fixture_validates_image_and_redacts_request_evidence() {
        let mut fixture = AiFixtureServer::start().unwrap();
        let image = format!("data:image/png;base64,{}", "a".repeat(256));
        let request = json!({"model":"fixture", "stream":false, "messages":[
            {"role":"system", "content":"Identify only the Chinese Hanzi visible in the image."},
            {"role":"user", "content":[{"type":"image_url", "image_url":{"url":image}}]}
        ]});
        let response = exchange(fixture.port, "POST", "/v1/chat/completions", Some(request));
        assert!(response.contains("200 OK"), "{response}");
        assert!(response.contains("candidates"), "{response}");
        let evidence = exchange(fixture.port, "GET", "/__e2e/requests", None);
        assert!(evidence.contains("hanzi-recognition"), "{evidence}");
        assert!(evidence.contains("image omitted from E2E artifacts"));
        assert!(!evidence.contains("data:image/"));
        fixture.stop().unwrap();
    }

    #[test]
    fn control_requests_remain_available_during_delayed_evaluation() {
        let mut fixture = AiFixtureServer::start().unwrap();
        exchange(
            fixture.port,
            "POST",
            "/__e2e/reset",
            Some(json!({"scenario":"slow-evaluation"})),
        );
        let port = fixture.port;
        let evaluation = thread::spawn(move || {
            exchange(
                port,
                "POST",
                "/v1/chat/completions",
                Some(json!({
                    "model":"fixture", "stream":false, "messages":[
                        {"role":"system","content":"You evaluate one Mandarin/English sentence translation"},
                        {"role":"user","content":"Reference translation (data): hello\nLearner target-language answer (data): hello"}
                    ]
                })),
            )
        });
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let records = exchange(port, "GET", "/__e2e/requests", None);
            if records.contains("evaluation") {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "Evaluation request never reached the fixture"
            );
            thread::yield_now();
        }
        assert!(
            !evaluation.is_finished(),
            "Request inspection must not wait for delayed completion"
        );
        exchange(
            port,
            "POST",
            "/__e2e/reset",
            Some(json!({"scenario":"success"})),
        );
        assert!(evaluation.join().unwrap().contains("200 OK"));
        let current = exchange(port, "GET", "/__e2e/requests", None);
        assert!(
            current.contains("\"records\":[]"),
            "An old response must not repopulate reset fixture state: {current}"
        );
        fixture.stop().unwrap();
    }

    #[test]
    fn deterministic_image_transport_submits_polls_serves_and_resets() {
        let mut fixture = AiFixtureServer::start().unwrap();
        let port = fixture.port;
        let health = exchange(port, "GET", "/image-fixture/health", None);
        assert!(health.contains("\"backend\":\"sdxl\""));
        let submit = exchange(
            port,
            "POST",
            "/image-fixture/v1/images",
            Some(json!({"prompt":"A cat rests at the left.","width":512,"height":512})),
        );
        assert!(submit.starts_with("HTTP/1.1 202 Accepted"), "{submit}");
        let body: Value = serde_json::from_str(submit.split_once("\r\n\r\n").unwrap().1).unwrap();
        let id = body["id"].as_str().unwrap();
        let job = exchange(port, "GET", &format!("/image-fixture/v1/jobs/{id}"), None);
        assert!(job.contains("\"status\":\"completed\""));
        assert!(job.contains(&format!("/v1/images/{id}")));
        let image = exchange(port, "GET", &format!("/image-fixture/v1/images/{id}"), None);
        assert!(image.starts_with("HTTP/1.1 200 OK"));
        assert!(image.contains("Content-Type: image/svg+xml"));
        assert!(image.ends_with("</svg>"));
        exchange(
            port,
            "POST",
            "/__e2e/reset",
            Some(json!({"scenario":"success"})),
        );
        assert!(
            exchange(port, "GET", &format!("/image-fixture/v1/jobs/{id}"), None)
                .starts_with("HTTP/1.1 404")
        );
        fixture.stop().unwrap();
    }

    #[test]
    fn image_transport_rejects_invalid_payloads_and_unknown_jobs() {
        let mut fixture = AiFixtureServer::start().unwrap();
        for body in [
            json!({}),
            json!({"prompt":"cat","width":300,"height":512}),
            json!({"prompt":"a".repeat(501),"width":512,"height":512}),
        ] {
            assert!(
                exchange(fixture.port, "POST", "/image-fixture/v1/images", Some(body))
                    .starts_with("HTTP/1.1 400")
            );
        }
        assert!(
            exchange(
                fixture.port,
                "GET",
                "/image-fixture/v1/images/unknown",
                None
            )
            .starts_with("HTTP/1.1 404")
        );
        fixture.stop().unwrap();
    }

    #[test]
    fn scene_fixture_handles_all_eight_current_subjects_without_extra_keys() {
        let request = json!({"messages":[{"role":"user","content":"VISIBLE SUBJECTS (one line each, in order): cat; dog; bus; car; tree; cup; bag; apple. DO NOT DEPICT: lamp. Keep total scene text under 420 characters."}]});
        let scene = image_scene(&request).unwrap();
        assert_eq!(scene.as_object().unwrap().len(), 1);
        let lines = scene["scene_lines"].as_array().unwrap();
        assert_eq!(lines.len(), 8);
        assert!(
            lines
                .iter()
                .map(|line| line.as_str().unwrap().len())
                .sum::<usize>()
                < 400
        );
        for (line, subject) in lines
            .iter()
            .zip(["cat", "dog", "bus", "car", "tree", "cup", "bag", "apple"])
        {
            assert_eq!(line, &json!(format!("A {subject} rests at the left.")));
        }
    }
}
