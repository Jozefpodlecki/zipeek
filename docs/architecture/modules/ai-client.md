# AI client boundary

Provider-specific reasoning controls are omitted unless explicitly requested. Untrusted transformation responses exclude pronunciation fields; linguistic validation remains separate from optional contextual scene metadata. These are request and validation contracts rather than evidence of model compliance.

## Shared failure contract

`AiFailureClass::TransportTimeout` identifies request/response transport timeouts and HTTP 408/504, independently of the enclosing execution `Deadline`. Both remain retryable. Tool-round/handler wrappers preserve this distinction. Native refinement reports the request timeout separately from its configured session budget. Typed unavailable tool results are correlated back into inference and can be retried within existing call/round limits; they do not suppress a later identical request as successful evidence.

`zipeek-ai-protocol::failure::AiFailure` owns serializable failure class, service identity, optional HTTP status and diagnostic detail. The AI client retains typed provider failures; native AI, desktop IPC, the mandatory service bridge and realtime responses carry the same contract. Machine-readable provider codes and HTTP status determine classification, not diagnostic message text. Unknown message-only stream errors are conservatively permanent. Buffered and streaming native server failures use the same generation-error mapping. The Web presentation owns concise notifications and logs diagnostic details. Sentence Translator limits plain-output recovery to structured rejection and appropriate unusable-output failures; transport, authentication, cancellation and busy failures propagate instead of triggering another request. AI Settings diagnostic requests use RequestScope and invalidate pending results when configuration changes. The compiler uses the shared bounded retryability policy, including Busy and Unavailable. Request invalidation does not establish provider-side cancellation. These changes require native/WASM compilation and regression acceptance.

`zipeek-ai-client` is a native-and-browser-WASM OpenAI-compatible HTTP client implemented in Rust with `reqwest =0.13.5`. `lib.rs` only declares modules and re-exports the public API. Internals are split by responsibility:

| File | Responsibility |
| --- | --- |
| `src/client.rs` | `AiClient(ClientConfig)`; HTTP POST, SSE response assembly, configurable progress callback, native five-minute total deadline, and connection diagnostics |
| `src/config.rs` | URL validation, `/v1/chat/completions` construction, credential and insecure-remote-HTTP safeguards |
| `src/protocol.rs` | Serde request and response wire types |
| `src/stream.rs` | Incremental SSE parser handling network chunk and UTF-8 boundaries, completion markers, output limits and malformed streams |
| `src/prompts.rs` | Translation directions, source checks, translation and connection-test messages |
| `src/error.rs` | Status-specific errors, provider JSON parsing, bounded/redacted diagnostic text |

There is **no JavaScript HTTP transport**, wasm-bindgen HTTP binding or platform-specific stub. `reqwest` uses browser Fetch on WASM and the native async HTTP stack on desktop. AI settings and tab-memory API-key storage live in `zipeek-browser/src/ai_configuration.rs`; `zipeek-web/src/platform/ai/mod.rs` passes the key per request without storing it in `AiClient`. The API key remains in tab memory and is never persisted.

`zipeek-ai-protocol` is the pure sentence-analysis contract owner: it builds structured-analysis prompts, parses returned JSON, validates vocabulary and grammar against exact source/translation spans, and builds repair prompts. The web service still orchestrates the structured request, one repair, and plain-translation fallback when a provider rejects structured output with HTTP 400/422. No analysis fields or SQL have moved into the HTTP client.

## Endpoint and browser restrictions

Distinguish the generic HTTP client from the external endpoint settings form. `zipeek-browser/src/ai_configuration.rs::ExternalAiEndpoint::parse` accepts only HTTP private or loopback IPv4 socket addresses with `/v1` or `/v1/`; private LAN uses port 1234, loopback permits nonzero ports except reserved managed port 1430. The generic client supports HTTP(S), but rejects noncanonical managed loopback URLs and remote plaintext API keys. The managed URL is `https://localhost:1430/v1/`. These are different admission boundaries, not interchangeable configuration contracts. `SessionKey` binds the secret to its endpoint in memory and redacts Debug output. Saved preferences are not proof of live connectivity.

