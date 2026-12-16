# Crate responsibility register

Canonical placement and dependency contract for the workspace members. Read with [architecture overview](architecture.md), [UI architecture](ui-architecture.md) and [coding standards](../engineering/coding-standards/README.md). The root manifest determines membership; the dependency and feature sections below are a manifest snapshot of this WIP, not a Cargo-resolved feature closure or proof that every combination builds.

## Cross-crate rules

- Entry points compose application and infrastructure contracts; lower layers must not depend on web or app. Portable application logic must not import Yew, Tauri or browser globals. Native infrastructure must not import Tauri.
- Database owns SQL and transactions; services owns runtime-dependent execution; application owns use-case policy and portable state transitions. Browser owns browser handles and resource lifecycles. UI owns reusable presentation, not business decisions.
- A manifest dependency is not permission to use unrelated internals. Preserve target boundaries, declared optional dependencies, serialized contracts and pinned external versions. Features are additive; runtime availability and authorization are separate. Keep full defaults unless a distribution change is approved.
- Prefer existing owning crates over new crates, forwarding shims or generic frameworks. Consult this register before changing dependencies or adding capabilities. Update it when ownership or feature declarations change.
- WIP debt is explicit below. Do not confuse intended placement with completed extraction; no compilation, feature-matrix or runtime acceptance has been performed for this checkpoint.

## Contextual visual stimulus ownership (R818 WIP)

- AI Protocol owns the optional contextual sentence response and independent validation; Application owns immutable scene metadata, persisted illustration preferences, seeded admission eligibility and current/next candidate selection.
- Services extends its existing `image-generation` feature with Application's existing `operations` capability for one optional request ticket. No new external dependency or pin. This ticket does not coordinate language, speech or essential image requests or guarantee provider cancellation.
- UI owns `ActivityVisual`, `VisualPlacement`, `AdaptiveStimulus` and backdrop/media presentation. Web owns ephemeral session image publication, concrete service calls and preferences UI. Durable exercise identity and assessment remain Application/Exercises-owned.
- The existing native inference gate and image job coordinator remain authoritative within their current scopes. Cross-service resource arbitration and durable cache/retention are deferred until their owning contracts are reconciled. See [shared exercise foundation](../learning-practice/practice/shared-exercise-foundation.md).

## Approved future AI Tutor placement

[AI Tutor](../learning-practice/ai-tutor/README.md) is deferred. These are prospective ownership constraints, not implemented modules, manifest edges or approval to start coding.

| Owner | Future responsibility |
| --- | --- |
| `zipeek-application` | Independent Tutor lifecycle, shared learning admission, objective planning, typed requests, budgets and fallback; no Yew or concrete storage handles. |
| `zipeek-exercises` | Independently executable registered activities, capability descriptors, configuration, state and assessment. |
| `zipeek-pedagogy` | Eligibility, assistance-aware evidence, sufficient objective evidence; no AI-assigned mastery. |
| `zipeek-ai-protocol`, `zipeek-ai-tools` | Authored response/tool schemas and validation; scoped handler registration and bounded execution. Application owns personal-learning handler policy. |
| `zipeek-ai-core`, `zipeek-ai-client`, `zipeek-ai-server` | Existing provider-neutral, transport and inference boundaries; no learning authority. |
| `zipeek-services`, `zipeek-db` | Capability/generation and repository execution; typed queries and durable transactions respectively. |
| `zipeek-browser`, `zipeek-ui`, `zipeek-web` | Browser resource lifecycles; reusable presentation; full-screen workspace, request-builder and settings composition respectively. |
| `zipeek-core`, `zipeek-data-protocol`, `zipeek-data-compiler`, `zipeek-db-gen` | Preserve canonical identities, curated data authority and generation pipeline; Tutor must not mutate dictionary assets. |

Reuse existing crates. See [roadmap and gaps](../learning-practice/ai-tutor/implementation-roadmap.md); exact dependencies and implementations require a later approved source design.

## `zipeek-ai-client` — Provider transport

**Owns:** OpenAI-compatible requests, response and SSE decoding, fragmented tool calls, transport configuration and diagnostics.

**Does not own:** Prompt authorship, application tool policy, inference engines.

**Platform and state:** Portable native/WASM client; request and stream state only.

**Public consumer contract and placement:** Compose via AI tools or services; leave workflow decisions in application.

**Manifest-declared workspace dependencies:** `zipeek-ai-protocol` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-ai-core` — Provider-neutral AI contracts

**Owns:** Generation requests, streamed events, tool call and history models, validation and cancellation contracts.

**Does not own:** HTTP endpoints, provider-specific wire conversion, UI and prompt text.

**Platform and state:** Portable; request-scoped data, no persistent store.

**Public consumer contract and placement:** Define reusable backend interfaces here, not in server or web.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-ai-protocol` — Authored AI wire and semantic contracts

**Owns:** Prompt definitions, schema contracts, sentence analysis/assessment, generated-exercise validation and the serializable language AI failure identity, status and retry policy.

**Does not own:** Transport, inference scheduling, UI or model installation.

**Platform and state:** Portable; immutable specifications and validated values.

**Public consumer contract and placement:** Add authored schema and response validation here.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-exercises` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-ai-server` — Local AI inference runtime

**Owns:** GGUF model loading, completion scheduling, HTTP/SSE and realtime endpoints, restricted origins.

**Does not own:** Learning workflows, lexical editorial decisions, desktop supervision.

**Platform and state:** Native; owns loaded model, inference concurrency and requests.

**Public consumer contract and placement:** Process supervision belongs in native; application tool dispatch in ai-tools.

**Manifest-declared workspace dependencies:** `zipeek-logging` (dependencies); `zipeek-ai-core` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-exercises` (dev-dependencies).

**Declared Cargo features:**

- `default`: `local-inference`
- `local-inference`: `dep:mistralrs`

## `zipeek-ai-tools` — Application tool execution

**Owns:** Tool registry, argument schemas, bounded dispatch, multi-step execution and tool result context.

**Does not own:** Provider inference implementation, UI, unconstrained model-driven mutation.

**Platform and state:** Portable where dependencies permit; tool-session state.

**Public consumer contract and placement:** Keep typed tool authorization and dispatch here; external evidence in lexical-sources.

**Manifest-declared workspace dependencies:** `zipeek-ai-client` (dependencies); `zipeek-ai-protocol` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-app` — Tauri entry point

**Owns:** Host configuration, command registration and authorization, resolved resource paths, managed host readiness, runtime handle injection, dialogs, windows, desktop release single-instance admission, updates and shutdown decisions.

**Does not own:** Sidecar process ownership, generic download execution, native database workers/FTS/refinement scheduling or browser operations.

**Platform and state:** Native desktop and Android; host resources, readiness and command state, with updater ownership on desktop.

**Public consumer contract and placement:** Compose native services with host-resolved data and staged dictionary/extension paths; keep command permissions, Tauri dialog and updater plugin integration here. Model selection uses the host dialog plugin with validated filesystem paths and remains desktop-only. Android host composition registers the native database and dictionary preparation resources; mobile file-dialog content-URI handling remains pending. The one-time host readiness barrier completes after required managed state registration, independently of database open and sidecar health. Native upkeep and shutdown composition remain candidates for narrower ownership.

**Manifest-declared workspace dependencies:** `zipeek-native` (dependencies; no defaults; features: downloads, sidecars, ai, speech, image, multiplayer, database, refinement); `zipeek-db` (dependencies; features: native); `zipeek-lexical-sources` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## Declarative presentation ownership

