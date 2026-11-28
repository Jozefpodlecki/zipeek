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
