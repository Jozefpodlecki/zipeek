## Active: R706 Picture Vocabulary quality acceptance (2026-11-28)

Picture Vocabulary now has conservative dictionary-backed visual eligibility, confusable-option rejection and a typed bounded multiline scene contract. Normal Practice and standalone generation request the same strict JSON schema. Scene-content failures retry with newly seeded candidates, not unchanged idioms. Pending checks: format; locked exercises/protocol/server tests; WASM and Tauri build; real GGUF 2x2, 3x3, 4x4 runs; image model visual coverage; false-positive/false-negative grading audit. The 500-character image prompt cap remains unchanged. This is a source-level WIP checkpoint, not live quality acceptance.

## Active: R706 managed native service refactor (2026-11-28)

AI, image and speech command handlers delegate to managed services registered in `zipeek-app/src/setup.rs`, following the existing NativeDatabase command architecture. AI HTTP and schema-request handling are under `services/ai`, speech request and operation logic under `services/speech`, and image generation under `services/image`. The existing NativeServices process registry still owns sidecar start, stop and health supervision.

Pending acceptance: `cargo fmt --all -- --check`; `cargo test --locked -p zipeek-app`; `cargo check --locked -p zipeek-app`; `cargo clippy --locked -p zipeek-app --all-targets -- -D warnings`; `cargo make desktop-sidecars-rebuild` and Tauri browser checks for AI strict schema, image persistence, speech playback, error notifications and service startup.