Application owns typed lexical display descriptors, profile validation, ordering, visibility and reset transitions in its existing dictionary and preferences capabilities. Services owns `DictionaryEntrySummary::presentation_descriptor()` and existing bounded query execution; no additional SQL or canonical data authority is introduced. The existing product composition declares supported Browse fields and defaults. Web owns global Presentation settings, persistence feedback and the shared `LexicalEntryFields` renderer; `zipeek-ui` supplies generic input and presentation controls. PreferencesStore owns durable user preference writes. Future plugin-contributed renderers must use shared typed registration and never create a shared-to-plugin or inter-plugin dependency. See [presentation architecture](presentation/README.md).

## `zipeek-application` — Portable application use cases

**Owns:** Portable runtime capability policy and validated AI provider/address values; portable onboarding desktop-download eligibility and official release destination; portable scoped-operation admission/publication and ticket lifetime; portable preferences document, defaults, runtime provider resolution, bounded matching tolerance and navigation identities; Practice configuration, setup transitions, portable profiles, preparation and generation admission, snapshots and codec, recovery inventory/admission and session storage sequencing, sessions, scheduling, evidence batches and submission/finalization sequencing, mutation/restoration sequencing, observation reconciliation and journal protocol, generation diagnostics, validated observation records and sentence material selection; speech policy/catalogue, pronunciation request validation, orthographic target verification, descriptive recording notices and median-relative pitch projection, and provider retry/selection; simulation evidence encoding, recording batch sequencing, committed accounting and recording invariants; Statistics activity, recognition, history and summary projections, recognition analysis scheduling and evidence batching, material progress request lifecycle, learning targets; dictionary criteria and filter catalogue policy, recognition workflow; personal backup format and validation, Word Set mutation, selection state, command identities, snapshot conflict resolution and lookup request policy; notification subscriptions, bounded queue, deduplication, operation correlation and severity/lifetime policy.

**Does not own:** Yew, Tauri, browser globals, CSS class selection, router mappings, concrete network/storage resources or committed database transactions.

**Platform and state:** Portable; owns application values, session revision and transition semantics, not durable writes.

**Public consumer contract and placement:** Use the domain modules and explicit capability features. `operations` owns request tickets without Yew or I/O; web closes component scopes and invalidates them on identity changes. Practice owns standalone sentence-generation target/complexity configuration and bounded target selection as well as saved-session configuration. Preserve serialized data contracts. Compose exercise-owned Type configuration and answer policy directly; do not implement exercise grading in Application. Practice evidence submission uses an explicit `EvidenceSubmissionPort`: the caller owns the session lock, current consent lookup, generation fence, concrete commits, snapshot writes and notifications; application owns their ordering and conflict decisions. Simulator recording uses a `RecordingPort` for concrete commits, generation guards, progress and cooperative yield; the simulation engine owns generation and catalogue identities. Notification queues and local subscriptions are portable; web owns presentation timers. `SessionFinalizationPort` extends submission with observation and removal operations; application validates expected progress and completes evidence before removal. `ObservationReconciliationPort` separates consent and durable recording from completed/latest-step selection. Callers retain the repository lock across these workflows. `SessionMutationPort` owns save/progress and restoration sequencing, including conditional consent/time capture and post-save or replay observation reconciliation. `ObservationJournalPort` separates immutable-key identity, size/encoding validation, idempotence/conflict decisions, exact read-back and stable-inbox verification from concrete storage. `sentence_vocabulary` and `prepare_saved_translation` own deterministic selection and validated local translation preparation over the existing protocol and database record types. Browser storage and AI execution stay outside these portable workflows. `SessionLaunchRequest`, `SessionReplayRequest` and `SessionRequirements` own launch admission/configuration construction, completed replay preparation and capability aggregation; construction-only associated methods on `PracticeExerciseOptions`, `ExerciseConfiguration` and `PracticeSession` own their validation and configuration responsibilities. `ExerciseConfiguration` resolves admitted dictionary parameter records to existing compiled settings and shares the stored-session validation contract; runtime catalogue cutover remains pending. `LearningPreferences` owns captured recognition/evidence policy application before storage. Saved-sentence launch eligibility and acquired-word filtering are also portable; browser service checks and resource acquisition remain adapters. `SessionInventoryPort` and `SessionStoragePort` provide portable inventory and create/save/remove/discard/invalid-record cleanup sequencing. The web adapter retains complete browser key capture, storage generation checks, repository locking, concrete reads/writes/removal and notifications. Setup, progress reset and update installation consume the inventory’s shared policy predicates; installation permits valid unfinished Practice sessions, but rejects invalid records or completed records awaiting cleanup. `PronunciationRequest`, `PronunciationPlan` and `PronunciationRetry` own validated request data, ordered eligible providers and cooldown state; the host supplies availability and monotonic time and executes media preparation/playback. Explicit discard reconciles the completed observation prefix before evidence submission even for unfinished sessions, retaining the snapshot if repair fails. Rolling journal compaction and cross-store atomicity remain unresolved.

**Manifest-declared workspace dependencies:** `zipeek-db` (dependencies; optional; no defaults); `zipeek-ai-protocol` (dependencies; optional); `zipeek-pedagogy` (dependencies; optional); `zipeek-core` (dependencies; optional); `zipeek-exercises` (dependencies; optional); `zipeek-simulator` (dependencies; optional; no defaults).

**Declared Cargo features:**

- `default`: `dictionary`, `operations`, `preferences`, `speech`, `simulation`, `practice`, `statistics`, `personal-data`, `notifications`
- `dictionary`: `dep:zipeek-core`
- `operations`: no additional dependencies
- `preferences`: `speech`, `dep:zipeek-exercises`, `dep:zipeek-pedagogy`, `dep:serde_json`
- `speech`: `dep:zipeek-core`
- `simulation`: `dep:zipeek-simulator`, `zipeek-simulator/resolved-catalogue`, `dep:zipeek-pedagogy`, `dep:zipeek-db`, `dep:chrono`, `dep:thiserror`
- `practice`: `preferences`, `dep:zipeek-pedagogy`, `dep:zipeek-core`, `dep:zipeek-exercises`, `dep:zipeek-db`, `dep:zipeek-ai-protocol`, `dep:thiserror`, `dep:serde_json`, `dep:chrono`, `dep:uuid`
- `statistics`: `dep:zipeek-core`, `dep:zipeek-db`, `dep:zipeek-pedagogy`, `dep:chrono`, `dep:thiserror`
- `personal-data`: `dep:zipeek-core`, `dep:zipeek-db`, `dep:serde_json`, `dep:thiserror`
- `notifications`: `dep:zipeek-db`


## `zipeek-assets` — Source asset preparation

**Owns:** Source acquisition, verification, Git source objects, audio/stroke/decomposition preparation and input policy.

**Does not own:** DuckDB generation, browser asset playback, learning state.

**Platform and state:** Native build/tooling; source files and reproducible prepared assets.