The SSE parser limits an event to 1 MiB and accumulated output to 4 MiB (`stream.rs`). Authored regression cases cover fragmented Unicode, tool IDs and ordering, truncated streams, reasoning counts and clean empty stops. These tests were inspected, not executed.


Tool-capable consumers use `complete_tool_turn` with `ToolTurnRequest`. It transports definitions, tool choice, nullable assistant content, stable calls and correlated results through the existing chat endpoint, in JSON or SSE. SSE calls assemble name/argument fragments by index and stable ID; malformed IDs, late calls, incomplete streams, unknown tool names and invalid finish reasons fail. Arguments are never executed by transport. `complete_tool_turn_outcome` distinguishes a validated, well-formed empty assistant `stop` (`ToolTurnOutcome::EmptyStop`) from a normal `Completed(ToolTurn)` and transport/provider failures. `complete_tool_turn` retains its strict non-empty final-response contract by converting an empty stop into the existing empty-completion error. The tool executor decides whether an explicit evidence-collection workflow may accept that termination. Text-only completion methods reject unexpected tool calls. Output budget and temperature are configurable; transport bounds response bytes and preserves URL/key safeguards. Reusable handler registration, argument-schema validation and execution policy belong to [AI tools](ai-tools.md), not this client.

The Rust client rejects non-HTTP(S) URLs, URL-embedded credentials, query/fragment in the base URL, and API-key transmission over non-loopback HTTP. Native builds configure the shared `HTTP_COMPLETION_DEADLINE` (300 seconds) on `reqwest::Client` and use the same value for the native desktop AI HTTP adapter response deadline, replacing its previous 180-second value. The desktop adapter retains separate bounded connection and write operations, so this is not an exact identical end-to-end timer. **The browser reqwest adapter does not expose `ClientBuilder::timeout` on wasm32**: the browser client therefore does not enforce that five-minute deadline. Streaming progress still works, but a separate target-independent timeout/cancellation design is needed before promising bounded browser requests. The current error classifier maps `reqwest` transport timeouts to `AiFailureClass::Deadline`; the refinement scheduler consequently labels these as session deadline exhaustion even when the session budget remains. The 300-second HTTP deadline and the refinement session deadline are distinct. Correcting classification and retry diagnostics remains part of [TODO-11](../../todo/11-dictionary-assignment-coverage.md). Native builds use an explicit no-redirect policy. The WASM `reqwest` adapter does not offer the same redirect configuration: browser Fetch may follow redirects; the client rejects responses whose final URL differs from the requested URL, but this is an **after-the-request check**, not a guarantee that the browser did not forward a request. Prefer a direct trusted `/v1/` endpoint. Standard browser CORS, mixed-content, and HTTPS rules still apply.

The default request contract uses `stream: true` and consumes `text/event-stream` using `reqwest::Response::bytes_stream`. A provider that returns a conventional JSON completion despite requesting streaming is also accepted without an extra model call. SSE frames are bounded and must terminate with `[DONE]` or a `finish_reason`; an incomplete response is rejected. The client exposes `complete_streaming(messages, api_key, on_delta)` for progress-aware consumers and retains `complete()` as the assembled-text wrapper. The web translation page and sentence-translation exercise now consume streaming progress. An accessible status widget displays the current phase and observed character count; it does not invent a completion percentage. During structured analysis, partial JSON and private model reasoning are never displayed as final learning content. Models that emit `reasoning_content` can report activity before any answer text appears.

Provider HTTP errors are translated to bounded readable messages. If a provider supplies JSON `error.message` and `error.code`, the message is sanitized, truncated and redacted against the supplied API key and common bearer patterns. Raw HTML and unrecognized error bodies are not shown. The actual configured model may still reject structured analysis because of context length, token budget, or provider capability: a successful plain fallback is not proof that analysis succeeded.

