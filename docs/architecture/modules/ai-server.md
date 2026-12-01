# Local AI server boundary

The native `zipeek-ai-server` executable now starts a real `llama-cpp-2` GGUF inference backend, not the fixture provider. It requires an explicitly selected local model. The executable accepts `--bind 127.0.0.1:1430` and rejects non-loopback binds. The service is managed by the existing Tauri Services manager as the `ai` sidecar.

## Model selection

Set `ZIPEEK_AI_MODEL_PATH` to the GGUF file before starting Tauri, or install exactly one `.gguf` file under `models/ai` relative to the process working directory or executable directory. Multiple GGUF candidates require an explicit environment variable to avoid nondeterministic model selection. Startup fails if the file is missing. `ZIPEEK_AI_GPU_LAYERS` selects GPU offload (default 0), and `ZIPEEK_AI_CONTEXT` selects the context window (default 8192, accepted 512–131072).

The server advertises model ID `local-gguf` and retains one loaded model for the process lifetime. A per-request llama.cpp context is created on a blocking worker. Requests are serialized by the Axum semaphore, tokens are generated with the checkpoint's own embedded chat template, streaming output is bounded, and cancellation is checked during prompt and generation loops. Sampling uses the requested temperature and a fixed seed for repeatable diagnostics. Request cancellation is cooperative and can only interrupt between native decode calls.

The existing Axum OpenAI-compatible endpoints remain `/health`, `/v1/models`, and `/v1/chat/completions`; generation supports text chat with SSE or JSON output. Structured provider-side JSON Schema is not implemented here; the web translation workflow retains its prompt-enforced fallback when structured requests are rejected. This is a text-only backend, not a vision-capable model. The AI-server crate publishes `AiServer` and `RunningAiServer` from `server.rs`; its `lib.rs` contains only module declarations and exports. The private HTTP unit-test module defines its own deterministic backend so tests do not require a GGUF. There is no `fixture-backend` production Cargo feature or public fixture backend. The E2E crate owns its own `GenerationBackend` stub for server-contract tests, while browser journeys use the independent loopback HTTP fixture managed by the E2E harness. No fixture-mode executable is shipped.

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

LM Studio uses the configured HTTP-compatible endpoint and model discovered through `/v1/models`. The default proposal is `http://192.168.1.148:1234/v1/`, but the user can edit it. In browser/WebView mode the existing reqwest/WASM transport remains subject to CORS and mixed-content rules; a native Tauri HTTP proxy is not yet integrated. Credentials are not persisted; the client rejects transmitting keys over non-loopback unencrypted HTTP.

## Acceptance still required

The Rust and WASM builds, native DLL linkage, model loading, true GGUF inference and SSE with an installed model have not been run in the packaging environment. On Windows, use `cargo check --locked -p zipeek-ai-server -p zipeek-app`, `cargo test --locked -p zipeek-ai-server -p zipeek-ai-client`, and `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`. Rebuild the sidecar explicitly with `cargo make desktop-sidecars-rebuild`; the development staging task can reuse stale executables. Then start AI from Settings > Services and test both Local AI and LM Studio in Settings > AI. Test the external model list with GET `/v1/models` and a short translation; verify SSE and model failure recovery.

## Reasoning control request contract (R711 WIP, 2026-12-01)

The realtime `start.request` and the local HTTP `/v1/chat/completions` request accept a `reasoning` string enum: `auto`, `disabled`, or `enabled`. Omitted values default to `auto`. The typed protocol validates values strictly, and the server maps them into `GenerationOptions.reasoning`. The browser's Sentence Translation request currently sends `auto`, preserving existing behavior rather than making exercises fail.

The pinned `llama-cpp-2` interface exposes `LlamaModel::apply_chat_template` but does not expose template keyword arguments such as `enable_thinking`. The local backend therefore rejects explicit `disabled` and `enabled` with an invalid-request error rather than pretending to comply. Model-level reasoning control is still unresolved. The existing reasoning splitter keeps `<think>` output out of final answer text, but does not disable thought token generation or reduce its token budget. No dependency or model change was made.

To test the contract, encode a `ClientFrame::Start` with `RealtimeReasoningMode::Disabled` as a Postcard binary WebSocket frame; the server must return `started` followed by `failed` stating the unsupported capability. With `auto`, the request follows the existing inference path and may emit `reasoning_delta`, `delta`, and `completed`. These checks still require a running Windows server with an installed GGUF.

## Realtime server transport boundary (R711 WIP, 2026-12-01)

`realtime/connection.rs` owns the private `RealtimeConnection(WebSocket)` wrapper. It validates incoming binary Postcard frames with `ClientFrame::parse`, serializes outgoing `ServerFrame` to binary frames, enforces a 15-second send deadline and distinguishes send timeout, transport, encoding and invalid-frame errors. Control ping/pong messages are skipped at this layer; protocol ping receives a typed pong in the session. Invalid binary payloads or incoming text frames cause a WebSocket policy-close (1008) without echoing raw user content in diagnostics. The `recv_frame` loop consumes individual socket messages without accumulating partial state across awaits, allowing use in the session's `tokio::select!` loop.

`realtime/session.rs` retains request ownership, cancellation on drop, worker-event ordering, idle timeout, semaphore acquisition and active-request responses. Existing frontend and inference framing remains unchanged. The runtime and browser acceptance checks remain outstanding.