**Public consumer contract and placement:** Do not modify generated assets manually; generator consumes validated results.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-browser` — Browser platform capabilities

**Owns:** DOM, document scrolling, clipboard, events, file selection and exports, HTTP/static assets, audio, speech recognition, local speech, media queries, worker client, graphics, monotonic and learning-time capture, cooperative yield, JS interop/reflection, OPFS and Web Locks, storage-generation guards, shared key inventories and best-effort local-key rollback, scoped object URLs, cancellable animation-frame queues, text broadcast channels, shared microphone track teardown, scoped element resize observation, audio playback listener guards and browser speech-synthesis utterance ownership.

**Does not own:** Learning policy, application route/reset decisions, storage category or journal consent policy, notification policy, SQL and native process control.

**Platform and state:** WASM platform infrastructure; owns browser handles, resource cleanup, scoped URL lifetimes and low-level storage operations.

**Public consumer contract and placement:** Use storage/interop, storage-generation, learning-clock, animation-frame, events and object-url capabilities where applicable. `Scroller` owns document and window handles for top and element-ID scrolling; consumers decide when to scroll. `FrameQueue` coalesces pending frames and releases its slot before callbacks; consumers own their rendering and cancellation decisions. `TextBroadcast` owns the channel and message listener, including a reply-capable sender and explicit listener disconnection before a final message. Learning-change and active-tab channels use it; application echo suppression, heartbeat timing, peer expiry and warning presentation remain outside the browser crate. `ElementResizeObserver` owns its native observer and callback; dropping it disconnects observation before releasing the callback. Callers own geometry comparison, redraw scheduling and any feature-specific fallback or error presentation. `BrowserSynthesis` owns the utterance, voice selection and native event handlers, returning a typed one-shot outcome. Matching resource identity prevents obsolete terminal events from removing a replacement utterance; cancellation detaches handlers before clearing the browser queue. Application playback tickets, fallback and notifications remain with the speech adapter. Recorder-owned URLs are scoped resources. Key inventories are not atomic snapshots and rollback is best effort; callers retain domain locking, validation and durable transaction order. Prepared speech owns immutable Blob data rather than transferred URLs. Ordinary and local playback share a scoped media owner; `SpeechPlayback` restricts status, seek and stop to its generation. Browser microphone failures and owner drop release capture resources, and obsolete permission/resume/deadline work is fenced. Remaining capture state consolidation, export URL lifetime and other browser observers are follow-ups; the Courses map, ambient Hanzi and Write Hanzi share element resize ownership.

**Manifest-declared workspace dependencies:** `zipeek-tts-stt-client` (dependencies; optional); `zipeek-pedagogy` (dependencies; optional).

**Declared Cargo features:**

- `default`: `document`, `http`, `static-assets`, `world-artwork`, `audio`, `microphone`, `local-speech`, `speech-recognition`, `speech-synthesis`, `pedagogy-worker`, `events`, `files`, `time`, `graphics`, `ai-configuration`, `websocket`, `clipboard`, `motion`, `speech-wav`, `storage`, `storage-generation`, `learning-clock`, `animation-frame`, `element-resize`
- `release-e2e`: No additional feature edges.
- `document`: `web-sys/DomTokenList`, `web-sys/DomStringMap`, `web-sys/CssStyleDeclaration`
- `http`: `web-sys/RequestInit`, `web-sys/RequestMode`, `web-sys/RequestCache`, `web-sys/RequestCredentials`, `web-sys/Response`, `web-sys/ResponseInit`, `web-sys/ReadableStream`, `web-sys/ReadableStreamDefaultReader`, `web-sys/Headers`, `web-sys/AbortSignal`, `web-sys/AbortController`
- `static-assets`: `document`, `http`
- `world-artwork`: `static-assets`
- `audio`: `object-url`, `web-sys/Blob`, `web-sys/HtmlAudioElement`, `web-sys/HtmlMediaElement`, `web-sys/AudioBuffer`, `web-sys/AudioContext`, `web-sys/BaseAudioContext`, `web-sys/AbortSignal`, `web-sys/AbortController`
- `microphone`: `audio`, `web-sys/BlobPropertyBag`, `web-sys/MediaDevices`, `web-sys/MediaStream`, `web-sys/MediaStreamConstraints`, `web-sys/MediaStreamTrack`, `web-sys/MediaRecorder`, `web-sys/RecordingState`, `web-sys/BlobEvent`, `web-sys/AudioNode`, `web-sys/AnalyserNode`, `web-sys/MediaStreamAudioSourceNode`, `web-sys/AudioDestinationNode`
- `local-speech`: `microphone`, `http`, `websocket`, `dep:postcard`, `dep:zipeek-tts-stt-client`, `web-sys/BlobPropertyBag`, `web-sys/AudioWorklet`, `web-sys/AudioWorkletNode`, `web-sys/Worklet`, `web-sys/MessagePort`, `web-sys/GainNode`, `web-sys/AudioParam`, `speech-wav`
- `speech-synthesis`: `web-sys/SpeechSynthesis`, `web-sys/SpeechSynthesisUtterance`, `web-sys/SpeechSynthesisVoice`
- `speech-recognition`: `dep:log`, `dep:thiserror`, `web-sys/DomException`, `web-sys/SpeechRecognition`, `web-sys/SpeechRecognitionAlternative`, `web-sys/SpeechRecognitionError`, `web-sys/SpeechRecognitionErrorCode`, `web-sys/SpeechRecognitionEvent`, `web-sys/SpeechRecognitionResult`, `web-sys/SpeechRecognitionResultList`
- `pedagogy-worker`: `object-url`, `web-sys/BlobPropertyBag`, `dep:zipeek-pedagogy`, `web-sys/Worker`, `web-sys/WorkerOptions`, `web-sys/WorkerType`, `web-sys/MessageEvent`
- `events`: `dep:gloo`, `web-sys/ErrorEvent`, `web-sys/StorageEvent`, `web-sys/Storage`, `web-sys/PromiseRejectionEvent`, `web-sys/BroadcastChannel`, `web-sys/MessageEvent`
- `files`: `dep:gloo`, `dep:log`, `dep:thiserror`, `web-sys/HtmlAnchorElement`, `web-sys/Blob`, `web-sys/File`, `web-sys/FileList`
- `time`: `web-sys/Performance`, `dep:gloo`
- `animation-frame`: `dep:gloo`
- `element-resize`: `events`, `web-sys/ResizeObserver`
- `graphics`: `document`, `web-sys/HtmlImageElement`, `web-sys/HtmlCanvasElement`, `web-sys/CanvasRenderingContext2d`, `web-sys/DomRect`, `web-sys/PointerEvent`, `web-sys/MouseEvent`, `web-sys/File`, `web-sys/FileList`, `web-sys/DragEvent`, `web-sys/DataTransfer`, `web-sys/MutationObserver`, `web-sys/MutationObserverInit`, `web-sys/Blob`, `web-sys/ClipboardEvent`, `web-sys/MediaQueryList`
- `ai-configuration`: `web-sys/Storage`
- `websocket`: `web-sys/WebSocket`, `web-sys/BinaryType`, `web-sys/MessageEvent`
- `clipboard`: `web-sys/Clipboard`, `web-sys/ClipboardEvent`
- `motion`: `web-sys/MediaQueryList`
- `speech-wav`: No additional feature edges.
- `interop`: `dep:thiserror`
- `storage`: `interop`, `web-sys/StorageManager`, `web-sys/FileSystemDirectoryHandle`, `web-sys/FileSystemFileHandle`, `web-sys/FileSystemHandle`, `web-sys/FileSystemHandleKind`, `web-sys/FileSystemGetFileOptions`, `web-sys/FileSystemRemoveOptions`, `web-sys/FileSystemWritableFileStream`, `web-sys/WritableStream`, `web-sys/StorageEstimate`, `web-sys/DomException`, `web-sys/File`
- `object-url`: `web-sys/Blob`, `web-sys/Url`
- `storage-generation`: `storage`, `dep:uuid`
- `learning-clock`: `dep:chrono`, `dep:thiserror`, `dep:zipeek-pedagogy`


## `zipeek-cli` — Developer and release tooling

**Owns:** Command orchestration for source archives, docs, database generation/publication, native and web builds, assets and integrity. Explicit developer acquisition of external dictionary inputs belongs to `resources/dictionary.rs`; compiler metadata retains lexical snapshot identity, and the optional lexical evidence service owns Kaikki indexing and lookup.

**Does not own:** Application runtime, native DuckDB linkage, duplicate generator implementations.

**Platform and state:** Native executable; owns invocation and archive/build coordination.

**Public consumer contract and placement:** Keep tool-specific operations in owning libraries and call them here.

**Manifest-declared workspace dependencies:** `zipeek-logging` (dependencies); `zipeek-geo-assets` (dependencies); `zipeek-assets` (dependencies); `zipeek-core` (dependencies); `zipeek-docs` (dependencies); `zipeek-native` (dependencies; refinement capability only); `zipeek-db` (dependencies; native capability).

Headless dictionary refinement owns CLI admission, explicit source selection, detached dry-run copies and report presentation. Native owns the shared stage-aware scheduler, run-local capability failure accounting, evidence and provider orchestration; DB owns the normalized operational capability/target registry, typed stable job keys, capability-scoped transactional claims, queue/history projections and mutation validation. The native scheduler and frontend use the existing typed capability codes, not numeric storage IDs. The compiler retains detached editorial checkpoint ownership; canonical enrichment validation belongs to the appropriate protocol contracts. Release CLI builds retain the development-only refinement restriction.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-core` — Foundational domain vocabulary

