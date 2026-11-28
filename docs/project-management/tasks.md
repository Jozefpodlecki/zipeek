## R706 ten-component Yew refactor acceptance (2026-11-28)

- [x] Extract Matching waveform presentation and protect one-word answer ordering.
- [x] Consolidate CharacterBuilder correctness, SpeechSettings meter bounds and PracticeSetup draft initialization.
- [x] Refactor LocalPracticeSessionPage retry counters, BrowseSearchForm keyboard wraparound and GrammarExplorer suggestion visibility.
- [x] Deduplicate TimeWeaver session resets and MarketSetup styling; bound MarketBargainPage progress.
- [x] Add focused pure Rust regression tests for extracted selection, meter, retry, navigation, suggestions, waveform and Market calculations.
- [ ] Run `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-web`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown` and `cargo clippy --locked -p zipeek-web --all-targets -- -D warnings`.
- [ ] Browser-verify matching audio, both practice setup paths, saved sessions, Browse/Grammar keyboard navigation, recording, Time Weaver restart and Market interactions in Tauri and hosted mode.

## R706 Picture Vocabulary visual quality and multiline scene acceptance (2026-11-28)

- [x] Reject non-visual dictionary vocabulary and near-duplicate choices before generating images.
- [x] Use a strict `scene_lines` scene schema for multi-subject pictures and validate target coverage, negation, distractors, and image prompt length.
- [x] Align standalone and session generation and bound content retries with new seeded candidates.
- [x] Add pure protocol/eligibility/grammar tests and browser-side diagnostic categories.
- [ ] Run Cargo formatting and locked native/wasm tests, repair any compile problems.
- [ ] Test actual GGUF responses for one to eight targets and image results for 2x2, 3x3 and 4x4.
- [ ] Verify that visual subjects are actually depicted in generated pixels; add an independent image-quality review gate if needed.
- [ ] Measure exclusion rates for real saved Word Sets and tune explainable category policy without admitting abstract or idiomatic answers.

## R706 managed native integration acceptance (2026-11-28)

- [x] Move AI and speech HTTP handling into services and retain the image service boundary.
- [x] Register NativeAi, NativeImage and NativeSpeech in setup.rs and inject through State in Tauri commands.
- [x] Introduce typed AI request and speech-operation models and typed native error handling with unchanged AI/speech IPC string error shape.
- [x] Add tests for service contracts and IPC error serialization.
- [ ] Run locked native tests and format/Clippy checks; resolve any compile errors.
- [ ] Verify Tauri AI model selection, strict schema failure diagnostics, image generation and refresh, TTS/STT capabilities, local fallback and sidecar startup.

## Practice presentation follow-up gates (2026-11-28)

- [ ] Resolve the pre-existing asset-preflight orientation mismatch: source UI and shipped Lavender dragon are horizontal, but CLI validation still expects vertical artwork. Do not replace the approved artwork to satisfy a stale validator.
- [ ] Broaden browser evidence for standalone Word Mosaics, hosted Character Hunt, all creature themes, reduced motion and keyboard-only progression. Shared compact layout and matching root/Pages/mobile plus Multiple Choice checks passed; see [the completed implementation](../archive-history/completed/2026-11-28.md).
- [ ] Broaden compact-summary evidence to mixed exercise sessions and history-save failure/retry states in Chrome and Tauri. Aggregation/missing-evidence native tests and five-round matching summaries at root/Pages passed; see [completed summary work](../archive-history/completed/2026-11-28.md#compact-session-results-and-removal-of-matched-check-icons).
- [ ] Reconcile the approved summary navigation target with current code: Practice again currently opens Setup rather than starting fresh content with the saved configuration, and the secondary action opens Browse instead of Setup. The compact-summary presentation scope deliberately leaves these flows unchanged.
- [ ] Run live audio-matching preparation, retry, playback, cancellation and URL-disposal acceptance after modularization. Source comparison confirms the extracted preparation effect retains its original dependencies, stale guards and cleanup; no live audio browser run was performed.

## Audio matching UI source candidate acceptance (2026-11-28)

- [x] Update matched local-quiz tiles to a clearly neutral, disabled appearance without selection rings or check icons.
- [x] Replace fixed sky-blue audio matching bars with theme-coloured played/unplayed waveform segments driven by the browser's audio playback progress.
- [ ] Run `cargo fmt --all -- --check`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, and affected practice tests.
- [ ] Browser-check audio prompt replay, switching prompts, match completion during playback, theme variants, keyboard flow and reduced motion in Tauri and hosted mode.

## Screenshot-driven Practice and header polish (2026-11-28)

- [x] Hide the routine success notice after results are saved while preserving actionable pending/off/failure states.
- [x] Center the practice workspace in available viewport height and make only the local quiz surface subtly translucent.
- [x] Widen the desktop header dragon without changing progress claims or image assets.
- [ ] Verify results save states, preparation centering, short viewport scrolling, opacity/contrast and dragon proportions in actual Windows Tauri and hosted browser rendering.
- [ ] Review a header-proportioned dragon asset if stretching of the existing wide artwork is visually unacceptable.

## R706 native sidecar reconnection acceptance (2026-11-28)

- [x] Return an existing healthy endpoint from Start without launching a duplicate.
- [x] Add Windows PID, process creation time, expected executable and originating Tauri instance checks before adopting a previous managed sidecar.
- [x] Surface recovered ownership in native status and Yew service Stop controls.
- [x] Preserve the refusal to stop external processes, and add external-health reuse coverage.
- [ ] Run formatting, locked `zipeek-app` native tests, Windows compilation, Clippy and WASM UI checks.
- [ ] Exercise actual unexpected Tauri crash/restart adoption, normal close, invalid/stale ownership records, port reassignment and concurrent desktop instances.
- [ ] Consider a cryptographically authenticated management handshake and Windows endpoint-to-PID verification as security hardening before broad desktop distribution.

## R706 browser speech typed API and lifecycle acceptance (2026-11-28)

- [x] Replace reflective Blob, AudioContext, MediaRecorder, microphone and playback constructors with pinned typed `web-sys` APIs.
- [x] Separate capture and playback resources and introduce typed operation kind and opaque generation.
- [x] Add a speech error enum and browser-exception classification while preserving existing Yew-facing error signatures.
- [x] Use typed HTTP, Response and WebSocket APIs and confine remaining reflection to the Tauri and worklet integration boundaries.
- [x] Add pure-state and typed-error regression tests; document the lifetime and resource-cleanup contract.
- [ ] Run `cargo fmt --all -- --check`, locked browser crate tests, wasm32 build, Clippy and affected Yew builds; correct any errors before acceptance.
- [ ] Browser-test microphone permissions, cancellation during acquisition, repeated recordings, waveform progress, TTS reload, live worklet and socket teardown and Tauri IPC speech support.

## R706 service factory architecture acceptance (2026-11-28)

- [x] Create `crates/zipeek-services` as a workspace member and add its locked path dependency to `zipeek-web`.
- [x] Move IPC command types, error mapping, shared invocation, desktop events and native capability adapters out of the Yew frontend.
- [x] Add factory-selected runtime and newtype wrappers for native process, database, AI, image and lifecycle capabilities.
- [x] Replace Yew Tauri bridge imports and rename the environment platform flag to `is_desktop`.
- [ ] Run `cargo fmt --all -- --check` and `cargo test --locked -p zipeek-services`.
- [ ] Run `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown` and `cargo clippy --locked -p zipeek-web --target wasm32-unknown-unknown -- -D warnings`.
- [ ] Verify hosted database/speech/AI/image behavior and desktop native database, Settings process start/stop, service recovery, image, AI and shutdown event delivery in actual Windows Tauri.