`AiClientError` now preserves typed HTTP status, the original URL-redacted transport source, output/context exhaustion, cancellation, deadline and empty tool completion. Tool-round and handler context retains the source chain; callers classify failures through `AiFailureClass` rather than matching diagnostic text. Remaining generic protocol/configuration messages are conservatively permanent. `ProviderCapabilities` distinguishes configured allowances, unknown provider capacity, unsupported features and probe observations; a requested stream or reasoning option alone is not evidence of support. Compiler preflight currently observes native tools and valid structured responses. Exact tokenizer discovery and provider reasoning replay remain unimplemented. These changes have not been compiled or tested in this checkpoint.

## Configured context and completion outcomes

`zipeek-ai-client/src/context.rs` provides a shared, dependency-free `ContextBudget` and `ContextUsage` for native and WASM callers. The input allowance is the caller-configured model window minus requested completion tokens and safety/template reserve. Serialized messages and tool definitions or the strict response format are included in the estimate. The estimator counts ASCII alphanumeric runs at approximately three bytes per token and other UTF-8 bytes individually; it intentionally does not treat Hanzi as English words. This is a heuristic, not the actual model tokenizer. Provider-reported usage remains separate telemetry. The compiler configures a 20,000-token maximum (default) with a 1,024-token reserve; the actual server context must be configured to match. Lower windows and reserve adjustments are explicit. No universal context length or provider capability is inferred from the model name.

`AiClient::complete_text_outcome` distinguishes a clean `stop` with no answer from completed text, for explicit workflow recovery. `complete_with_options` and ordinary chat retain their strict nonempty response contract. Both HTTP JSON and SSE share this outcome; incomplete streams, provider errors and output-limit termination are not silently accepted. The compiler uses one corrective structured retry for empty stops or invalid JSON/schema/type responses. The original source evidence and schema remain unchanged. Stream DEBUG activity reports first observed answer/reasoning activity and bounded count increments (native elapsed time where available), never reasoning text or response contents. A buffered response is not a measured time-to-first-token.

Exact model token counting, capability discovery beyond the live preflight, adaptive estimation from provider-reported usage and provider-specific reasoning continuation are not yet implemented. The actual inference endpoint remains the authority on accepted context length.

## Deterministic integration fixtures

`tests/fixtures/complex_zh_en.json` and `complex_en_zh.json` include complex concessive/conditional sentences with expected translation, two grammar explanations and three vocabulary items each. These are **hand-authored fixture expectations, not model evaluations**. `tests/http_integration.rs` launches a local TCP HTTP server and checks real reqwest request serialization, authorization headers, HTTP status handling, translation responses and `zipeek_ai_protocol::sentence_analysis::parse` validation for both directions. It exercises a structured HTTP 400 followed by a successful plain translation. These tests run without a live AI model.

`tests/live_model.rs` is ignored by default and invokes a real configured model for both fixture sentences. The detailed analysis uses streaming and prints incremental deltas to stdout with `--nocapture`, so lengthy generation shows progress before completion. It asserts nonempty plain translation and complete schema-valid analysis; it does not claim semantic equivalence to the hand-authored reference translation. A failure here may indicate the model cannot comply with the structured contract even if plain translation succeeds.

### Windows validation

```powershell
cargo test -p zipeek-ai-client
cargo test -p zipeek-ai-client --test http_integration
cargo check -p zipeek-ai-client --target wasm32-unknown-unknown
cargo check -p zipeek-web --target wasm32-unknown-unknown
cargo fmt --all -- --check
```

To exercise your local OpenAI-compatible model (example LM Studio endpoint), from PowerShell:

```powershell
$env:ZIPEEK_AI_ENDPOINT = "http://127.0.0.1:1234/v1/"
$env:ZIPEEK_AI_MODEL = "your-loaded-model-id"
# Optional: $env:ZIPEEK_AI_KEY = "your-key"
cargo test -p zipeek-ai-client --test live_model -- --ignored --nocapture
```