**Owns:** Lexical identities, Chinese language/material types, validated sentences, practice variants, deterministic randomness and round primitives.

**Does not own:** Yew, networking, persistence, desktop lifecycle, application workflows.

**Platform and state:** Portable; values and pure algorithms.

**Public consumer contract and placement:** New foundational types should be shared here only when domain semantics justify it.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-data-compiler` — Lexical compilation and enrichment

**Owns:** Strict JSONL, source coverage, editorial validation, difficulty/classification and refinement generation, detached visual inference and checkpoints, Protobuf export.

**Does not own:** Learner data, database runtime, source acquisition transport internals.

**Platform and state:** Native tooling; owns curated intermediate data and compilation outputs.

**Public consumer contract and placement:** Refactor lexical refinement into explicit retrieval, decode, normalization and validation stages.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-logging` (dependencies); `zipeek-data-protocol` (dependencies); `zipeek-ai-tools` (dependencies); `zipeek-ai-client` (dependencies); `zipeek-ai-protocol` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-data-protocol` — Canonical lexical interchange

**Owns:** Lexical wire types, identity, coverage, difficulty, reusable visual contracts, visual proposal admission and deterministic discovery, validation, Protobuf/Prost codec.

**Does not own:** Database schema, AI workflows, application presentation.

**Platform and state:** Portable; validated interchange values.

**Public consumer contract and placement:** Version and validate interchange contracts here; avoid duplicated DTOs.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-db` — Database and persistence contracts

**Owns:** SQL, schema-facing row contracts, evidence queries, personal database, native/WASM backend execution, database transaction and connection invariants, normalized visual storage, shared visual reads and native transactional proposal admission; physical Practice catalogue schema, named role and variant relationships, typed configuration projections and relational parameter/default/preset resolution, and shared typed native/WASM reads; canonical learning-target and collection type registries, shared collection membership and recognition-domain projections.

**Does not own:** Generic browser OPFS, Web Locks and JS interop, Yew, service transport, UI models or learning workflow policy.

**Platform and state:** Native and WASM backend features; database connections and transactions consume platform capabilities without taking their ownership.

**Public consumer contract and placement:** Use the target-specific browser storage capability for WASM OPFS and Web Locks; keep DuckDB-specific memory-trap classification, SQL, statement/transaction lifecycle and durable validation here. Native `DatabaseSession` owns parser-backed SQL resource execution and shared parameterized bulk statement execution; callers supply domain SQL and parameters.

**Manifest-declared workspace dependencies:** `zipeek-plugin-core` (dependencies); `zipeek-data-protocol` (dependencies); `zipeek-core` (dependencies); `zipeek-pedagogy` (dependencies); `zipeek-browser` (cfg(target_arch = "wasm32") / dependencies; optional; no defaults; features: storage).

**Declared Cargo features:**

- `default`: No additional feature edges.
- `native`: `dep:duckdb-neo`
- `wasm`: `dep:arrow-array`, `dep:arrow-schema`, `dep:arrow-ipc`, `dep:wasm-bindgen`, `dep:wasm-bindgen-futures`, `dep:js-sys`, `dep:serde-wasm-bindgen`, `dep:web-sys`, `dep:zipeek-browser`

## `zipeek-db-gen` — Read-only dictionary artifact generation

**Owns:** Schema creation, lexical/reference and visual dataset import, stroke/decomposition projections, checksums, artifact manifests and dependency-ordered visual and Practice catalogue snapshot preservation, including the seed and its structural completeness checks; canonical learning-target registration and deterministic collection membership imports and snapshots.

**Does not own:** Personal learning data, app runtime, curation decisions.

**Platform and state:** Native generator; owns generation transactions and artifact output.

**Public consumer contract and placement:** Keep generator deterministic; source and lexical policy belongs to assets/compiler/protocol. Generator repositories own insertion intent, data ordering and batch sizing, including graphic-unit registration in `GraphicRepository`; use the native database session for shared execution. Artifact snapshots preserve exact successful metadata inventories, including a legitimate empty lexical index inventory.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-db` (dependencies; features: native); `zipeek-data-protocol` (dependencies); `zipeek-assets` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-docs` — Documentation parsing and search

**Owns:** Markdown and link handling, search/index data contracts, document catalogue metadata, grouping, search ranking and reading neighbours.

**Does not own:** Page rendering, network retrieval, agent policy execution.

**Platform and state:** Portable; parsed documents and search values.

