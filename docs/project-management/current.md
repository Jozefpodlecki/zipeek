## Active: R706 remaining Yew composition refactor (2026-11-28)

The six remaining audited components have focused source changes: SessionReminder inventory reducer, LocalPracticeSessionPage retry reducer, DatabaseDiagnostics metadata snapshot, WritingWorkspace named target, CloudMatch lifecycle hook, and IconPairs setup reducer. Pending: format check, locked WASM compilation, unit and E2E acceptance for reminder recovery, restore retry, dictionary diagnostics, writing selection, Cloud Match timer, and Icon Pairs HSK source switching. No dependencies or schemas changed. This is a source candidate, not a verified browser build.

## Active: R706 first-batch Yew composition refactor (2026-11-28)

PracticeSetup speech readiness, SpeechSettings operations and Record reference loading are now isolated in dedicated hooks/controllers. CharacterBuilder's tile bank is a focused component with typed callbacks and named pointer-drag state. No UI design, engine, or persisted-data change is intended. Pending: Rust formatting, locked WASM check, tests, and Tauri/hosted browser verification for speech readiness, drag/drop, microphone recording and reference playback. Further state-reducer consolidation is still open.

## Active: R706 shared personal-storage transaction and session refactor (2026-11-28)

The personal learning, recognition and persistence services now share the same DuckDB/Arrow initialization and reconnection adapter. Recognition and simulation writes use a common transaction runner with checked rollback and keep explicit checkpoint/reopen validation. Domain queries are separated into dedicated modules. No schema or browser-data location change. Outstanding: locked WASM check, browser OPFS record/reload, concurrent-tab behavior, rollback failure and crash recovery verification.

## Active: R706 typed personal learning-history refactor (2026-11-28)

Source candidate uses constructor-owned `Document`, validated `HistoryRows`, shared session access, formatted SQL constants, and a typed Rust Web Locks bridge. Existing browser data schema and query behavior are intentionally unchanged. Outstanding validation: Rust formatting, locked zipeek-db tests, wasm32 compile, hosted/Tauri OPFS history flows, duplicate commit, rollback, and cross-tab contention. Recognition evidence and persistence simulation now use the same typed lock bridge and constructor-owned Document; acceptance requires WASM compilation, OPFS integration testing and cross-tab contention verification.

## Active: R706 browser speech compiler repair and response typing (2026-11-28)

The user's Windows WASM log found four browser-speech type errors in the current R706 source. The candidate fixes VAD field access, typed BlobEvent handler inference, GainNode conversion at the dynamic worklet call, and the Blob response mismatch. The subsequent transport refactor returns typed `web_sys::Response` from both browser HTTP and native speech IPC. Static inspection passed; `cargo fmt`, wasm32 compilation, unit tests, and real playback/recording remain pending. The current source baseline is the user's `zipeek-source-0.1.0-20261128-220917.zip`.

## Active: R706 Picture Vocabulary quality acceptance (2026-11-28)

Picture Vocabulary now has conservative dictionary-backed visual eligibility, confusable-option rejection and a typed bounded multiline scene contract. Normal Practice and standalone generation request the same strict JSON schema. Scene-content failures retry with newly seeded candidates, not unchanged idioms. Pending checks: format; locked exercises/protocol/server tests; WASM and Tauri build; real GGUF 2x2, 3x3, 4x4 runs; image model visual coverage; false-positive/false-negative grading audit. The 500-character image prompt cap remains unchanged. This is a source-level WIP checkpoint, not live quality acceptance.

## Active: R706 managed native service refactor (2026-11-28)

AI, image and speech command handlers delegate to managed services registered in `zipeek-app/src/setup.rs`, following the existing NativeDatabase command architecture. AI HTTP and schema-request handling are under `services/ai`, speech request and operation logic under `services/speech`, and image generation under `services/image`. The existing NativeServices process registry still owns sidecar start, stop and health supervision.

Pending acceptance: `cargo fmt --all -- --check`; `cargo test --locked -p zipeek-app`; `cargo check --locked -p zipeek-app`; `cargo clippy --locked -p zipeek-app --all-targets -- -D warnings`; `cargo make desktop-sidecars-rebuild` and Tauri browser checks for AI strict schema, image persistence, speech playback, error notifications and service startup.

