# Local AI server boundary

The native `zipeek-ai-server` executable uses the Git-locked `mistralrs` GGUF backend. It accepts `--bind 127.0.0.1:1430` and rejects non-loopback binds. The existing Tauri Services manager owns the `ai` sidecar.

## Model selection and inference

The HTTP request boundary accepts shared protocol tool definitions, selection, nullable assistant content, native calls and correlated tool-result history. AI core carries transport-neutral tool definitions, calls and selection without adding dependencies. The mistralrs adapter uses native `set_tools`, `set_tool_choice`, `add_message_with_tool_call` and `add_tool_message`; SDK-parsed calls become core events and OpenAI-compatible JSON/SSE. No text extraction, callbacks, autonomous SDK rounds or application handlers run in the inference server. The reusable application executor lives in [AI tools](ai-tools.md).

Definitions and conversation sequences are validated before inference. Calls are checked for valid JSON-object arguments, unique IDs, requested names/choice, history ID reuse, bounds and correct event ordering. Tool-only assistant output is valid and finishes with `tool_calls`; final text finishes with `stop`. SSE arguments split on UTF-8 boundaries. Invalid calls, ignored required choices and incomplete generation cannot emit a successful final marker. Existing cancellation, response limits and bounded backpressure apply. The binary realtime protocol has no tool contract and rejects unexpected tool events.

Backends declare `unsupported`, `unverified` or `supported` tool capability; `/v1/models` exposes this status and `tools_with_structured_output: false`. Unsupported backends reject tool requests/history with HTTP 501 before inference. The local SDK adapter reports `unverified` at runtime because it cannot infer model/template acceptance from API availability. The native test suite and a real Qwen3.5-9B Q4_K_M tool/result round trip pass; this verifies that specific configuration, without automatically promoting arbitrary loaded GGUFs. Tool use combined with constrained output in the same turn is explicitly unsupported; consumers can collect tool evidence first, then send correlated history in a separate constrained final request without tools. Dependency pins are unchanged.

`local_model` owns the backend and the shared `ModelResolver` used by Tauri. An explicit managed or external selection takes precedence over `ZIPEEK_AI_MODEL_PATH`, followed by exactly one GGUF under `models/ai` relative to the working or executable directory. Ambiguous directories, missing files and invalid GGUF headers fail explicitly. No compatibility module for the removed llama.cpp backend is provided.

The loader passes the canonical local directory and selected filename to `GgufModelBuilder`, with no Hub token source. Existing local files supply weights and GGUF metadata; startup does not select a remote repository or download a model. The SDK uses the embedded tokenizer/chat template when available. Unsupported model architectures or missing required metadata remain startup errors.

`ZIPEEK_AI_GPU_LAYERS` retains its default of 0 for CPU execution. A positive value maps that many layers to device 0 through the SDK device map. `ZIPEEK_AI_CONTEXT` defaults to 8192 and accepts 512 through 131072. The builder limits concurrent sequences to one; the Axum semaphore also serializes requests. The manifest enables the CUDA feature selected by the user, so native compilation requires the corresponding CUDA toolchain even when runtime configuration selects CPU.

The model is loaded once on a blocking worker. Generation uses the SDK async stream and keeps the advertised `local-gguf` ID, HTTP endpoints, SSE/JSON responses and binary realtime protocol. Sampling carries the requested temperature and output budget; temperature zero uses the deterministic sampler. Positive-temperature requests do not claim a fixed sampling seed. Prompt truncation is disabled, so context overflow fails instead of silently discarding input.

Structured requests use the owning JSON Schema through `Constraint::JsonSchema`, followed by independent final schema validation. Content and reasoning are emitted separately; a reasoning-tag splitter also handles tags in raw content. Total emitted text is bounded to 4 MiB. Only a normal text stop with valid structured content, or a validated native tool-call finish, emits Complete. Token/context limits, unfinished reasoning, SDK errors and stream closure without a terminal marker fail explicitly.