**Public consumer contract and placement:** Services retrieves documents, web renders; regenerate index through tooling.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-e2e` — End-to-end acceptance harness

**Owns:** Managed browsers, fixtures, journeys, page objects, learner scenarios and the Appium Android device harness. Shared DOM operations belong at the test harness boundary; native contexts, selected-device ADB commands and Android evidence remain Android-owned.

**Does not own:** Production behavior, frontend inline unit tests, generated production data.

**Platform and state:** Native test tooling; owns isolated fixture/browser lifecycle.

**Public consumer contract and placement:** Keep acceptance and selectors aligned with actual behavior.

**Manifest-declared workspace dependencies:** `zipeek-image-server` (dependencies; no defaults); `zipeek-static-server` (dependencies); `zipeek-ai-server` (dependencies; no defaults); `zipeek-ai-core` (dependencies); `zipeek-tts-stt` (dependencies; optional); `zipeek-pedagogy` (dependencies).

**Declared Cargo features:**

- `default`: No additional feature edges.
- `native-service-contracts`: `dep:zipeek-tts-stt`

## `zipeek-exercises` — Exercise domain and planning

**Owns:** Current authoritative typed exercise catalogue (pending validated database catalogue cutover), executable activity contracts, descriptive interaction classifications and capabilities, material planning, session/queue algorithms, generation, assessment and exercise-specific runtime rules. Owns typed vocabulary configuration, answer policy and deterministic grading, and local quiz interaction transitions, pair routing, readiness, scoring and per-item assessment evidence. Owns vocabulary exercise configurations, prepared rounds, vocabulary eligibility and distinctness, Character Builder bank/placement and retry transitions, Word Mosaics deterministic tile generation and matching, Type answer transitions and shared vocabulary-round assessment, Sentence Builder/Listening Choice/translation configuration, translation direction policy, and Sentence Builder/Transformation completed assessment construction. Also owns the portable Character Hunt, Cloud Match and Province Quest activity-controller transitions beside their existing game engines.

**Does not own:** Yew shell, persistent session storage, service calls and navigation.

**Platform and state:** Portable domain; exercise runtime state and deterministic random streams.

**Public consumer contract and placement:** Use `local_quiz::needs_waveform` for the selected Matching formats' waveform requirement; Application aggregates it with existing material capability plans. Use `typed_vocabulary` and `answer_policy` for Type exercise configuration/assessment and `local_quiz` for matching and multiple-choice transitions and evidence. Use `character_builder`, `word_mosaics`, `typed_vocabulary` and `vocabulary_round` for their portable options, preparation, transitions and evidence; consumers import these interfaces directly. Application composes these types in persisted Practice settings without defining copies; web owns repository access, reducer adapters, drag/keyboard input, timers and diagnostic selectors. The exercise crate consumes the portable assessment contract from Pedagogy; the web crate owns its Yew reducer adapter, timers and presentation, and Application owns the enclosing session. `authored` owns the existing serialized authored options, Fill Blank/Audio Dictation interaction and strict grading; `spot_mistake` owns interaction and assessment; `ai_narrative` owns conversation transitions and story answer comparison. These contracts do not require a Practice session or Yew. `sentence_builder`, `listening_choice` and `translation` also own their existing configuration types; Application composes the same serialized fields. Sentence Builder and Transformation construct completed assessments in their domain state, with web forwarding the result. No new assistance evidence or scoring rule is implied. Character Hunt, Cloud Match and Province Quest expose their existing action/state contracts from their domain roots; runtime transitions own hint/feedback revisions, round advancement, pause/tick and load-request guards as appropriate. Web owns the thin Yew reducer adapters, seed acquisition, map fetching, DOM, scheduling and recording integration. These game-like exercise engines remain in their existing Exercises domains; do not duplicate them in Games. Continue cohesive engine/eligibility/scoring decomposition.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-pedagogy` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-games` — Reusable game features

**Owns:** Game engines, game Yew surfaces, semantic icon catalogue and injected application interfaces.

**Does not own:** Application routing, direct service discovery, personal database ownership.

**Platform and state:** Domain and UI mixture; game-local state, not durable app records.

**Public consumer contract and placement:** Retain injected adapters; separate engine and presentation within game families. Icon Pairs state transitions and scoring no longer import Yew; its private state adapter alone implements Reducible and delegates to the portable transition method. Existing tests target that method without changing assertions. The crate still includes presentation dependencies; this is not a claim of a domain-only Cargo feature.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-ui` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-geo-assets` — Geographical artifact preparation

**Owns:** Geographic source retrieval, geometry, matching, catalogue and build outputs.

**Does not own:** Courses UI, learner acquisition policy, runtime camera handling.

**Platform and state:** Native tooling; owns geographic input/output preparation.

**Public consumer contract and placement:** Courses consumes accepted artwork/inventory; do not regenerate incidentally.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-plugin-core` — Portable plugin registration and exercise gate

Owns portable plugin descriptors, validated stable plugin codes, duplicate-registration rejection and typed exercise plugin availability. Dependency-free. Does not own component renderers, dataset coverage, service availability, navigation preferences or executable exercise admission. `zipeek-db` projects persisted plugin codes and delegates the plugin-only availability gate to this crate. The executable composition supplies plugins; the frontend registry consumes these portable contracts. Plugins never depend on other plugins, and shared crates never import plugins; see [plugin architecture](plugins/README.md).

## `zipeek-plugin-web` — Typed frontend plugin contributions

Owns Yew render functions, exact route and alias declarations, drawer contributions, workspace layout and route provider metadata, lexical-entry action contributions, atomic registration validation, typed product composition, versioned exercise renderer contracts and optional WASM typed service contexts, shared context-bound presentation/playback controls and Practice presentation. Does not own the router, drawer preferences, service provider lifetimes, storage, SQL, exercise dispatcher or concrete plugins. The registration-only profile depends on `zipeek-plugin-core`, Yew and the existing icon library. Optional WASM dependencies are `zipeek-ai-protocol`, `zipeek-application` (no defaults), `zipeek-browser` (no defaults), `zipeek-core`, `zipeek-db` (wasm), `zipeek-exercises`, `zipeek-pedagogy` and `zipeek-services` (no defaults), with existing `log`, `uuid` (v7, js), `web-sys`, `wasm-bindgen-futures` and `zipeek-ui` dependencies. No dependency on the shell or concrete plugins.

**Declared Cargo features:** `ai-context` (Services ai-execution, protocol and logging); `appearance-context` (appearance values, callbacks and hooks, no extra dependencies); `browser-context` (Browser static-assets and DOM bindings); `dictionary-context` (Services dictionary, UUID scope); `hanzi-context` (dictionary-context and Services hanzi); `preferences-context` (Services preferences); `word-set-context` (Application personal-data, Core, DB wasm, Services word-sets). Additional features: `notifications-context` (Application notifications), `speech-context` (Services speech), `presentation` (browser and notification contexts, clipboard and UI), `speech-controls` (speech and notification contexts, browser audio and UI). `product-composition` enables Application dictionary and preferences for the executable configuration contract. `practice` enables dictionary and preferences contexts, typed exercise renderer requests, Practice repository access, shared feedback, instructions, review, exercise surface and typography, using Application and Services practice, Exercises, Pedagogy and UI. None is a default feature. See [service access](plugins/service-access.md) for consumer and provider contracts and [registration](plugins/registration.md) for the registry. Executable composition supplies registered navigation, route rendering, titles, workspace padding and lexical-entry actions; the Studio plugin consumes the typed contracts. Product omission acceptance, generalized data coverage and full runtime catalogue/session admission remain pending.

## `zipeek-plugin-hanzi` — Hanzi feature plugin

**Owns:** Studio mode selection, vocabulary workflows, writing target selection, offline/AI recognition orchestration, route/query identities, route/drawer contributions, Write Hanzi and Build Hanzi renderer contributions and local exercise workflows.

**Does not own:** Generic handwriting policy, shared selected-character writing or stroke preview, providers, dictionary storage, product registration or other plugins. Practice scheduling, persistence and evidence admission remain host-owned; full runtime catalogue admission and restore checks remain P18–P19 work.

**Platform and state:** WASM-only Yew feature modules; transient page/workflow state. Shared context instances are created and disposed by the host.

**Public consumer contract and placement:** `HANZI_PLUGIN` is the typed contribution optionally selected by the Mandarin executable composition. No other crate may import concrete Studio components. See [plugin boundaries](plugins/dependency-boundaries.md).

**Manifest-declared workspace dependencies:** WASM target: `zipeek-application` (no defaults; dictionary, practice), `zipeek-browser` (no defaults; graphics), `zipeek-core`, `zipeek-db` (wasm), `zipeek-exercises`, `zipeek-hanzi-writing`, `zipeek-hanzi-writing-web`, `zipeek-pedagogy`, `zipeek-plugin-core`, `zipeek-plugin-web` (ai-context, browser-context, dictionary-context, hanzi-context, practice, presentation, speech-controls, word-set-context), `zipeek-services` (no defaults; hanzi, practice), `zipeek-ui`. Existing Yew, Router, icons, Gloo, logging, Serde and WASM bindings are reused.