Afterward run the existing managed Chrome Translate Sentence fixture scenarios from `zipeek-e2e`, and manually check the screenshot's structured-analysis rejection against the actual model. Node source tests do not validate Rust compilation or live browser behavior.

## Streaming browser acceptance

The managed E2E AI fixture now accepts both `stream: true` SSE and legacy JSON completions. `translator-streaming` intentionally sends a reasoning delta before delivering a fragmented structured-analysis response, giving the Chrome scenario time to assert the accessible `data-ai-stream-progress` status before the final result. Generation and evaluation fixtures also return SSE to match the real Rust HTTP contract. The fixture's private reasoning text is never displayed by the UI; only its length is surfaced. These Chrome scenarios still require actual Chrome/WebDriver execution.

## typed protocol and structured-analysis contract

`zipeek-ai-client/src/message.rs` defines serializable/deserializable `ChatMessage` and `ChatRole` for ordinary translation and connection tests. The HTTP request and non-streaming response are typed; the SSE decoder deserializes typed per-choice deltas, including opaque reasoning activity counts. The public generic completion entry points continue accepting existing serializable message collections while callers migrate away from `serde_json::Value`.

`zipeek-ai-protocol/src/sentence_analysis/prompt.rs` owns the deliberately explicit translation and linguistic-evidence prompt; `schema.rs` owns the strict provider JSON Schema, and `sentence_analysis.rs` owns the `SentenceAnalysis` domain types and semantic evidence checks. All ten top-level fields are required, including empty enrichment arrays; unknown properties and ungrounded vocabulary/grammar fragments are rejected. The schema requires nested item objects to contain only their declared fields. `estimated_hsk` remains an estimate and may be null.

The Translate Sentence workflow requests OpenAI-compatible `response_format: {type: "json_schema", json_schema: {name: "sentence_analysis", strict: true, schema: ...}}` with streaming. If the provider rejects that format with HTTP 400/422, Zipeek retries the existing pedantic prompt without provider-side schema enforcement, then retains its plain-translation fallback. Partial structured JSON remains hidden until `SentenceAnalysis::parse` succeeds, and a single bounded repair attempt is still supported.

**Limits:** Neither JSON Schema nor substring matching proves correct pinyin or linguistic interpretation. The live Qwen test provided by the user passed both fixture directions in 182.64 seconds on an earlier version; the historical source's stricter contract and schema negotiation need a fresh native/WASM and live-model run. Dictionary-backed reading verification is a separate future enhancement. Browser provider support for strict JSON Schema varies; schema rejection is not the same as translation failure.

## image recognition request boundary

`RecognizeHanziPage` uses the existing generic serializable chat message interface to send a multimodal OpenAI-compatible `image_url` data URL only after pressing Recognize. Images are composited to a bounded 768 by 480 canvas, not persisted; the web controller validates model candidates independently of model-supplied meanings or pinyin and checks exact dictionary entries. The E2E fixture redacts image data from captured request records. The client does not currently advertise a vision-capability probe or provide a cross-platform abort signal, so production acceptance must verify the selected model and cancellation behavior. No new dependency is introduced.

R537: Hanzi recognition parses candidate responses with category and JSON line/column diagnostics and logs safe structural metadata on failure. It does not log model text or image data. The workspace samples theme surface/ink colors at paint time and repaints on appearance changes.


## AI Settings diagnostic lifecycle

`crates/zipeek-web/src/settings/page/ai/` owns the Settings AI page (`page.rs`), callback and asynchronous request orchestration (`controller.rs`), request-ticket reducer (`state.rs`) and diagnostic display (`diagnostics.rs`). Synchronous request gating prevents a rapid second test from launching before Yew rerenders; reducer ticket checks discard stale completions after edits, saves, dismissal, restart or unmount. **Dismiss test** invalidates display publication; it does **not** abort an already-started HTTP call. Verify with locked Rust/WASM and browser tests before claiming acceptance. This is diagnostic connectivity, not R608 evaluator evidence or mastery scoring.