The native generation boundary distinguishes invalid model responses from backend failures and output limits. HTTP 502 carries the machine-readable `invalid_response` or `output_limit` code where applicable; SSE and realtime use the same failure classification. Built-in schema validation identifies the first rejected property or array position; custom schema validation reports the existing protocol validator reason. Malformed JSON reports parser category, line and column. Diagnostics include schema name and content size without logging the generated passage. HTTP completion logs additionally record prompt bytes, output-token budget, first observed generation-event latency, reasoning characters and duration. These counters are not tokenizer measurements or calibrated GPU timings. The existing JSON constraint remains active; real-model validation and inference performance acceptance are pending.

Cancellation is checked while waiting for a stream and between chunks, with a 25 ms polling interval while idle. Cancellation or dropping the generation future drops the SDK response receiver; the SDK scheduler detects closed response groups and cooperatively cancels them. It cannot interrupt an active GPU kernel immediately.

HTTP tests use a private deterministic backend and do not load weights. E2E fixtures remain owned by the E2E crate. No production fixture mode is shipped.

## Sentence Practice realtime transport

UUID-backed Sentence translation uses the binary Postcard `/v1/realtime` WebSocket endpoint when the saved model is `local-gguf`, the identifier advertised by Local AI. The saved endpoint must be loopback HTTP(S) without embedded credentials. Other model identifiers retain the existing HTTP completion path, including the native Tauri adapter for LM Studio. The free-text translator and other generated exercises retain their existing transports.

The WebSocket transport sends and receives binary frames encoded with Postcard 1.2.0. Serde externally tagged enums provide positional discriminants; JSON internally tagged wire enums are not used. Both browser and server must run matching builds. The HTTP OpenAI-compatible endpoints remain JSON. The realtime request format is `sentence_pair` for generation or `translation_evaluation` for assessment. The server maps these to its existing structured output grammars. Each request has a fresh UUID, a 512-token output budget and temperature 0.2. The browser accumulates matching `started`, `delta` and `completed` frames, bounds individual frames to 16 KiB and translation output to 64 KiB, and then applies the existing sentence/vocabulary or evaluation validator. Partial or failed responses never produce playable tiles or scores. The connection and generation share a 120-second client deadline.

`zipeek-browser::text_socket` owns typed binary browser bindings, `ArrayBuffer` handling and listener cleanup. `zipeek-ai-protocol::realtime_response` owns the pure response sequence and size rules. `zipeek-web::services::ai` owns request orchestration. The Practice generation hook and translation reducer/component own request cancellation and reject stale results. Cancellation, timeout and navigation drop the active future, send a cancellation frame when possible and close the socket. No automatic HTTP retry follows a Local AI realtime failure; the user can retry the exercise. A successful evaluation is scored only through the existing explicit Continue action.

When a browser request with `Origin: http://localhost:1421` receives `403 request origin is not allowed` from port 1430, the running process does not match the source default policy. Identify the listener and restart the appropriate managed AI sidecar before changing any origin rules. Do not loosen CORS to arbitrary origins.

Default allowed origins include the existing port 1420 origins, the configured desktop development port 1421 on localhost/127.0.0.1, and exact Tauri application origins `http://tauri.localhost`, `https://tauri.localhost` and `tauri://localhost`. Origin matching remains exact. Root/Pages E2E instances explicitly authorize their ephemeral browser origin; this does not authorize arbitrary hosted origins on the production server. Native WebView and actual GGUF acceptance remain separate from deterministic Chrome acceptance.

The approved Postcard dependency is pinned at 1.2.0, already present transitively in the existing lockfile. No settings format, personal-data schema or dictionary change is required. Requests carry the same selected vocabulary, sentence and learner answer as the existing approved AI workflow; keys and learning history are not added to WebSocket messages.

### Realtime verification

`crates/zipeek-e2e/tests/translation_realtime.rs` constructs the production `AiServer` with a test-owned deterministic `GenerationBackend`. It exercises real browser sockets, origin checks, typed generation and evaluation, both translation directions, malformed output, retry, cancellation, navigation and disconnect recovery at both deployment bases. This checks transport and workflow integrity, not real-model translation quality. See [current verification](../../project-management/current.md) and [E2E architecture](../../testing-quality/e2e/e2e-architecture.md).

