# Language-aware AI and plugin boundary

Status: partial source implementation; acceptance pending.

The optional speech gateway and Android native pairing path are implemented using the existing crates and pinned dependencies. This slice retains loopback inference, independent gateway identity, revocable persisted grants, bounded routing, encrypted client credentials and semantic speech IPC. Other remote AI/image/STT capabilities, discovery and the broader acceptance matrix remain open. See [remote providers](../architecture/modules/remote-ai-providers.md); exact gateway/device evidence belongs in the root handoff.

Closure review: persistent diagnostics and the optional desktop service-startup setting do not complete this package. Independent language-plugin registration, configurable source/explanation/translation language dispatch and the acceptance matrix below remain open. Keep this task active until those requirements and the remaining packaged/model runtime checks pass; remove and replenish it only after full acceptance.

Generic assessment validation and registration types exist; `sentence_assessment/registration.rs` exports the Mandarin/English implementation registration selected by the executable product. Generic evidence is now represented and persisted as described in 03–05. Independent plugin registration and non-Mandarin provider capabilities are not complete.

The executable product composition now supplies sentence-assessment registrations through the existing AI capability feature. There is no protocol-owned default product registry. Requests retain the selected executable capability for prompt/parse validation; invalid/duplicate registrations fail product initialization, and unsupported or ambiguous source capabilities fail before transport. Empty registrations permit unassessed saving. The current product still supplies only Mandarin/English; configurable language-pair selection and independent language-plugin contribution integration remain open.

## Dependencies

02–05

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-ai-protocol/src/sentence_assessment/`, `zipeek-core/src/material/`, plugin crates and AI service consumers.

## Implementation

Complete independent plugin registration/composition and configurable explanation/translation language dispatch. Audit generic consumers for Mandarin-specific constructors and assumptions; verify unsupported requests fail before provider calls. Complete pronunciation/translation provenance dependencies and saved exercise capability dispatch. Retain generic validation separate from Mandarin prompts, Han admission and Pinyin validation.

## Acceptance criteria

Mandarin behavior retained; non-Mandarin fixture validates without Han/Pinyin; unsupported capabilities fail clearly; malformed provider output rejected.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Detailed remaining-work contract

**Objective:** Make assessment capabilities product-composed and language-aware while preserving generic validation.

### Owning specifications

- [registration.md](../architecture/plugins/registration.md)
- [dependency-boundaries.md](../architecture/plugins/dependency-boundaries.md)
- [product-composition.md](../architecture/plugins/product-composition.md)
- [plugin-policy.md](../project-management/decisions/plugin-policy.md)

### Verified source entry paths

- `crates/zipeek-ai-protocol/src/sentence_assessment/registration.rs`
- `crates/zipeek-core/src/material/analysis.rs`

### Implementation sequence and requirements

1. Verify product-composed MANDARIN_ENGLISH registration, consumers, plugin manifests and existing feature edges; complete configurable language-pair and independent plugin contribution admission within the established composition boundary.
2. Resolve requested source, explanation and translation languages against registered capabilities before invoking transport; unsupported combinations return an explicit failure.
3. Keep generic identity and evidence validation independent of Mandarin prompt and Pinyin checks; route saved exercise capabilities through the same admitted product composition.

### Acceptance test matrix

- [ ] Existing Mandarin/English request.
- [ ] generic non-Han fixture.
- [ ] unsupported language pair with zero provider calls.
- [ ] malformed response.
- [ ] omitted-plugin build and unavailable saved capability.

### Scope, decisions and closure

No new production language provider, plugin dependency or capability identifier without approved scope; resolve interface choices against plugin policy. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.

## Cross-service task: persistent AI service diagnostics

Status: implemented source with logging tests and release compilation. All three production executables create separate default JSON files concurrently across restarts, with daily rotation, fourteen-file retention and retained guards. Speech/image HTTPS lifecycle checks pass; loaded AI runtime requires an available GGUF checkpoint, and packaged Tauri acceptance remains open. See [persistent diagnostics](../architecture/modules/ai-service-logging.md) and [speech loudness](../architecture/modules/speech-loudness.md). This partial task remains active with the language/plugin requirements above.

### Source entry points and owning specifications

- `crates/zipeek-logging/src/lib.rs` and its existing tests.
- `crates/zipeek-ai-server/src/main.rs`, `crates/zipeek-tts-stt/src/main.rs`, `crates/zipeek-image-server/src/main.rs`, their manifests and managed-service launchers.
- [AI server](../architecture/modules/ai-server.md), [TTS-STT](../architecture/modules/tts-stt.md), [managed services](../architecture/modules/tauri-managed-services.md).

The initializer reuses `init_with_default_file`; default destinations are user-local and independent of the working directory. The managed launcher inherits the environment and retains its bounded console tail. Subprocess tests cover concurrently separate default service sinks from an isolated working directory, restart append/flush, console output, explicit file/text/filter/per-run overrides and unusable destinations. Retention pruning preserves other services' files. Production speech HTTPS checks verify byte-identical uncached, memory and disk audio across restart, with authenticated shutdown and flushed debug logs excluding the test text. Image executable checks cover placeholder requests, restart, authenticated shutdown and prompt exclusion; real SDXL and packaged Tauri acceptance remain open. These checks do not establish AI model runtime or packaged service acceptance. Speech diagnostics retain request context through worker and cache tasks; waveform statistics and speaker-independent conservative processing are implemented without changing pronunciation sampling. Controlled local audio, cache and upstream-decoder evidence belongs in the root handoff.

### Implementation requirements

1. Reuse `zipeek-logging::init_with_default_file` with distinct service-specific paths in a writable local log directory; retain the guard through shutdown. Preserve console tracing and support existing `RUST_LOG`, `ZIPEEK_LOG_FILE`, `ZIPEEK_LOG_FILTER`, `ZIPEEK_LOG_FORMAT`, `ZIPEEK_LOG_ROTATION` and `ZIPEEK_LOG_PER_RUN` settings. Use bounded retention and rotation; document effective paths and overrides for standalone and managed launches.
2. Capture startup, model/backend and device selection, readiness, request correlation, queue/inference durations, failures and shutdown using structured tracing. Report startup and fatal errors before returning; surface file sink initialization failures explicitly. Do not silently fall back to console-only operation.
3. Replace direct diagnostic prints where appropriate; exclude raw audio, transcripts, prompts, generated content, credentials and personal data by default. Keep logs local and outside source archives. Audit dependency changes and obtain approval before modifying manifests or lockfile.
4. Update owning service documentation and launcher configuration consistently; do not create independent logging implementations.

### Acceptance test matrix

- [ ] Each AI service creates a distinct persistent log without logging environment overrides, in standalone and managed launches.
- [ ] Startup, request success/failure, model initialization failure and graceful shutdown are observable in files; guard flushes on shutdown.
- [ ] Console and file filtering, JSON/text, rotation, retention and per-run overrides behave as documented; unwritable destinations produce explicit diagnostics.
- [ ] Concurrent services do not collide; restart preserves diagnostic history; UTF-8 diagnostics remain readable; sensitive payloads and credentials are absent.
- [ ] Applicable compilation, service runtime tests and Docs publication checks pass before closure.
