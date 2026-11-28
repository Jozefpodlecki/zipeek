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