## Security and lifecycle

The process only binds to loopback. The server only authorizes known browser origins, including development localhost. The model file and user prompts remain on this computer when Local AI is selected. The model itself is not included in source ZIPs or Tauri bundles. Services settings control process startup; AI settings select the provider and model, without duplicating process actions.

LM Studio uses the configured HTTP-compatible endpoint and model discovered through `/v1/models`. The default external endpoint is `http://127.0.0.1:1234/v1/`; the user can edit it in Language AI or Services. In browser/WebView mode the existing reqwest/WASM transport remains subject to CORS and mixed-content rules; a native Tauri HTTP proxy is not yet integrated. Credentials are not persisted; the client rejects transmitting keys over non-loopback unencrypted HTTP.

## Acceptance still required

The Rust and WASM builds, native DLL linkage, model loading, true GGUF inference and SSE with an installed model have not been run in the packaging environment. On Windows, use `cargo check -p zipeek-ai-server -p zipeek-app`, `cargo test -p zipeek-ai-server -p zipeek-ai-client`, and `cargo check -p zipeek-web --target wasm32-unknown-unknown`. Rebuild the sidecar explicitly with `cargo make desktop-servers-build-release`; the development host reuses existing optimised executables. Then start AI from Settings > Services and test both Local AI and LM Studio in Settings > AI. Test the external model list with GET `/v1/models` and a short translation; verify SSE and model failure recovery.

## Reasoning control request contract
The realtime `start.request` and the local HTTP `/v1/chat/completions` request accept a `reasoning` string enum: `auto`, `disabled`, or `enabled`. Omitted values default to `auto`. The typed protocol validates values strictly, and the server maps them into `GenerationOptions.reasoning`. The browser's Sentence Translation request currently sends `auto`, preserving existing behavior rather than making exercises fail.

The mistralrs adapter leaves `auto` unspecified in the SDK request and maps `disabled`/`enabled` to `enable_thinking(false/true)`. The SDK validates model reasoning capabilities and can reject unsupported controls. Reasoning deltas remain separate from answer text. Unit tests verify the mapping; actual model reasoning behavior remains a live-model acceptance gate.

## Realtime server transport boundary
`realtime/connection.rs` owns the private `RealtimeConnection(WebSocket)` wrapper. It validates incoming binary Postcard frames with `ClientFrame::parse`, serializes outgoing `ServerFrame` to binary frames, enforces a 15-second send deadline and distinguishes send timeout, transport, encoding and invalid-frame errors. Control ping/pong messages are skipped at this layer; protocol ping receives a typed pong in the session. Invalid binary payloads or incoming text frames cause a WebSocket policy-close (1008) without echoing raw user content in diagnostics. The `recv_frame` loop consumes individual socket messages without accumulating partial state across awaits, allowing use in the session's `tokio::select!` loop.

`realtime/session.rs` retains request ownership, cancellation on drop, worker-event ordering, idle timeout, semaphore acquisition and active-request responses. Existing frontend and inference framing remains unchanged. The runtime and browser acceptance checks remain outstanding.

## Compiler custom schemas and diagnostics

HTTP strict JSON Schema requests may use a bounded application-owned object schema with a valid name. Built-in named exercise schemas remain exact. The shared protocol validator rejects unsupported keywords, excessive size/depth and invalid schema/value bounds; the native backend uses the validated schema as its inference constraint and validates the final JSON. No dictionary-specific implementation or source access enters the server. Request logs identify schema name, message/tool counts, reasoning mode and budget; completion logs identify status, output size, reasoning character count, tool calls and duration. Raw reasoning remains excluded from HTTP responses. Rebuild the local server before running the compiler with its custom schemas.


## Native operational logging

The server binary owns a `zipeek-logging` guard for its lifetime. HTTP completion start, rejection and finish events use structured `tracing` fields (request identity, schema name, streaming mode, output budget, counts and duration); realtime connection failures use warning events. The same native file and independent filter configuration as the [compiler editorial workflow](../../dictionary-data/editorial-workflow.md) is available. Give the server and compiler distinct log files. Logging is separate from inference transport and never stores model reasoning text in these events.