## Active: R706 Yew refactor verification (2026-11-28)

Source refactors prepared for ten component targets across nine files. Remaining acceptance: Rust formatting, locked Yew tests, wasm32 compilation, Clippy and Windows Tauri/browser interaction checks. No dependency, local-data or asset changes.

## Active: R706 native service reconnection and ownership recovery (2026-11-28)

Source changes prepared: reuses healthy external endpoints, persists Windows managed-child process identity, verifies creation timestamp/executable before recovery, ignores records from still-running Tauri owners, and exposes `reconnected` status with Stop access. Outstanding: Windows native compile/test, Windows crash-restart adoption, concurrent-instance checks, normal shutdown cleanup, UI/browser checks and external port safety. The recovery is OS-process identity based, not an authenticated HTTP control channel.

## Active: R706 typed browser speech and lifecycle refactor (2026-11-28)

Source candidate introduces an opaque operation generation, separate capture/playback state, typed browser API handles, ownership wrappers for audio decoding/object URLs, explicit speech errors, and a typed HTTP and WebSocket boundary. The Tauri IPC invocation and custom AudioWorklet remain intentionally dynamic. No speech endpoint, microphone permission policy, audio format or persistent data schema was changed. Verification pending: locked formatting/tests, wasm32 and Clippy builds, browser microphone and playback lifecycle acceptance, and both Tauri and hosted speech paths. See [browser speech architecture](../architecture/modules/browser-speech.md).

## Active: R706 service factory extraction and frontend platform boundary (2026-11-28)

Source candidate adds the approved `zipeek-services` crate, runtime factory and typed desktop process, database, AI, image and lifecycle capabilities. Tauri IPC implementation and command contracts were removed from `zipeek-web`; callers were redirected to the capability boundary and environment checks use `is_desktop`. No third-party dependency version, persisted data or native command name was changed. Pending: `cargo fmt --all`, locked WASM checks, `zipeek-services` tests, Tauri and hosted acceptance, and Clippy.

## Active: R706 service capability injection acceptance (2026-11-28)

Source candidate threads factory-created `AppServices` through `AppEnvironment` into service monitoring and desktop shutdown, and introduces typed process/image adapter errors and typed image command execution. Pending: locked WASM build, `zipeek-services` tests, Rust formatting, Clippy, desktop process controls, shutdown events, hosted service monitoring, and image generation/health validation. Other global service entry points remain to be migrated in a subsequent stage.

## Active: R706 injected native dictionary capability and typed adapter errors (2026-11-28)

The native dictionary provider and storage inspector now pass desktop database capabilities from `AppEnvironment`; the native dictionary handle stores the capability across queries. AI and database capability methods use typed `ServiceError` internally. Other AI, image, history and reset callers still invoke transitional global wrappers. Pending: locked WASM compile, services tests, formatting, Clippy and desktop/hosted checks.

## Active: R706 explicit service capability migration, history and images (2026-11-28)

Source candidate injects database capabilities into saved Practice history, activity summaries and deletion; the standalone app reset constructs an explicit runtime for the reset window. Image generation, health probing and Settings now accept the selected image capability. Removed obsolete process, lifecycle, database and image global wrappers; AI retains the last global adapter until coordinated call-site injection. Pending: Rust formatting, locked WASM check, services tests, Clippy, desktop and hosted history/reset/image flows. No dependencies or persistence formats changed.

## Active: R706 Picture Vocabulary automatic local AI readiness (2026-11-28)

Practice Setup now probes the running managed AI service for a loaded model when the text AI configuration is still unselected, selects the first nonblank model returned by service discovery, and persists the managed local endpoint. Existing explicit text-model choices and external-provider endpoint preferences are preserved. Model discovery retries while Setup is open, and image readiness continues to reject preview-only backends. Picture Vocabulary scene generation now receives an injected AI service capability in both standalone and local-session paths. Outstanding: locked WASM compile, browser acceptance with both sidecars started at different times, default/explicit-provider cases, and image-generation quality verification. Other AI entry points still use the global adapter.