**Declared Cargo features:** None.

## `zipeek-handwriting` — Portable handwriting engine

**Owns:** Geometry, ink capture, comparison, elastic matching, sequential writing sessions, policy-configured ordered-stroke recognition and logical animation phases.

**Does not own:** Script policy, reference dataset conversion, DOM, rendering, database or routes.

**Platform and state:** Portable; dependency-free deterministic calculations and session state. Existing sequential matching rules are unchanged and do not establish suitability for other scripts.

**Public consumer contract and placement:** Consumers use exported geometry, capture, matcher and session types directly. Han-specific workflows depend on this engine, not vice versa.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:** None.

## `zipeek-hanzi-writing` — Han-specific handwriting and activity

**Owns:** Han character detection, Hanzi Writer reference conversion, Han recognition policy and messages, guided practice state, validated study construction and assistance.

**Does not own:** Generic geometry and matching, canvas lifecycle, DOM pointer events, database or route policy.

**Platform and state:** Portable; depends on `zipeek-handwriting` for stroke/session values and calculations.

**Public consumer contract and placement:** The handwriting `practice` domain accepts host-selected character indices, reference data, assistance thresholds, pointer samples and epoch-tagged animation completions. Browser/web retain input/graphics resources, reference fetching, animation scheduling, target presentation and evidence dispatch. Application owns the existing serialized assistance preference; Pedagogy remains authoritative for handwriting evidence.

**Manifest-declared workspace dependencies:** `zipeek-handwriting` (dependencies).

**Declared Cargo features:** None.

## `zipeek-hanzi-writing-web` — Reusable Han writing frontend

**Owns:** Selected-character workspace, reference request lifecycle, local assessment evidence construction/callbacks, dictionary stroke preview loading and playback, canvas coordinates, pointer capture and backing-store repaint, Yew adapter of the Han activity reducer, writing board and direction overlay, stroke replay, animation durations, completion scheduling policy and cancellable timers, geometry-aware canvas resize observation and disposal, writing view-state derivation and typed command callbacks, writing controls, progress and feedback views.

**Does not own:** Shell, navigation, vocabulary/target selection, repository SQL, complete feature orchestration or durable assessment evidence admission.

**Platform and state:** Yew/browser presentation driven by explicit properties and callbacks. The host includes the existing Hanzi stylesheet and Tailwind source scan. Existing application preference and practice configuration types are reused; the practice feature currently includes broader application contracts.

**Public consumer contract and placement:** Studio and the Write Hanzi renderer import `HanziWriting`; dictionary details import `HanziStrokePreview`. No dependency on `zipeek-web` or a concrete plugin. See [shared handwriting frontend](plugins/handwriting-frontend.md).

**Manifest-declared workspace dependencies:** `zipeek-application` (no defaults; practice); `zipeek-browser` (no defaults; element-resize, motion); `zipeek-handwriting`; `zipeek-hanzi-writing`; `zipeek-ui`. WASM target: `zipeek-pedagogy`, `zipeek-services` (no defaults; hanzi), `zipeek-plugin-web` (appearance-context, browser-context, hanzi-context, preferences-context). Uses the existing workspace Gloo pin, logging and WASM futures for scoped listeners, cancellable timers and reference requests.

**Declared Cargo features:** None.

## `zipeek-image-server` — Local image inference service

**Owns:** Backend configuration, inference jobs, image protocol and validated stored image IDs.

**Does not own:** Tauri commands, application image policy, native process supervision.

**Platform and state:** Native; owns image jobs, inference resources and image storage.

**Public consumer contract and placement:** Native client owns service calls; services/web handle application integration.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

- `default`: `local-inference`
- `local-inference`: `dep:candle-core`, `dep:candle-nn`, `dep:candle-transformers`, `dep:candle-kernels`, `dep:tokenizers`

## `zipeek-lexical-sources` — Read-only external lexical evidence

**Owns:** Taiwan Mandarin and Shufa typed retrieval and settings, Kaikki indexing, provider projections and evidence adapters.

**Does not own:** Authoritative dictionary mutation, editorial decisions, UI.

**Platform and state:** Native; source caches and indexes, not learner state.

**Public consumer contract and placement:** Compiler and AI tools consume evidence without bypassing validation.

**Manifest-declared workspace dependencies:** `zipeek-ai-client` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-ai-tools` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-logging` — Executable tracing infrastructure

**Owns:** Filter configuration, terminal/file sinks, rotation and exclusive per-run writer lifecycle.

**Does not own:** Domain policy, application event interpretation, secret exposure.

**Platform and state:** Native; owns tracing writer guard and log files.

**Public consumer contract and placement:** Executables install tracing; libraries emit diagnostics without configuring global sinks.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-native` — Non-Tauri native infrastructure

**Owns:** Downloads, model catalogue/install, sidecar registry, platform process containment, process ownership/recovery, health, native AI/speech/image clients, bounded HTTP framing, optional paired LAN client transport and gateway device credential admission, multiplayer, native database worker, FTS/resource configuration and debug lexical-source/refinement scheduling.

**Does not own:** Tauri handles, command authorization, web state, learning policy or UI.

**Platform and state:** Native only; owns child processes, provider state, transfer resources, multiplayer connections, database worker and refinement scheduler.

**Public consumer contract and placement:** Host supplies resolved paths and runtime handle; `database`, `refinement`, `remote-ai` and `lan-gateway` are explicit capabilities. The remote transport feature selects TLS infrastructure without local inference engines or managed processes; host activation and persistent paired credentials are not yet implemented. The independent gateway capability selects existing TLS, randomness, hashing and error dependencies for an in-memory per-device bearer credential registry; it does not start an HTTP server or enable local inference. Preserve native development asset fallback and debug-only refinement. Keep Tauri command and updater-plugin policy in app. The native database worker owns candidate validation and publishes connection state only after complete open/metadata validation. Native downloads and image client consume the AI model-resolution and image protocol libraries without activating their default local-inference capabilities. The standalone inference binaries retain their existing CUDA-enabled defaults; do not unify them into host-only build commands.

**Manifest-declared workspace dependencies:** `zipeek-ai-server` (cfg(not(target_arch = "wasm32")) / dependencies; optional; no defaults); `zipeek-image-server` (cfg(not(target_arch = "wasm32")) / dependencies; optional; no defaults); `zipeek-db` (cfg(not(target_arch = "wasm32")) / dependencies; optional; features: native); `zipeek-ai-client` (cfg(not(target_arch = "wasm32")) / dependencies; optional); `zipeek-ai-protocol` (cfg(not(target_arch = "wasm32")) / dependencies; optional); `zipeek-ai-tools` (cfg(not(target_arch = "wasm32")) / dependencies; optional); `zipeek-lexical-sources` (cfg(not(target_arch = "wasm32")) / dependencies; optional).

**Declared Cargo features:**

- `default`: `downloads`, `sidecars`, `ai`, `speech`, `image`, `multiplayer`, `database`, `refinement`
- `database`: `dep:zipeek-db`, `dep:serde`, `dep:serde_json`, `dep:tokio`
- `remote-ai`: `dep:zipeek-local-tls`
- `lan-gateway`: `dep:zipeek-local-tls`, `dep:rand`, `dep:sha2`, `dep:thiserror`
- `refinement`: `database`, `ai`, `dep:zipeek-ai-client`, `dep:zipeek-ai-tools`, `dep:zipeek-lexical-sources`
- `sidecars`: `downloads`, `dep:serde`, `dep:serde_json`, `dep:tokio`, `dep:process-wrap`
- `ai`: `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`, `dep:zipeek-ai-protocol`
- `speech`: `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`
- `image`: `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`, `dep:zipeek-image-server`
- `multiplayer`: `dep:serde`, `dep:serde_json`, `dep:tokio`, `dep:iroh`, `dep:mdns-sd`, `dep:rand`
- `downloads`: `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:reqwest`, `dep:sha2`, `dep:fs2`, `dep:tokio`, `dep:zipeek-ai-server`

## `zipeek-pedagogy` — Learning and recognition domain

**Owns:** Calendar, clocks, observations, learning journal, evidence, recognition, knowledge and worker wire.

**Does not own:** UI notification scheduling, DB connections, browser worker management.

**Platform and state:** Portable; learning values and algorithms, not durable database writes.

**Public consumer contract and placement:** Application composes learning workflows; database owns commit integrity.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-pedagogy-worker` — Independent recognition worker entry point

