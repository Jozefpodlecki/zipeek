# Platform and runtime adapter crates

Part of the [Crate responsibility register](../crate-responsibilities.md) contract.

## `zipeek-app` — Tauri entry point

**Owns:** Host configuration, command registration and authorization, resolved resource paths, managed host readiness, runtime handle injection, dialogs, windows, desktop release single-instance admission, updates and shutdown decisions.

**Does not own:** Sidecar process ownership, generic download execution, native database workers/FTS/refinement scheduling or browser operations.

**Platform and state:** Native desktop and Android; host resources, readiness and command state, with updater ownership on desktop.

**Public consumer contract and placement:** Compose native services with host-resolved data and staged dictionary/extension paths; keep command permissions, Tauri dialog and updater plugin integration here. Model selection uses the host dialog plugin with validated filesystem paths and remains desktop-only. Android host composition registers the native database and dictionary preparation resources; mobile file-dialog content-URI handling remains pending. The one-time host readiness barrier completes after required managed state registration, independently of database open and sidecar health. Native upkeep and shutdown composition remain candidates for narrower ownership.

**Manifest-declared workspace dependencies:** `zipeek-logging` (dependencies); `zipeek-native` (dependencies; no defaults; features: database, preferences); `zipeek-application` (dependencies; no defaults; features: preferences); `zipeek-db` (dependencies; features: native); `zipeek-native` (target cfg(any(target_os = "macos", target_os = "windows", target_os = "linux")); dependencies; no defaults; features: downloads, sidecars, ai, speech, image, multiplayer, refinement); `zipeek-lexical-sources` (target cfg(any(target_os = "macos", target_os = "windows", target_os = "linux")); dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-browser` — Browser platform capabilities

**Owns:** DOM, document scrolling, clipboard, events, file selection and exports, HTTP/static assets, audio, speech recognition, local speech, media queries, worker client, graphics, monotonic and learning-time capture, cooperative yield, JS interop/reflection, OPFS and Web Locks, storage-generation guards, shared key inventories and best-effort local-key rollback, scoped object URLs, cancellable animation-frame queues, text broadcast channels, shared microphone track teardown, scoped element resize observation, audio playback listener guards and browser speech-synthesis utterance ownership.

**Does not own:** Learning policy, application route/reset decisions, storage category or journal consent policy, notification policy, SQL and native process control.

**Platform and state:** WASM platform infrastructure; owns browser handles, resource cleanup, scoped URL lifetimes and low-level storage operations.

**Public consumer contract and placement:** Use storage/interop, storage-generation, learning-clock, animation-frame, events and object-url capabilities where applicable. `Scroller` owns document and window handles for top and element-ID scrolling; consumers decide when to scroll. `FrameQueue` coalesces pending frames and releases its slot before callbacks; consumers own their rendering and cancellation decisions. `TextBroadcast` owns the channel and message listener, including a reply-capable sender and explicit listener disconnection before a final message. Learning-change and active-tab channels use it; application echo suppression, heartbeat timing, peer expiry and warning presentation remain outside the browser crate. `ElementResizeObserver` owns its native observer and callback; dropping it disconnects observation before releasing the callback. Callers own geometry comparison, redraw scheduling and any feature-specific fallback or error presentation. `BrowserSynthesis` owns the utterance, voice selection and native event handlers, returning a typed one-shot outcome. Matching resource identity prevents obsolete terminal events from removing a replacement utterance; cancellation detaches handlers before clearing the browser queue. Application playback tickets, fallback and notifications remain with the speech adapter. Recorder-owned URLs are scoped resources. Key inventories are not atomic snapshots and rollback is best effort; callers retain domain locking, validation and durable transaction order. Prepared speech owns immutable Blob data rather than transferred URLs. Ordinary and local playback share a scoped media owner; `SpeechPlayback` restricts status, seek and stop to its generation. Browser microphone failures and owner drop release capture resources, and obsolete permission/resume/deadline work is fenced. Remaining capture state consolidation, export URL lifetime and other browser observers are follow-ups; the Courses map, ambient Hanzi and Write Hanzi share element resize ownership.

**Manifest-declared workspace dependencies:** `zipeek-local-tls` (dependencies); `zipeek-tts-stt-client` (dependencies; optional); `zipeek-pedagogy` (dependencies; optional).

**Exact manifest feature declarations:** `default` = `document`, `http`, `static-assets`, `world-artwork`, `audio`, `microphone`, `local-speech`, `speech-recognition`, `speech-synthesis`, `pedagogy-worker`, `events`, `files`, `time`, `graphics`, `ai-configuration`, `websocket`, `clipboard`, `motion`, `speech-wav`, `storage`, `storage-generation`, `learning-clock`, `animation-frame`, `element-resize`; `release-e2e` = (empty); `document` = `web-sys/DomTokenList`, `web-sys/DomStringMap`, `web-sys/CssStyleDeclaration`; `http` = `web-sys/RequestInit`, `web-sys/RequestMode`, `web-sys/RequestCache`, `web-sys/RequestCredentials`, `web-sys/Response`, `web-sys/ResponseInit`, `web-sys/ReadableStream`, `web-sys/ReadableStreamDefaultReader`, `web-sys/Headers`, `web-sys/AbortSignal`, `web-sys/AbortController`; `static-assets` = `document`, `http`; `world-artwork` = `static-assets`; `audio` = `object-url`, `web-sys/Blob`, `web-sys/HtmlAudioElement`, `web-sys/HtmlMediaElement`, `web-sys/AudioBuffer`, `web-sys/AudioContext`, `web-sys/BaseAudioContext`, `web-sys/AbortSignal`, `web-sys/AbortController`; `microphone` = `audio`, `web-sys/BlobPropertyBag`, `web-sys/MediaDevices`, `web-sys/MediaStream`, `web-sys/MediaStreamConstraints`, `web-sys/MediaStreamTrack`, `web-sys/MediaRecorder`, `web-sys/RecordingState`, `web-sys/BlobEvent`, `web-sys/AudioNode`, `web-sys/AnalyserNode`, `web-sys/MediaStreamAudioSourceNode`, `web-sys/AudioDestinationNode`; `local-speech` = `microphone`, `http`, `websocket`, `dep:postcard`, `dep:zipeek-tts-stt-client`, `web-sys/BlobPropertyBag`, `web-sys/AudioWorklet`, `web-sys/AudioWorkletNode`, `web-sys/Worklet`, `web-sys/MessagePort`, `web-sys/GainNode`, `web-sys/AudioParam`, `speech-wav`; `speech-synthesis` = `web-sys/SpeechSynthesis`, `web-sys/SpeechSynthesisUtterance`, `web-sys/SpeechSynthesisVoice`; `speech-recognition` = `dep:log`, `dep:thiserror`, `web-sys/DomException`, `web-sys/SpeechRecognition`, `web-sys/SpeechRecognitionAlternative`, `web-sys/SpeechRecognitionError`, `web-sys/SpeechRecognitionErrorCode`, `web-sys/SpeechRecognitionEvent`, `web-sys/SpeechRecognitionResult`, `web-sys/SpeechRecognitionResultList`; `pedagogy-worker` = `object-url`, `web-sys/BlobPropertyBag`, `dep:zipeek-pedagogy`, `web-sys/Worker`, `web-sys/WorkerOptions`, `web-sys/WorkerType`, `web-sys/MessageEvent`; `events` = `dep:gloo`, `web-sys/ErrorEvent`, `web-sys/StorageEvent`, `web-sys/Storage`, `web-sys/PromiseRejectionEvent`, `web-sys/BroadcastChannel`, `web-sys/MessageEvent`; `files` = `dep:gloo`, `dep:log`, `dep:thiserror`, `web-sys/HtmlAnchorElement`, `web-sys/Blob`, `web-sys/File`, `web-sys/FileList`; `time` = `web-sys/Performance`, `dep:gloo`; `animation-frame` = `dep:gloo`; `element-resize` = `events`, `web-sys/ResizeObserver`; `graphics` = `document`, `web-sys/HtmlImageElement`, `web-sys/HtmlCanvasElement`, `web-sys/CanvasRenderingContext2d`, `web-sys/DomRect`, `web-sys/PointerEvent`, `web-sys/MouseEvent`, `web-sys/File`, `web-sys/FileList`, `web-sys/DragEvent`, `web-sys/DataTransfer`, `web-sys/MutationObserver`, `web-sys/MutationObserverInit`, `web-sys/Blob`, `web-sys/ClipboardEvent`, `web-sys/MediaQueryList`; `ai-configuration` = `web-sys/Storage`; `websocket` = `web-sys/WebSocket`, `web-sys/BinaryType`, `web-sys/MessageEvent`; `clipboard` = `web-sys/Clipboard`, `web-sys/ClipboardEvent`; `motion` = `web-sys/MediaQueryList`; `speech-wav` = (empty); `interop` = `dep:thiserror`; `storage` = `interop`, `web-sys/StorageManager`, `web-sys/FileSystemDirectoryHandle`, `web-sys/FileSystemFileHandle`, `web-sys/FileSystemHandle`, `web-sys/FileSystemHandleKind`, `web-sys/FileSystemGetFileOptions`, `web-sys/FileSystemRemoveOptions`, `web-sys/FileSystemWritableFileStream`, `web-sys/WritableStream`, `web-sys/StorageEstimate`, `web-sys/DomException`, `web-sys/File`; `object-url` = `web-sys/Blob`, `web-sys/Url`; `storage-generation` = `storage`, `dep:uuid`; `learning-clock` = `dep:chrono`, `dep:thiserror`, `dep:zipeek-pedagogy`.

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


## `zipeek-logging` — Executable tracing infrastructure

**Owns:** Filter configuration, terminal/file sinks, rotation and exclusive per-run writer lifecycle, shared user-local AI service log discovery and fourteen-file default retention. See [persistent AI diagnostics](../modules/ai-service-logging.md).

**Does not own:** Domain policy, application event interpretation, secret exposure.

**Platform and state:** Native; owns tracing writer guard and log files.

**Public consumer contract and placement:** Executables install tracing; libraries emit diagnostics without configuring global sinks.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-native` — Non-Tauri native infrastructure

**Owns:** Downloads, model catalogue/install, sidecar registry, platform process containment, process ownership/recovery, health, native AI/speech/image clients, bounded HTTP framing, optional paired LAN client transport and gateway device credential admission, multiplayer, native database worker, FTS/resource configuration, specialised authoritative native preference repository and debug lexical-source/refinement scheduling.

**Does not own:** Tauri handles, command authorization, web state, learning policy or UI.

**Platform and state:** Native only; owns child processes, provider state, transfer resources, multiplayer connections, database worker and refinement scheduler. Sidecars also own the atomic `ServiceStartupStore` and shared model-configured start operation; the Tauri host schedules optional background startup after composition. See [managed startup](../modules/tauri-managed-services.md#automatic-startup-preference).

**Public consumer contract and placement:** The optional `preferences` capability consumes Application-owned `Preferences`, `PreferenceSnapshot`, `PreferenceChange`, defaults and `apply_preference_changes`. `NativePreferences` is a specialised repository: its mutex covers applying the portable mutation policy to the latest committed snapshot, serialization, atomic file replacement and publication of the new in-memory revision. Failed persistence leaves the prior authoritative snapshot intact. The private `atomic_file.rs` helper operates only on paths and bytes and has no application dependency. Host composition opens one repository; IPC handlers delegate reads/mutations and emit successful revision invalidations. No preference policy is duplicated in Native or Tauri handlers. Moving the transaction into the host would move repository orchestration rather than remove a generic persistence dependency.

**Public consumer contract and placement:** Host supplies resolved paths and runtime handle; `database`, `refinement`, `remote-ai` and `lan-gateway` are explicit capabilities. The remote transport feature selects TLS infrastructure without local inference engines or managed processes; Android activates this transport through the optional `paired-speech` capability and native encrypted credential composition. The independent gateway capability provides authenticated speech HTTP routing, persistent digest-only grants and bounded admission; the CLI opts into its listener without embedding inference engines. Preserve native development asset fallback and debug-only refinement. Keep Tauri command and updater-plugin policy in app. The native database worker owns candidate validation and publishes connection state only after complete open/metadata validation. Native downloads and image client consume the AI model-resolution and image protocol libraries without activating their default local-inference capabilities. The standalone inference binaries retain their existing CUDA-enabled defaults; do not unify them into host-only build commands.

**Manifest-declared workspace dependencies:** `zipeek-application` (target cfg(not(target_arch = "wasm32")); dependencies; optional; no defaults; features: preferences); `zipeek-local-tls` (dev-dependencies; features: fixtures); `zipeek-local-tls` (target cfg(not(target_arch = "wasm32")); dependencies; optional; features: native); `zipeek-ai-server` (target cfg(not(target_arch = "wasm32")); dependencies; optional; no defaults); `zipeek-image-server` (target cfg(not(target_arch = "wasm32")); dependencies; optional; no defaults); `zipeek-db` (target cfg(not(target_arch = "wasm32")); dependencies; optional; features: native); `zipeek-ai-client` (target cfg(not(target_arch = "wasm32")); dependencies; optional); `zipeek-ai-protocol` (target cfg(not(target_arch = "wasm32")); dependencies; optional); `zipeek-ai-tools` (target cfg(not(target_arch = "wasm32")); dependencies; optional); `zipeek-lexical-sources` (target cfg(not(target_arch = "wasm32")); dependencies; optional).

**Exact manifest feature declarations:** `default` = `downloads`, `sidecars`, `ai`, `speech`, `image`, `multiplayer`, `database`, `refinement`; `database` = `dep:zipeek-db`, `dep:serde`, `dep:serde_json`, `dep:tokio`; `preferences` = `dep:zipeek-application`, `dep:serde_json`; `remote-ai` = `dep:zipeek-local-tls`; `lan-gateway` = `speech`, `dep:axum`, `dep:fs2`, `dep:rand`, `dep:sha2`; `paired-speech` = `remote-ai`, `speech`, `dep:sha2`; `refinement` = `dep:tracing`, `database`, `ai`, `dep:zipeek-ai-client`, `dep:zipeek-ai-tools`, `dep:zipeek-lexical-sources`; `sidecars` = `dep:zipeek-local-tls`, `downloads`, `dep:serde`, `dep:serde_json`, `dep:tokio`, `dep:process-wrap`, `dep:libc`; `ai` = `dep:zipeek-local-tls`, `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`, `dep:zipeek-ai-protocol`; `speech` = `dep:zipeek-local-tls`, `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`; `image` = `dep:zipeek-local-tls`, `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`, `dep:zipeek-image-server`; `multiplayer` = `dep:serde`, `dep:serde_json`, `dep:tokio`, `dep:iroh`, `dep:mdns-sd`, `dep:rand`; `downloads` = `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:reqwest`, `dep:sha2`, `dep:fs2`, `dep:tokio`, `dep:zipeek-ai-server`.

**Declared Cargo features:**

- `default`: `downloads`, `sidecars`, `ai`, `speech`, `image`, `multiplayer`, `database`, `refinement`
- `database`: `dep:zipeek-db`, `dep:serde`, `dep:serde_json`, `dep:tokio`
- `preferences`: `dep:zipeek-application`, `dep:serde_json`
- `remote-ai`: `dep:zipeek-local-tls`
- `lan-gateway`: `speech`, `dep:axum`, `dep:fs2`, `dep:rand`, `dep:sha2`
- `paired-speech`: `remote-ai`, `speech`, `dep:sha2`
- `refinement`: `database`, `ai`, `dep:zipeek-ai-client`, `dep:zipeek-ai-tools`, `dep:zipeek-lexical-sources`
- `sidecars`: `downloads`, `dep:serde`, `dep:serde_json`, `dep:tokio`, `dep:process-wrap`
- `ai`: `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`, `dep:zipeek-ai-protocol`
- `speech`: `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`
- `image`: `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:tokio`, `dep:zipeek-image-server`
- `multiplayer`: `dep:serde`, `dep:serde_json`, `dep:tokio`, `dep:iroh`, `dep:mdns-sd`, `dep:rand`
- `downloads`: `dep:serde`, `dep:serde_json`, `dep:thiserror`, `dep:reqwest`, `dep:sha2`, `dep:fs2`, `dep:tokio`, `dep:zipeek-ai-server`

The isolated native preference feature enables Application `preferences` and its `speech` feature, with the existing Core, Exercises, Pedagogy, Serde, JSON and the existing `thiserror` dependency closure. Application defaults, Practice, simulation, notifications, database and inference capabilities are not selected by this edge. Dependency features can still be unified by the composing executable; inspect the actual target graph separately from the isolated profile. No external package version or pin changes are required.

## `zipeek-services` — Runtime-dependent service adapters

**Owns:** Native host bridge and host platform identification, preference storage and Word Set repository execution (including locking, transfer and revision notification), typed repository execution, shared dictionary readiness handle, guided stroke-study retrieval and offline stroke recognition adapter, dictionary query service, scoped request generation and cancellation guards, and Spotlight retrieval, AI completion/translation/provider execution, browser Practice profile storage, learning history and evidence lookups, Simulator catalogue loading, documents, image/audio retrieval, health, database and maintenance adapters, speech playback/recognition execution and provider selection using the shared preference store.

**Does not own:** Yew, native process ownership, pure application rules, duplicate SQL.

**Platform and state:** Browser/native bridge with explicit desktop and Android identities; service handles and request/cache state, database owns transactions.

**Public consumer contract and placement:** Consume browser storage capability directly; base database and desktop bridge remain mandatory. Image generation exposes `ImageGenerationError` for endpoint, availability, native bridge, transport, payload, response, HTTP rejection, failed job and timeout outcomes; transport sources are retained until presentation. The asynchronous service factory awaits native host readiness before creating adapters; browser detection performs no load IPC. Native database selection and desktop-only adapters use separate runtime capability predicates. The application provider model is portable configuration policy, not proof of connection readiness. Independent bridge and database feature profiles are outstanding.

**Manifest-declared workspace dependencies:** `zipeek-ai-client` (dependencies; optional); `zipeek-local-tls` (dependencies); `zipeek-simulator` (dependencies; optional; no defaults); `zipeek-ai-protocol` (dependencies); `zipeek-handwriting` (dependencies; optional); `zipeek-hanzi-writing` (dependencies; optional); `zipeek-pedagogy` (dependencies; optional); `zipeek-exercises` (dependencies; optional); `zipeek-application` (dependencies; no defaults); `zipeek-core` (dependencies; optional); `zipeek-browser` (dependencies; no defaults; features: storage); `zipeek-docs` (dependencies; optional); `zipeek-db` (dependencies; features: wasm).

**Exact manifest feature declarations:** `default` = `ai-execution`, `dictionary`, `documents`, `monitoring`, `hanzi`, `materials`, `practice`, `simulation`, `recorded-audio`, `browser-export`, `image-generation`, `learning`, `preferences`, `word-sets`, `speech`; `dictionary` = `zipeek-application/dictionary`, `dep:futures`, `dep:zipeek-core`, `dep:log`, `dep:zipeek-hanzi-writing`; `documents` = `zipeek-browser/static-assets`, `dep:zipeek-docs`; `monitoring` = `dep:futures`, `dep:gloo`; `hanzi` = `dictionary`, `dep:zipeek-handwriting`; `materials` = `dictionary`, `dep:zipeek-pedagogy`, `dep:chrono`; `practice` = `dictionary`, `dep:zipeek-exercises`, `zipeek-application/practice`; `simulation` = `dictionary`, `materials`, `dep:zipeek-simulator`, `zipeek-simulator/resolved-catalogue`; `recorded-audio` = `zipeek-application/speech`, `zipeek-browser/audio`, `dep:gloo`, `dep:futures`, `web-sys/Blob`, `web-sys/Response`; `speech` = `preferences`, `dictionary`, `recorded-audio`, `monitoring`, `zipeek-application/operations`, `zipeek-application/notifications`, `zipeek-browser/local-speech`, `zipeek-browser/speech-recognition`, `zipeek-browser/speech-synthesis`, `zipeek-browser/files`, `zipeek-browser/time`; `browser-export` = `zipeek-browser/files`, `web-sys/Blob`; `image-generation` = `dep:gloo`, `dep:futures`, `zipeek-application/operations`; `learning` = `dep:zipeek-pedagogy`; `preferences` = `zipeek-application/preferences`, `zipeek-application/notifications`, `zipeek-browser/storage-generation`, `dep:log`; `word-sets` = `preferences`, `dictionary`, `zipeek-application/personal-data`, `zipeek-application/notifications`, `dep:getrandom`; `ai-execution` = `practice`, `dep:zipeek-ai-client`, `dep:uuid`, `dep:futures`, `dep:gloo`, `dep:log`, `zipeek-browser/ai-configuration`, `zipeek-browser/websocket`, `web-sys/console`.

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
- `preferences`: `zipeek-application/preferences`, `zipeek-application/notifications`, `zipeek-browser/storage-generation`, `dep:log`
- `word-sets`: `preferences`, `dictionary`, `zipeek-application/personal-data`, `zipeek-application/notifications`, `dep:getrandom` (WASM-only dependency, existing pin)

## `zipeek-static-server` — Static application hosting

**Owns:** Serving built Trunk assets and root/Pages prefixes.

**Does not own:** Building frontend, application logic, dictionary mutation.

**Platform and state:** Native executable; HTTP listener and static assets.

**Public consumer contract and placement:** Keep deployment concerns here, not in frontend domain code.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-audio` — Native audio output

Owns a persistent Rodio output sink on a dedicated worker for Windows, Linux, macOS and Android. The host offloads synchronous playback commands to blocking workers. Rodio is pinned to 0.23.0; CPAL is transitive and must be resolved by Cargo. Linux requires ALSA development libraries. Android uses the existing minimum SDK 28, above the AAudio API 26 baseline. Native Android lifecycle and device behavior require runtime acceptance. Standalone browser playback is unchanged. Frontend routing, completion identity, fallback, seek and volume remain outstanding.


## History retention composition

The approved optional Native-to-Application preference dependency is unchanged. Application owns `HistoryRetention` defaults, age choices and validation. The desktop host composes one timer with the shared NativePreferences repository, ApplicationWindows admission and the NativeDatabase blocking worker. DB owns the shared scheduling row and atomic oldest-event deletion/reprojection. Browser presentation owns the disposable browser timer and uses the existing Practice repository lock through its runtime adapter. Generic AtomicFile persistence remains independent of preference semantics. No new crate, dependency version, store or event protocol is introduced. See [personal retention](../../dictionary-data/schema/personal-data.md#automatic-learning-history-retention).
