# AI, speech and image service crates

Part of the [Crate responsibility register](../crate-responsibilities.md) contract.

## `zipeek-ai-client` — Provider transport

**Owns:** OpenAI-compatible requests, response and SSE decoding, fragmented tool calls, transport configuration and diagnostics.

**Does not own:** Prompt authorship, application tool policy, inference engines.

**Platform and state:** Portable native/WASM client; request and stream state only.

**Public consumer contract and placement:** Compose via AI tools or services; leave workflow decisions in application.

**Manifest-declared workspace dependencies:** `zipeek-local-tls` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-local-tls` (target cfg(not(target_arch = "wasm32")); dependencies; features: native).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-ai-core` — Provider-neutral AI contracts

**Owns:** Generation requests, streamed events, tool call and history models, validation and cancellation contracts.

**Does not own:** HTTP endpoints, provider-specific wire conversion, UI and prompt text.

**Platform and state:** Portable; request-scoped data, no persistent store.

**Public consumer contract and placement:** Define reusable backend interfaces here, not in server or web.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-ai-protocol` — Authored AI wire and semantic contracts

**Owns:** Prompt definitions, schema contracts, sentence analysis/assessment, generated-exercise validation and the serializable language AI failure identity, status and retry policy.

**Does not own:** Transport, inference scheduling, UI or model installation.

**Platform and state:** Portable; immutable specifications and validated values.

**Public consumer contract and placement:** Add authored schema and response validation here.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-exercises` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-ai-server` — Local AI inference runtime

**Owns:** GGUF model loading, completion scheduling, HTTP/SSE and realtime endpoints, restricted origins.

**Does not own:** Learning workflows, lexical editorial decisions, desktop supervision.

**Platform and state:** Native; owns loaded model, inference concurrency and requests.

**Public consumer contract and placement:** Process supervision belongs in native; application tool dispatch in ai-tools.

**Manifest-declared workspace dependencies:** `zipeek-local-tls` (dependencies; features: native); `zipeek-logging` (dependencies); `zipeek-ai-core` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-exercises` (dev-dependencies).

**Exact manifest feature declarations:** `default` = `local-inference`; `local-inference` = `dep:mistralrs`.

**Declared Cargo features:**

- `default`: `local-inference`
- `local-inference`: `dep:mistralrs`

## `zipeek-ai-tools` — Application tool execution

**Owns:** Tool registry, argument schemas, bounded dispatch, multi-step execution and tool result context.

**Does not own:** Provider inference implementation, UI, unconstrained model-driven mutation.

**Platform and state:** Portable where dependencies permit; tool-session state.

**Public consumer contract and placement:** Keep typed tool authorization and dispatch here; external evidence in lexical-sources.

**Manifest-declared workspace dependencies:** `zipeek-ai-client` (dependencies); `zipeek-ai-protocol` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-image-server` — Local image inference service

**Owns:** Backend configuration, inference jobs, image protocol and validated stored image IDs. The executable uses shared [persistent AI diagnostics](../modules/ai-service-logging.md); UUID-correlated job events exclude prompts and generated image content.

**Does not own:** Tauri commands, application image policy, native process supervision.

**Platform and state:** Native; owns image jobs, inference resources and image storage.

**Public consumer contract and placement:** Native client owns service calls; services/web handle application integration.

**Manifest-declared workspace dependencies:** `zipeek-local-tls` (dependencies; features: native); `zipeek-logging` (dependencies).

**Exact manifest feature declarations:** `fixtures` = (empty); `default` = `local-inference`; `local-inference` = `dep:candle-core`, `dep:candle-nn`, `dep:candle-transformers`, `dep:candle-kernels`, `dep:tokenizers`.

**Declared Cargo features:**

- `default`: `local-inference`
- `local-inference`: `dep:candle-core`, `dep:candle-nn`, `dep:candle-transformers`, `dep:candle-kernels`, `dep:tokenizers`

## `zipeek-tts-stt` — Native speech inference runtime

**Owns:** TTS/STT model execution, streaming recognition, audio codecs, descriptive native acoustic measurements and independent bounded CPU analysis admission, speech workers, cache and service endpoints.

**Does not own:** Application pronunciation selection, browser microphone and process supervision.

**Platform and state:** Native; loaded models, speech workers, cache and requests.

**Public consumer contract and placement:** Client protocol belongs to tts-stt-client; native owns sidecar lifecycle.

**Manifest-declared workspace dependencies:** `zipeek-local-tls` (dependencies; features: native); `zipeek-logging` (dependencies); `zipeek-tts-stt-client` (dependencies); `zipeek-local-tls` (dev-dependencies; features: fixtures).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-tts-stt-client` — Speech service wire client

**Owns:** Speech API, descriptive acoustic result/capability contracts and live transcription protocol contracts and transport.

**Does not own:** Model execution, microphone ownership, pronunciation policy.

**Platform and state:** Client library; request/stream protocol state.

**Public consumer contract and placement:** Keep provider-neutral policy in application, local browser operations in browser.

**Manifest-declared workspace dependencies:** `zipeek-local-tls` (dependencies); `zipeek-local-tls` (dev-dependencies; features: fixtures); `zipeek-local-tls` (target cfg(not(target_arch = "wasm32")); dependencies; features: native).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-local-tls` — Verified service TLS and identity

Owns the shared portable managed ServiceHealth and ServiceStatus supervision protocols and native-only authenticated lifecycle control and transactional per-user ownership leases. Native owns OS process identity verification and acquisition policy; each server owns its inference and graceful shutdown implementation.

Owns portable canonical managed endpoint constants and native-only certificate preparation, constrained CA validation, verified client transport and endpoint-scoped Axum TLS listener primitives. Paired LAN trust is separate from the constrained local CA; the native endpoint-bound client uses an explicitly trusted CA and exact IP identity. The separate LAN server CA is constrained to one selected private IPv4 address and issues in-memory IP-SAN leaves; the LAN listener requires that exact socket and private IPv4 peers. Shared lock, server configuration, handshake and client connection primitives do not relax the local listener or client loopback policy. Native owns credential admission and future HTTP routing; TLS owns no inference or pairing workflow. The CLI consumes the shared certificate preparation but owns explicit OS trust operations. Services, Native and native AI/Speech clients consume TLS transport; browser consumers use the canonical endpoints without pulling native TLS dependencies into WASM. Isolated certificate fixtures are feature-gated. See [local service TLS](../local-service-tls.md).

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** `default` = (empty); `fixtures` = `native`; `native` = `dep:axum`, `dep:tokio`, `dep:rustls`, `dep:tokio-rustls`, `dep:rcgen`, `dep:x509-parser`, `dep:time`, `dep:fs2`, `dep:uuid`, `dep:serde_json`, `dep:thiserror`.