**Owns:** WASM worker initialization, runtime and typed request/response handling.

**Does not own:** Database access, authoritative writes, UI or browser worker ownership.

**Platform and state:** WASM worker; worker-local computation state.

**Public consumer contract and placement:** Browser owns client lifecycle; pedagogy owns algorithms and wire.

**Manifest-declared workspace dependencies:** `zipeek-pedagogy` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-services` — Runtime-dependent service adapters

**Owns:** Native host bridge and host platform identification, preference storage and Word Set repository execution (including locking, transfer and revision notification), typed repository execution, shared dictionary readiness handle, guided stroke-study retrieval and offline stroke recognition adapter, dictionary query service, scoped request generation and cancellation guards, and Spotlight retrieval, AI completion/translation/provider execution, browser Practice profile storage, learning history and evidence lookups, Simulator catalogue loading, documents, image/audio retrieval, health, database and maintenance adapters, speech playback/recognition execution and provider selection using the shared preference store.

**Does not own:** Yew, native process ownership, pure application rules, duplicate SQL.

**Platform and state:** Browser/native bridge with explicit desktop and Android identities; service handles and request/cache state, database owns transactions.

**Public consumer contract and placement:** Consume browser storage capability directly; base database and desktop bridge remain mandatory. Image generation exposes `ImageGenerationError` for endpoint, availability, native bridge, transport, payload, response, HTTP rejection, failed job and timeout outcomes; transport sources are retained until presentation. The asynchronous service factory awaits native host readiness before creating adapters; browser detection performs no load IPC. Native database selection and desktop-only adapters use separate runtime capability predicates. The application provider model is portable configuration policy, not proof of connection readiness. Independent bridge and database feature profiles are outstanding.

**Manifest-declared workspace dependencies:** `zipeek-ai-client` (dependencies; optional); `zipeek-local-tls` (dependencies); `zipeek-simulator` (dependencies; optional; no defaults); `zipeek-ai-protocol` (dependencies); `zipeek-handwriting` (dependencies; optional); `zipeek-hanzi-writing` (dependencies; optional); `zipeek-pedagogy` (dependencies; optional); `zipeek-exercises` (dependencies; optional); `zipeek-application` (dependencies; no defaults); `zipeek-core` (dependencies; optional); `zipeek-browser` (dependencies; no defaults; features: storage); `zipeek-docs` (dependencies; optional); `zipeek-db` (dependencies; features: wasm).

**Declared Cargo features:**

- `default`: `ai-execution`, `dictionary`, `documents`, `monitoring`, `hanzi`, `materials`, `practice`, `simulation`, `recorded-audio`, `browser-export`, `image-generation`, `learning`, `preferences`, `word-sets`, `speech`
- `ai-execution`: `practice`, `dep:zipeek-ai-client`, `dep:uuid`, `dep:futures`, `dep:gloo`, `dep:log`, `zipeek-browser/ai-configuration`, `zipeek-browser/websocket`, `web-sys/console`
- `dictionary`: `zipeek-application/dictionary`, `dep:futures`, `dep:zipeek-core`, `dep:log`, `dep:zipeek-hanzi-writing`
- `documents`: `zipeek-browser/static-assets`, `dep:zipeek-docs`
- `monitoring`: `dep:futures`, `dep:gloo`
- `hanzi`: `dictionary`, `dep:zipeek-handwriting`
- `materials`: `dictionary`, `dep:zipeek-pedagogy`, `dep:chrono`
- `practice`: `dictionary`, `dep:zipeek-exercises`, `zipeek-application/practice`
- `simulation`: `dictionary`, `materials`, `dep:zipeek-simulator`, `zipeek-simulator/resolved-catalogue`
- `recorded-audio`: `zipeek-application/speech`, `zipeek-browser/audio`, `dep:gloo`, `dep:futures`, `web-sys/Blob`, `web-sys/Response`
- `speech`: `preferences`, `dictionary`, `recorded-audio`, `monitoring`, `zipeek-application/operations`, `zipeek-application/notifications`, `zipeek-browser/local-speech`, `zipeek-browser/speech-recognition`, `zipeek-browser/speech-synthesis`, `zipeek-browser/files`, `zipeek-browser/time`
- `browser-export`: `zipeek-browser/files`, `web-sys/Blob`
- `image-generation`: `dep:gloo`, `dep:futures`, `zipeek-application/operations`
- `learning`: `dep:zipeek-pedagogy`
- `preferences`: `zipeek-application/preferences`, `zipeek-browser/storage-generation`, `dep:log`
- `word-sets`: `preferences`, `dictionary`, `zipeek-application/personal-data`, `zipeek-application/notifications`, `dep:getrandom` (WASM-only dependency, existing pin)

## `zipeek-simulator` — Portable simulation engine

**Owns:** Scenario configuration and validation; seeded planning and typed phase transitions; synchronous and bounded cooperative generation; deterministic activity distributions, recognition and rehearsal scheduling, game round outcomes, cancellation and event ordering; recognition, knowledge and activity outcome projections; optional resolved catalogue validation, canonical item identities, deterministic synthetic Icon Pairs resolution and study-set projection.

**Does not own:** Yew task status, browser clocks or actual event-loop yielding, service calls, SQL, evidence-row encoding, database writes, destructive history replacement, or storage-generation fencing.

**Platform and state:** Portable; owns transient scenario state, independent seeded random streams and deterministic event order. No native or WASM runtime dependency. Never treats synthetic evidence as actual learner assessments.

**Public consumer contract and placement:** `ScenarioConfiguration`, `ScenarioBuilder`, `generate`, `generate_scenario`, `verify`, `GenerationObserver`, `ScenarioReport` and the optional resolved catalogue API are the engine boundary. Consumers supply a clock snapshot, progress observer/yield function, canonical exercise labels and resolved catalogue entries. Application owns evidence-row encoding and recording policy through `RecordingPort`; services owns catalogue retrieval and persistence adapters. Keep algorithmic changes here, not in the application coordinator. See [Simulator orchestration](modules/simulator-orchestration.md).

**Manifest-declared workspace dependencies:** `zipeek-pedagogy` (dependencies); `zipeek-core` (dependencies; optional).

**Declared Cargo features:**

- `default`: `resolved-catalogue`
- `resolved-catalogue`: `dep:zipeek-core`

## `zipeek-static-server` — Static application hosting

**Owns:** Serving built Trunk assets and root/Pages prefixes.

**Does not own:** Building frontend, application logic, dictionary mutation.

**Platform and state:** Native executable; HTTP listener and static assets.

**Public consumer contract and placement:** Keep deployment concerns here, not in frontend domain code.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-themes` — Presentation theme contract

