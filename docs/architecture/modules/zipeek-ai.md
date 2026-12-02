# AI prompts and inference boundaries

The former `crates/zipeek-ai/` prompt owner has been extracted to `crates/zipeek-ai-protocol/`. Prompt generation, structured sentence analysis, classification and exercise-output validation remain domain contracts, not HTTP or model-runtime implementation. `zipeek-web` and `zipeek-db-gen` depend on this protocol crate.

`zipeek-ai-client` owns OpenAI-compatible HTTP transport for native and browser clients. It currently works with a configured provider endpoint, including LM Studio. `zipeek-ai-core` now defines transport-neutral chat messages, a generation request with bounded validated options, generation events, shared cancellation, errors, and an asynchronous `GenerationBackend` streaming callback contract. The core interface does not yet replace the client's established public wire types.

`zipeek-ai-server` is a separate native crate with OpenAI-compatible HTTP and binary realtime endpoints. Its `local_model` module implements `GenerationBackend` using mistralrs and the selected local GGUF. Runtime ownership, structured constraints, cancellation and acceptance evidence are maintained in [Local AI server](ai-server.md).

The deterministic E2E AI fixture remains in `zipeek-e2e/src/harness/ai_fixture.rs`. It is independent of both LM Studio and the local model backend and remains the default for reproducible E2E assertions. Server transport tests can supply their own deterministic `GenerationBackend` without loading model weights.