**Owns:** Theme definitions, resolution and provider interfaces.

**Does not own:** Domain state, storage policy, browser resources outside theme integration.

**Platform and state:** Presentation library; theme values and presentation state.

**Public consumer contract and placement:** Use existing semantic tokens in shared UI; web decides preference persistence.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-tts-stt` — Native speech inference runtime

**Owns:** TTS/STT model execution, streaming recognition, audio codecs, descriptive native acoustic measurements and independent bounded CPU analysis admission, speech workers, cache and service endpoints.

**Does not own:** Application pronunciation selection, browser microphone and process supervision.

**Platform and state:** Native; loaded models, speech workers, cache and requests.

**Public consumer contract and placement:** Client protocol belongs to tts-stt-client; native owns sidecar lifecycle.

**Manifest-declared workspace dependencies:** `zipeek-tts-stt-client` (dependencies).

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-tts-stt-client` — Speech service wire client

**Owns:** Speech API, descriptive acoustic result/capability contracts and live transcription protocol contracts and transport.

**Does not own:** Model execution, microphone ownership, pronunciation policy.

**Platform and state:** Client library; request/stream protocol state.

**Public consumer contract and placement:** Keep provider-neutral policy in application, local browser operations in browser.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-ui` — Shared presentation design system

**Owns:** Native control primitives, typed styles, layout, interaction hooks, feedback, progress and overlay presentation, including descriptive absolute and relative pitch contour presentation and the composable ActivityFrame shell with a host-supplied optional stimulus slot.

**Does not own:** Domain services, routes, learning rules and app notification scheduling.

**Platform and state:** Yew presentation; local control state only.

**Public consumer contract and placement:** Reuse established shared controls and semantic styles; gallery remains hosted by web diagnostics. Large-scale consolidation is complete for this architecture pass; specialized interaction hooks, exhaustive gallery variant coverage and visual/accessibility acceptance remain outstanding.

**Manifest-declared workspace dependencies:** None.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-web` — Yew application composition

**Owns:** Routes, pages, feature views, hooks, context, presentation reducers, typography mapping, app shell and diagnostic gallery; consent-aware persistence adapters, lock ownership, reset navigation and remaining task orchestration.

**Does not own:** Portable preferences/backup/observation/reporting models, Practice evidence submission/finalization/mutation/restoration sequencing, observation selection and journal validation, sentence material selection, browser speech utterance ownership, cooperative scenario generation, local notification bus or queue policy, generic frame scheduling or broadcast resources, SQL and native service processes.

**Platform and state:** WASM app; UI state and remaining browser storage/workflow integration.

**Public consumer contract and placement:** Use portable application models and browser capability APIs directly; retain Yew composition and presentation. Consume the registered plugin navigation list in drawer and Profile; the executable supplies its product composition to the host startup. The shared library source imports no concrete plugin. Own Practice lock and durable snapshot/observation adapters, generation fences around local mutations and asynchronous history boundaries, shared consent/time adapter reads and focused outbox setup, Simulator replacement admission, concrete recording imports and responsiveness reporting, and notification timers and icons. Continue extracting remaining durable Practice orchestration and provider coordination where cohesive.

**Manifest-declared workspace dependencies:** `zipeek-application` (dependencies); `zipeek-core` (dependencies); `zipeek-simulator` (dependencies); `zipeek-exercises` (dependencies); `zipeek-games` (dependencies); `zipeek-docs` (dependencies); `zipeek-pedagogy` (dependencies); `zipeek-plugin-hanzi` (optional dependency selected by `hanzi-studio`); `zipeek-plugin-web` (dependencies; features: ai-context, appearance-context, browser-context, dictionary-context, hanzi-context, notifications-context, preferences-context, practice, presentation, product-composition, speech-context, speech-controls, word-set-context); `zipeek-hanzi-writing` (dependencies); `zipeek-hanzi-writing-web` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-ai-client` (dependencies); `zipeek-themes` (dependencies); `zipeek-db` (dependencies; features: wasm); `zipeek-ui` (dependencies); `zipeek-browser` (dependencies); `zipeek-services` (dependencies).

**Declared Cargo features:**

- `default`: `hanzi-studio`
- `hanzi-studio`: optional concrete `zipeek-plugin-hanzi` dependency and registration in the Mandarin binary
- `release-e2e`: `zipeek-browser/release-e2e`

### Multimodal local quiz ownership

Core owns directional modality taxonomy and stable format tokens; Exercises owns count policy, distinct/sense eligibility, required media projection and selection/assessment transitions. Application persists and validates the policy and declares media preflight requirements. Services selects eligible reviewed glosses and provides existing image generation; Browser owns prepared audio URLs and playback. UI owns waveform presentation and image containment/load notifications only. Web coordinates preparation tickets and composes the existing shared activity and review slots. No provider execution is introduced into UI or the portable quiz model.

### Discovery media

Application owns persisted discovery mode preferences, seeded policy and exploratory contextual `DiscoveryScene` prompts, distinct from assessed stimuli. Services owns reviewed lexical gloss retrieval and bounded shared vocabulary image URL reuse. Exercises owns the existing strict assessed visual-gloss eligibility/prompt policy. Web dictionary owns spotlight history, media admission/publication and reveal state; Web speech owns prepared playback and optional recording. UI owns generic visual decoding/presentation. No duplicate Discover inference backend or assessment lifecycle is introduced.

## `zipeek-local-tls` — Verified service TLS and identity

Owns the shared portable managed ServiceHealth and ServiceStatus supervision protocols and native-only authenticated lifecycle control and transactional per-user ownership leases. Native owns OS process identity verification and acquisition policy; each server owns its inference and graceful shutdown implementation.

Owns portable canonical managed endpoint constants and native-only certificate preparation, constrained CA validation, verified client transport and endpoint-scoped Axum TLS listener primitives. Paired LAN trust is separate from the constrained local CA; the native endpoint-bound client uses an explicitly trusted CA and exact IP identity. The separate LAN server CA is constrained to one selected private IPv4 address and issues in-memory IP-SAN leaves; the LAN listener requires that exact socket and private IPv4 peers. Shared lock, server configuration, handshake and client connection primitives do not relax the local listener or client loopback policy. Native owns credential admission and future HTTP routing; TLS owns no inference or pairing workflow. The CLI consumes the shared certificate preparation but owns explicit OS trust operations. Services, Native and native AI/Speech clients consume TLS transport; browser consumers use the canonical endpoints without pulling native TLS dependencies into WASM. Isolated certificate fixtures are feature-gated. See [local service TLS](local-service-tls.md).

## Practice Material ownership

`zipeek-exercises::material::PracticeMaterial` owns portable vocabulary composition, dictionary filter values, personal/acquired collection references, canonical individual words, sentence material/Sentence Sets and independent transformation/narrative grammar. Exercise configuration owns behaviour only. Application owns `VocabularyPopulation`, `MaterialResolution`, minimum/failure policy and restoration of existing learner records at the established decode boundaries. Services execute repository queries; new lexical identity/count statements and decoded rows belong to DB. Web acquires concrete repository facts, fences inspection requests and renders the same result for preview, Summary and launch readiness. It retains no separate material-validation approximation. Existing exercise preparation owns catalogue-dependent and seeded round availability.
