# R818 WIP: Android CLI consolidation

Baseline: `zipeek-R818-WIP-android-build-automation-20261213-115450.zip`. Delivery: `zipeek-R818-WIP-android-cli-consolidation-20261213-120347.zip`. Limited-toolchain source continuation; latest Android build automation checkpoint preserved.

- All six Android cargo-make tasks depend on `release-cli-build` and invoke the host executable directly. The pedagogy worker had the same nested Cargo pattern; its Make task and Windows/Pages CI entry points now use a separate host build and executable invocation. Existing desktop frontend already uses the direct executable. No global conversion of Cargo run tasks that do not spawn builds.
- Android command-specific discovery: ADB listing uses only SDK platform-tools; probe builds require the NDK and Rust target but not CMake, Git or ADB unless deploying. Shared target-specific child environment, explicit authorized device selection and ARM64/API 28 admission before cross-compilation; serial is retained throughout deployment.
- OS file lock serializes same-workspace preparation, import, verification and probe workflows. Lock file remains on disk; the handle releases on process exit. Unique staging and download paths avoid publishing interrupted downloads. No automatic deletion of previous prepared libraries or unverified FTS checkouts. FTS cache records the tracked patched-source fingerprint and rejects unexpected changes/untracked files. Interrupted initial FTS configuration may require moving the build directory aside. Build provenance records pinned tool/engine/extension and profile; `--jobs` supports a positive parallelism override. Import metadata remains local integrity evidence, not upstream attestation.
- ELF checks include AArch64, LOAD alignment and bounds, nonregular/empty file rejection and native dependency allowlist checks before probe compilation and after source builds. Improved cache diagnostics, single manifest validation on reuse, retained original error if staging cleanup fails. Added regression sources for lock lifetime, device selection, ABI/API, ELF bounds and dynamic dependencies. No dependency, lockfile, database schema, dataset or application-runtime change.
- Actual checks: baseline inventory preservation, source diff review, TOML and changed YAML parse, direct-executable task dependency/argument assertions, ZIP CRC, byte equality, root layout, UTF-8 filename flags and static filename syntax. Cargo, rustc, Rustfmt, cargo-make, Android NDK and ADB unavailable in this session; compiler, formatting, lint, regression, native archive acceptance and device acceptance are deferred. Run `cargo fmt --all`, `cargo test --locked -p zipeek-cli android::`, `cargo clippy --locked -p zipeek-cli --all-targets -- -D warnings`, `cargo make android-check`, import the prepared libraries via the direct executable, `cargo make android-probe-run`, and `cargo make pedagogy-worker` on the receiving machine. Native unpack acceptance remains required per release naming specification.
- Remaining limitations: lock is workspace-local and cannot fence orphaned child processes after abrupt termination or other workspaces deploying into the same device directory. FTS fingerprint is a local cache guard, not independent proof of upstream patch content. Personal database, WAL, real dictionary, Android runtime capabilities, Tauri generation and APK packaging remain outstanding. Previously supplied standalone Neo device results do not validate the new CLI. All inherited outstanding gates retained below.

## Inherited checkpoint handoff

# R818 WIP: Android build automation

Baseline: `zipeek-source-0.1.0-20261213-115038.zip`. Delivery: `zipeek-R818-WIP-android-build-automation-20261213-115450.zip`. Limited-toolchain source continuation. Latest user snapshot is authoritative; no unrelated changes from previous WIP archives merged.

- Windows-host ARM64 Android CLI: pinned NDK/CMake discovery and checks, import/verify with SHA-256 and ELF alignment checks, no-clobber staging, optional pinned DuckDB/FTS compilation, Cargo probe build and ADB device/deployment commands. Reuse existing integrity helper; keep generated native artifacts under target. Explicit prepare verifies rather than downloading. No Tauri/Gradle generation or APK support yet.
- Developer standalone device probe passed 12 in-memory checks on Android 14 with native DuckDB Neo and FTS. This is not acceptance of the new CLI. The new zipeek-db example explicitly tests the dev engine version and storage setting without weakening production generator version policy. Real personal schema, persistence, WAL and dictionary compatibility remain pending. No dependencies, lockfile, schemas or data changed.
- Static validation: TOML parsing, complete baseline inventory preservation, byte equality of archive with staged source, CRC and UTF-8 filename flags, filename syntax against parser. Regression test source for ELF validation added. Cargo, rustc, Rustfmt, NDK and ADB unavailable in this environment; formatting, compiler, Clippy, tests, generated Docs, native unpack and CLI/device acceptance deferred. Run cargo fmt --all, cargo test --locked -p zipeek-cli android::, cargo make android-check, import the verified libraries, cargo make android-probe-run and the native handoff acceptance test. See docs/build-deployment/android-native-duckdb.md. Inherited outstanding gates remain.

## Inherited checkpoint handoff

# R818 WIP: Dictionary WAL recovery and disclosure compilation fix

Baseline: `zipeek-source-0.1.0-20261213-001854.zip`. Delivery: `zipeek-R818-WIP-dictionary-wal-recovery-20261213-002953.zip`. Limited-toolchain source session; no Cargo, rustc or Rustfmt available.

- Fix the reported Yew `classes!` literal error in `zipeek-ui`. Classify dictionary attach WAL mismatch through native error, Tauri bridge, service and frontend. Explicit desktop **Remove WAL and retry** permanently removes only the recorded mismatched dictionary WAL with no backup or extra dialog; retry normal initialization on success. Reject changed candidates, nonregular files and active connections; personal data is not targeted. Uncheckpointed dictionary edits can be lost.
- Preserve the preceding recovery work: checkpoint writable dictionary and personal storage on graceful shutdown, and refuse unsafe dictionary resource copies with outstanding WALs. If an existing mismatch blocks the first build, close all database users and manually remove the specifically rejected dictionary WAL before building. No new dependencies or schema changes. The original mismatch cause is not proven.
- Static review of command names, recovery path, disclosure macro and regression source; full source inventory, ZIP CRC, root layout and UTF-8 names checked. Native unpack acceptance, compilation, Rustfmt, generated Docs and runtime tests not executed. Inherited verification gates remain outstanding. On Windows run `cargo check --locked -p zipeek-app`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, `cargo test --locked -p zipeek-native database::wal::tests`, and the native handoff acceptance command in the release naming specification. Reproduce a mismatched WAL with disposable dictionary files and verify button, retry, and personal-data preservation.

## Inherited checkpoint handoff

# R818 WIP: Proverb pronunciation enrichment (TD-027, data stage)

Baseline: `zipeek-R818-WIP-refinement-events-and-category-research-20261212-233429.zip`. Delivery: `zipeek-R818-WIP-proverb-pronunciation-enrichment-20261212-235745.zip`. Limited-toolchain source/data continuation.

- Enriched all 3,035 nonempty proverb source rows with canonical numeric `pinyin`, tone-marked display, reading sources, segmentation and ambiguity metadata. Retain the 3,036 original logical rows, including the empty historical placeholder, and all original field values and order. Preserve the original CSV byte-for-byte in `chinese_proverbs.original.csv`. The new active source fingerprint is recorded in compiler metadata and the updated notice hash is pinned in MANIFEST.toml.
- Use existing pinned CC-CEDICT, HSK and Unicode Unihan 17.0.0, without AI, external downloads or a new build/runtime dependency. Deterministic offline Python source and quality report are supplied under `proverb-tools/`. 36 rows have unambiguous full-expression matches; 316 phrase-derived, 48 character-derived, 2,635 ambiguous-inferred; all inferred readings remain pending editorial review. No OCR/Hanzi/translation corrections, no unverified idiom-source use. Source ordinals and provenance remain stable.
- Rekey exactly 2,990 blank-pronunciation entry ledger keys and 2,990 corresponding sense keys. All numeric entry/sense identities and map sizes preserved, zero destination collisions; the reported entry 144985 and sense 217947 are unchanged. Back up and reconcile any diverged local identity ledger before replacing it. Existing learner data is not edited.
- Static validation: original CSV fields/order compared, all nonempty rows have one numeric syllable per Hanzi, one empty placeholder preserved, identity sets and key mappings checked, fingerprints and archive integrity verified. No Rust source or dependency changes; no database regeneration, compilation, tests or native unpack acceptance executed. Run `cargo make db-full` on the updated checkout after backing up the existing database and matching WAL and closing Zipeek. Runtime Browse/Practice tolerance of genuinely missing readings, correct simplified form generation and broader data quality gates remain outstanding. All inherited compiler/runtime verification remains outstanding.

## Inherited checkpoint handoff

# R818 WIP: Refinement research and Events UX (TD-021–025)

Baseline: `zipeek-R818-WIP-sentence-builder-saved-material-20261212-223142.zip`. Delivery: `zipeek-R818-WIP-refinement-events-and-category-research-20261212-233429.zip`. Limited-toolchain source continuation.

Refinement continuation: semantic category candidates are prefetched from existing glosses; POS-only queries are excluded, and supplementary category research accepts up to four terms with up to 12 deduplicated candidates and parent metadata. Category lookup diagnostics record bounded results and timing. FinalText tool sessions reserve a tool-free final request when research budgets close, including oversized unexecuted batches; successful final decisions still depend on provider compliance and remaining context/deadline. Activity shows the current attempt separately from run totals, with elapsed AI budget and direct job navigation. The dedicated Events tab separates the bounded live worker buffer from retained database events with filtering, pagination and expandable details; job details reuse the recorded event view, refresh periodically, integrate status with the headword and move internal target IDs into technical details. Shared disclosure chevrons replace browser markers. No dependency, schema, dictionary or learner data changes. Regression sources added; no tests executed. Cargo/Rustfmt unavailable; compilation, formatting, generated Docs and runtime acceptance remain outstanding. Actual inference latency and model compliance remain unmeasured.

## Inherited checkpoint handoff

# R818 WIP: Sentence Builder saved material (TD-011, partial)

Baseline: `zipeek-source-0.1.0-20261212-221526.zip`. Delivery: `zipeek-R818-WIP-sentence-builder-saved-material-20261212-223142.zip`. Limited-toolchain source continuation of Codex's compiled TD-009/010 checkpoint; previous compilation does not verify these changes.

- Correct empty FilterCollections intersections: no overlapping eligible word identities now resolve to no session vocabulary, never an unrestricted dictionary query.
- Portable PracticeMaterial owns an independent built-in or saved Sentence Builder source. Existing profiles and sessions default to built-in; mixed Translation/Transformation selections remain independent. Reuse the shared searchable Sentence Set picker, multiple sets, identity deduplication and shared material preview/launch policies. Saved Builder alone requires neither vocabulary nor text AI.
- Prepare saved challenges with existing bilingual validation and segmentation. Reject incompatible banks and entirely unattested character-only segmentation. Capture stable source identities, ordered tile IDs, canonical answer, shuffled bank, meaning, pinyin and explanation. Deterministic grading compares reconstructed accepted text without accepting reused tile identities. Preserve authored catalogue, reviewed alternate answers, previous built-in shuffling and tile/audio behaviour.
- Independently persist prepared Builder snapshots (up to 1,000 challenges and 1 MiB; existing session-wide storage bounds also apply). Resume retains pool and seed; replay uses the captured pool and new seed, without reacquiring saved content. Older material without the new field remains readable. No destructive migration or dependency changes.
- Regression sources cover empty intersections, repeated tiles, independent mixed material, old material defaults, snapshot storage/replay and authored UI selection. No tests executed. Cargo/rustc/Rustfmt are unavailable; compilation, formatting, generated documentation assets, native unpack acceptance and browser verification remain outstanding. AI-generated Builder and grammar-constrained generation are not implemented or exposed. Prior speech/TLS/refinement debt remains outstanding.

## Inherited checkpoint handoff

# R818 WIP: Practice Material domain consolidation (TD-009 / TD-010)

Execution profile: toolchain-enabled development. Baseline: the existing R818 workspace, including its staged and unstaged changes. Delivery: `zipeek-R818-WIP-practice-material-consolidation-20261212-221018.zip`. This is a compiler-checked WIP; runtime acceptance is not claimed.

- `PracticeMaterial` is the authoritative portable configuration in Exercises. It owns vocabulary composition, dictionary filters, personal/acquired references, individual identities, recall, sentence material/Sentence Sets, and independent transformation/narrative grammar. Exercise options and saved exercise configurations now contain behaviour only.
- Application owns canonical collection membership, bounded explicit unions, population arithmetic, vocabulary and exercise-specific minimums, and typed material failures. Preview, Summary and launch use the same inspection contract. Complete matching and eligible counts are separate from bounded preparation pools; catalogue-dependent availability remains explicitly checked by exercise preparation. Acquired usable-word minimums and acquired/recall exercise restrictions remain enforced.
- Existing profiles and active sessions restore their saved material/grammar at their existing decode boundaries, in memory, without writes or revision changes. Configuration-scoped grammar selections, captured vocabulary/sentences, generated content, scheduling and replay remain intact. Ordinary saves emit one current representation. No destructive conversion, storage reset, new dependency, dependency upgrade or dictionary change.
- Material consumes the portable model and one keyed asynchronous resolution result. Shared MaterialPicker, accessible controls, icons, chips and pagination remain in use. Obsolete parallel collection-readiness checks and the superseded acquired-material preparation adapter were removed.
- Portable regression sources cover overlapping collections, union/intersection, below-minimum intersections, unavailable identities, empty collections, bounded membership, large query-backed selections, mixed requirements, profile restoration, active-session restoration and replay. A stale native HTTP regression tuple access was corrected to the existing named `body` field so native test targets compile.

Checks actually completed:

- Native all-target compilation: Core, Exercises, DB, Application, Native, Tauri App and E2E (`cargo check --offline ... --all-targets`).
- WASM all-target compilation: Core, Exercises, DB, Application, Services and Web (`cargo check --offline --target wasm32-unknown-unknown ... --all-targets`).
- Native Core/Exercises/Application test binaries built using `cargo test --offline -p zipeek-core -p zipeek-exercises -p zipeek-application --no-run`.
- `cargo fmt --all` executed. Unrelated pre-existing formatting was preserved; direct Rustfmt checks cover all affected Rust files. No wildcard imports or unused-import diagnostics in affected source.
- Docs catalogue/search regenerated and source assets validated with the native CLI. Source diff whitespace checked. Existing baseline dead-code, unused-dependency and TLS deprecation warnings remain; no blanket suppressions added.

No unit, integration or E2E tests were executed, as requested. Browser/desktop interaction, native archive unpack acceptance and inherited runtime gates remain unverified. Compilation does not establish runtime acceptance. Logs remain under `target/td009-*-final.log` locally and are excluded from the source archive.

The archive contains the complete source tree and this root handoff, with generated assets, binaries, models, caches and personal learner notes excluded. The existing untracked learner-notes file is retained in the workspace. Root layout, source inventory, byte equality and ZIP integrity are checked separately from native unpack acceptance.

## Inherited baseline handoff

The following existing notes are retained as baseline context. Their outstanding runtime gates are not superseded by the focused compilation above.

# R818 WIP: Speech cache persistence and inspector

Baseline: `zipeek-R818-WIP-composable-practice-material.zip`. Limited-toolchain source checkpoint; no tests executed.

- Preserve cache-key metadata and explicit pending/persisted/failed/disabled/missing states in the bounded memory cache. Surface disk initialization, backend fingerprint, FLAC codec stage and filesystem operation errors. Failed/orphaned pending writes retry on later memory hits after a 30-second cooldown; missing files are reconciled and can be persisted again. Explicit retry flushes eligible resident audio without inference, retaining existing request leases and exclusive destructive maintenance. A startup failure still requires correcting the cause and restarting. No durable pending-write journal.
- Speech Cache settings displays searchable resident audio rows, backend, human-readable duration, state, reason, filename, retry and exact original WAV playback/export. New trusted digest-only cache audio operation is supported by native and browser adapters with bounded response; no arbitrary file reads, new origin permissions or generation on playback/export. Status response limit is 64 KiB and the memory limit remains 20 entries/32 MiB. Existing FLAC namespace and disk budget retained. Full disk indexing and individual deletion remain outstanding.
- Reject Qwen gross short-input duration outliers (1–4 non-whitespace characters, over 8 seconds) before caching; older outliers are not used for ordinary pronunciation and remain inspectable. This heuristic does not diagnose the actual reported clip or the 20-memory/2-disk discrepancy. No forced regeneration, automatic deletion, dependency or dictionary/certificate changes.
- Updated portable/native regression source for state/identity, retries and validation. No frontend unit tests. Rebuild matching speech sidecar, desktop and WASM frontend because cache wire contract changed. Existing resident audio in the currently running service cannot be transferred by this source update; avoid clearing it until done investigating. Cargo/rustc/Rustfmt unavailable; compilation, formatting, generated Docs, native unpack acceptance and runtime checks remain outstanding. No tests executed. Previous checkpoint verification gates remain outstanding.

Static checks: changed-source/call-site review, Cargo manifest and lockfile parsing, source inventory and ZIP integrity/byte verification. No dependency changes.

## Previous checkpoint (historical)

# R818 WIP: Composable Practice material

Baseline: `zipeek-R818-WIP-practice-material-sentence-builder.zip`. Source-only checkpoint; no test execution.

- Replace mutually exclusive vocabulary tabs with dictionary filters, searchable personal/acquired collections, individual dictionary words and recall selection. Explicit Union (OR) and Filter selected sources (AND) semantics preserve dictionary filter group rules and deduplicate canonical identities. Retain query-backed dictionary candidates and a maximum 1,000 explicit word IDs. Existing acquired/recall exercise restrictions remain.
- Shared icon-labelled combobox, removable chips, keyboard navigation, bounded results and compact pagination for collection, category, individual word and Sentence Set selection. Category rows include parent labels; individual search uses existing dictionary autocomplete. Debounced asynchronous count is before exercise-specific and learner exclusions, not a guarantee of per-round availability. Existing grammar picker remains separate.
- Multiple Sentence Sets merge by sentence identity within existing snapshot validation. Saved profiles and single-source sessions retain backward-readable formats; new composition fields require the updated application. Internal navigation is Material (legacy DOM selector retained). Grammar option serialization and authored Sentence Builder remain unchanged.
- Updated Application regression sources and E2E selectors; no tests executed. Cargo/Rustfmt unavailable; compiler, visual and functional verification remain outstanding. No dependency, schema, dictionary or certificate changes.

## Previous checkpoint (historical)

# R818 WIP: Practice material and Sentence Builder UX

Baseline: `zipeek-R818-WIP-refinement-observability.zip`. Limited-toolchain source checkpoint; no test execution.

- Exercise material planning distinguishes authored sentence exercises from vocabulary-driven generation. Sentence Builder, Fill in the Blank, Audio Dictation and Spot the Mistake no longer require dummy vocabulary or sentence sets. Launch/replay validation uses the material plan; mixed sessions retain required sources. Sentence Builder remains authored and deterministic.
- Material now owns sentence collection and grammar selectors. Generate from vocabulary and Sentence sets are separate modes; saved mode selects all saved sentences or a named collection. Grammar patterns move out of Configure for Transformation and narrative exercises, with independent selections and typed material edit actions. Existing saved profile/session grammar fields retain their wire format. Summary describes selected material. No new dependencies or database schema changes.
- Builder/compact word-bank presentations omit visible reorder arrows; guided standalone translation retains them while editable. Pointer drag/drop, keyboard arrows, tile click and grading are preserved. Optional tile pronunciation on successful addition and full sentence audio in final feedback default off and are backwards-readable via serde defaults. The speech hook tracks owned playback and cancels it when leaving the exercise. No correct-answer audio during unresolved retry. No AI generation added to Sentence Builder.
- Updated portable material/codec tests and existing E2E source journeys for material selection, icon-free keyboard reorder and optional audio. No frontend unit tests added. Rust toolchain unavailable: compilation, Rustfmt, generated Docs and visual/runtime acceptance outstanding. Rebuild matching desktop/frontend. No dictionary, certificate, dependency or personal-data regeneration required.

Validation: static source/call-site review, manifest and lockfile parsing, source archive inventory and ZIP CRC/byte verification only. Existing TLS/refinement verification gates remain outstanding.

## Previous checkpoint (historical)

# R818 WIP: refinement execution diagnostics and observability

Baseline: `zipeek-R818-WIP-refinement-dashboard-20261212-201533.zip`. Source-only limited-toolchain checkpoint; compilation, formatting, generated Docs and runtime acceptance remain outstanding. No tests executed.

- Initialize shared native logging during Tauri setup; default JSONL daily rotation in app-local logs with 14-file retention. Existing logging environment overrides remain available. Debug desktop Logs tab reads a bounded tail from the newest default app log with live polling and severity/text filtering; not a full log archive/export or sidecar log aggregator.
- Configurable next-run AI tool session deadline (60–1800 seconds, default 600), active elapsed/budget display, structured attempt and stage diagnostics, durable failure-context event, supplementary provenance on final model failure, clearer pause reason including last target and attempt. Existing per-request limits and three-failure circuit breaker retained; authentication and rejected requests pause early, busy/unavailable retry later. Full readiness-aware recovery remains open.
- Model proposal contract v2 removes entry identity and revision from generated output; deterministic application mutation builder attaches known identity, still rejects unrelated senses and unsupported evidence, retains atomic revision validation at commit. Regression source covers semantic proposal, supplied identity rejection and stale revision rejection.
- Full-width job details replace side drawer, preserve list state, format durations and structured failure context; errors displayed inline. Shared duration formatter also used by provider lookups. Baidu response mismatch reports bounded envelope shape; actual upstream response still needs diagnosis. No provider permission changes, guessed response parsing, or raw provider payload capture.
- New internal dependencies use existing workspace pins (`zipeek-app` to `zipeek-logging` and `tracing`, native refinement to `tracing`); lockfile dependency edges reconciled statically. No external dependency version changes, schema changes, dictionary regeneration, certificate regeneration, landing-page changes or learner-data changes.

Validation: static source/call-site review, manifest and lockfile parsing, archive inventory and ZIP integrity only. Rust compilation, Rustfmt and runtime checks not performed. The previous TLS and infrastructure verification gates remain outstanding. Rebuild matching desktop and WASM host after stopping the current refinement worker. Preserve the operational dictionary for history.

## Previous checkpoint (historical)

# R818 WIP: dictionary refinement dashboard and admission

Baseline: `zipeek-R818-WIP-typed-image-references-20261212-195402.zip`. Source-only limited-toolchain checkpoint. Cargo, rustc and Rustfmt unavailable; no tests executed.

- One persistent queue summary across tabs; remove duplicate Activity completion/deferral totals while retaining distinct current-run diagnostics. Shared accessible state icons, compact shared pagination, immediate filters, visible-list polling while running and stale-result diagnostics. Queue summary and table remain separately queried, not atomic.
- Source-only jobs are seeded blocked and excluded from claim and retry; next initialization reclassifies unsupported legacy deferrals while preserving attempts. Existing-entry scheduling priorities and mutation contracts unchanged. No canonical entry creation or schema layout change. Removed four unused status-query projections.
- Native provider failures now cross IPC with typed failure categories and original sanitized diagnostics. Provider lookup displays inline query, elapsed time, failure detail and recovery guidance, with technical details and a current Errors entry cleared on success. Manual lookup admission and publication use the existing request scope. No automatic retry or changes to provider access rights. The actual Baidu failure in the supplied screenshot is not known without a fresh lookup.
- Regression sources cover blocked admission, legacy deferral history preservation and typed IPC failure mapping. Existing source inventory and dependency pins retained. Rebuild matching desktop host and frontend; stop the previous worker before starting the new one. No dictionary regeneration required for this change. Preserve the operational dictionary if retaining refinement history.

Validation: static source review, manifest/lock parsing and complete ZIP byte/integrity verification only. Compilation, Rustfmt, generated Docs and runtime visual/lookup acceptance remain outstanding, including inherited checkpoints. No tests executed. See dictionary editorial workflow and schema documentation.

## Previous checkpoint (historical)

# R818 WIP: typed persistent image references

Baseline: `zipeek-R818-WIP-infrastructure-batch1-20261212-175310.zip`. Approved scope is transport consolidation item 5 only. Limited-toolchain execution profile: Cargo, rustc and Rustfmt unavailable. No test execution.

- New Application `ImageSource` with validated managed UUID, external URL and legacy expired-preview representations. New generated Image Vocabulary JSON uses `image` instead of `image_url`. The generation-success transition and snapshot codec canonicalize legacy managed HTTP/HTTPS loopback URLs and preserve external endpoint identity. Loading is read-only and keeps the revision; ordinary saves persist the typed reference. Older temporary Blob URLs become recoverable expired previews; new generation rejects them. Older binaries cannot read the new JSON format.
- Web resolves the UUID against the canonical current managed HTTPS origin at render time; no persisted managed transport address, no change to question/answer or scoring data, no change to the service API, cache files, TLS/CORS, landing download, transient Discover media or non-resumable image previews. External HTTP fixture compatibility remains. No native Blob delivery, broad endpoint-policy migration or destructive data migration.
- Added Application regression sources for UUID serialization, changed managed origin, legacy URL conversion, external identity, malformed references, expired preview and session codec/revision preservation. No frontend unit tests. No dependency, lockfile, dictionary, generated asset or personal-data changes.

Static verification: changed call-site and serialization review, manifest and lockfile parsing, source inventory/byte comparison, ZIP CRC and UTF-8 filename checks. Rust compilation, Rustfmt, generated Docs, native unpack and browser verification remain outstanding, including all inherited TLS and infrastructure gates. Receiving checks: `cargo fmt --all -- --check`, `cargo check --locked -p zipeek-application --all-targets`, `cargo check --locked --target wasm32-unknown-unknown -p zipeek-web`. No tests executed. See `docs/architecture/modules/practice-session-storage.md` for the storage contract.

## Previous checkpoint (historical)

# R818 WIP: infrastructure hardening — Batch 1

Baseline: `zipeek-R818-WIP-local-ai-tls-20261212-162506.zip`. Approved source-only infrastructure batch; no dependency changes. Selected limited-toolchain execution profile; Cargo, rustc, Rustfmt and cargo-make are unavailable. No tests executed.

- Native HTTP: typed request/response and method contracts for AI, image, speech and health; bounded request/header validation, incremental response framing with size limits and support for chunk trailers; monotonic deadlines across CA lock wait, connection, TLS handshake, writes and reads. Existing external LM Studio HTTP policy retained.
- Local TLS: shared deadline-aware socket, CA-content-keyed reusable verified client configuration, bounded certificate lock acquisition, stale leaf staging cleanup and rate-limited inbound handshake rejection summaries. No trust bypass, no automatic trust-store modification and no automatic CA replacement. Leaf-pair replacement remains individually atomic rather than pair-atomic; renewed listeners require restart. Standalone speech client and TLS test helper updated to new deadline API; speech-specific response parser retained. Filesystem/CPU operations are not forcibly interruptible.
- Native service registry: extracted service definitions; one typed transition per service; epoch fencing for start/stop/shutdown and stale observations; shared status/exit observation; existing contained child ownership retained. Duplicate starts still return the existing transition error rather than spawning duplicates or waiting for the first start. HTTPS startup diagnostics corrected. Process-to-endpoint identity and runtime races remain unverified.
- Authored framing, header, deadline and transition regression cases. Existing tests adapted to the new APIs; no test execution. Landing download placement and TLS/CORS production behavior preserved; speech HTTP 429 queue admission remains outstanding.

Static validation only: archive inventory and byte comparisons, ZIP integrity and UTF-8 names, Cargo manifest/lock parsing, dependency and landing source preservation. Compilation, formatting, generated Docs, native unpack and runtime acceptance are outstanding. Suggested receiving checks: `cargo fmt --all -- --check`, `cargo check --locked -p zipeek-local-tls --features native --all-targets`, `cargo check --locked -p zipeek-native --all-targets`, `cargo check --locked -p zipeek-tts-stt-client --all-targets`, `cargo check --locked -p zipeek-tts-stt --all-targets`. No test execution in this task. No dictionary regeneration or learner-data changes required. Batch 2 (speech/media) remains unimplemented.

## Previous checkpoint (historical)

# R818 WIP: managed local AI TLS

Baseline: `zipeek-R818-WIP-landing-download-corrected.zip`. Source-only limited-toolchain session. Three production service listeners now use Rustls TLS, with shared constrained per-user CA preparation, verified native HTTP and WebSocket paths, canonical HTTPS endpoints, and explicit browser image CORS loading. No automatic trust-store modification or plaintext fallback for managed production listeners. Existing development CA trust can be reused; packaged WebView trust is explicit. Existing external LM Studio policy is separate. New internal crate `zipeek-local-tls` reuses versions already in Cargo.lock; internal dependency edges updated statically, not validated by Cargo. Existing fixture-only HTTP servers retained for unrelated browser suites. Speech tests and service readiness sources adapted to isolated TLS; added focused HTTPS image service contract regression. Actual browser decode/COEP and packaged runtime verification remain outstanding. Speech 429 is separate busy admission; unchanged. The landing download link remains unchanged in LandingContent, not OnboardingForm. No Rust compiler, formatter or test execution available. Rebuild all sidecars, host and frontend together; no dictionary or learner-data changes. See `docs/architecture/local-service-tls.md` for rollout and trust details.

## Previous checkpoint (historical)

# R818 WIP: landing download placement correction

Moved the official Pages download action from OnboardingForm to LandingContent, below Get started. It is available independently of database readiness, omitted during onboarding and after entry, and continues to use the exact official HTTPS deployment policy and general GitHub Releases URL. Updated E2E assertions and owning documentation. Existing test target names are retained for compatibility with the prior handoff commands. No Rust compiler or tests available; source-only WIP.

TLS migration remains outstanding: all three sidecars currently serve plaintext HTTP, native clients use raw TCP, and the image bridge reconstructs an HTTP URL. The required migration must cover certificate provisioning, TLS listeners, native clients, readiness checks, browser CORS media loading and WSS where applicable. No transport changes in this archive.

## Previous checkpoint (historical)

# R818 WIP: official Pages onboarding download

Archive: `zipeek-R818-WIP-onboarding-download-20261212-155735.zip`. Baseline: `zipeek-source-0.1.0-20261212-154327.zip` (user-supplied Codex source snapshot). Limited-toolchain source session; approved scope is review of the cleanup and implementation of the deployment-aware onboarding download, with test authoring but no test execution.

## Review of the incoming Codex snapshot

Compared with the original `zipeek-source-0.1.0-20261212-150632.zip`, the incoming snapshot changed 1,114 Rust files, 12 Markdown files and two Cargo manifests; no file additions or removals and no Cargo.lock change. Migrated implementation invariants are now recorded in the owning architecture, dictionary and learning documentation. The two manifest changes add existing Web API features (`ClipboardEvent`, `MediaQueryList`) to Browser graphics and the existing `serde_json` dependency to Native speech. The original current-state and release handoff were byte-identical; no new compiler logs or verification evidence were supplied. The cleanup removed detected Rust comments, but the simple named-import inventory still contains 1,089 consumer wildcard statements in the incoming snapshot (including 673 Yew preludes, 347 `super::*`, 51 Thirtyfour preludes); the updated coding standards explicitly permit selected short namespaces, established preludes and scoped test imports. Counts are lexical, not a compiler-resolved list of violations. Strict import normalization remains incomplete. This is a targeted static review, not a proof of correctness for all 1,114 changed files.

One concrete portability regression was identified and corrected: the Windows-only process extension trait moved out of its `cfg(windows)` scope in the E2E server harness. Both Windows and Unix process extensions are now imported at module scope under the appropriate target guards.

## Implemented at source level

- The first-visit onboarding form renders a secondary Download Zipeek anchor below Start only at the official HTTPS hostname `jozefpodlecki.dev`, default port and `/zipeek` path boundary, excluding desktop. Query parameters and hash routing do not affect the policy. Location errors hide the section. The destination is the general `https://github.com/Jozefpodlecki/zipeek/releases` page, opened in a new tab with `noopener noreferrer`. The section is omitted entirely on other deployments and outside onboarding. No changes to consent, readiness or preference persistence.
- Application owns the portable eligibility policy and release constant; Web owns the existing runtime/location adapter and presentation. The portable unit test contains 16 table-driven cases. No frontend unit tests or production test overrides.
- A focused E2E target `onboarding_download` has separate local-root and local-Pages absence scenarios, and an opt-in positive scenario for the real eligible browser origin. The positive harness serves the same locally built Pages assets from a loopback HTTPS fixture, with an ephemeral OpenSSL certificate, browser-only hostname mapping, denial of other DNS names and a certificate SPKI pin. It verifies a fixture-only endpoint before navigation. No global host/trust changes or live release navigation. The positive case checks origin, visible semantic anchor, destination, external-link attributes, keyboard navigation, theme/consent interactions and onboarding completion. Chrome/OpenSSL 1.1.1+ are required only for that opt-in scenario. Actual origin simulation and secure-context behaviour have not been executed.
- Updated owning Web shell, crate ownership, learner and E2E documentation, and current project state. No manifest, lockfile, canonical dictionary, personal-data or generated asset changes relative to the Codex input. Rebuild frontend; inherited sidecar/host gates remain outstanding. No db-full or audio-install required specifically for this feature.

## Verification and remaining gates

Static inspection of call sites, deployment policy, harness registration and target guards; lexical Rust comment scan (2,328 Rust files, no detected source or documentation comment markers); parsing all 36 Cargo manifests; byte comparison of all manifests and Cargo.lock with the input; Node syntax validation of the changed Pages fixture (`node --check`); archive inventory, byte, integrity and UTF-8 path checks. No Cargo, rustc or Rustfmt executables available. No Rust compilation, Clippy, unit/integration/E2E tests, application/browser startup, generated Docs or native unpack acceptance performed. Source implementation is WIP, not compiler-verified. The input snapshot excludes the generated dictionary and build assets needed for actual browser execution; prepare the documented prerequisites before running E2E.

Receiving compile-only checks: `cargo fmt --all -- --check`, `cargo check --locked -p zipeek-application --all-targets`, `cargo check --locked --target wasm32-unknown-unknown -p zipeek-web`, and `cargo check --locked -p zipeek-e2e --test onboarding_download`. Reconcile any failures from the incoming cleanup. Future focused test commands are in `docs/testing-quality/e2e/shell.md`; do not execute them during the current compile-only scope. Functional acceptance, positive-origin fixture compatibility and all inherited gates remain outstanding.

## Inherited source handoff and unresolved gates

# R818 WIP: AI generation reliability continuation

Archive: `zipeek-R818-WIP-ai-generation-reliability-20261211-225224.zip`. Baseline: `zipeek-R818-WIP-visual-representation-design-20261211-224044.zip`. Limited-toolchain source session.

## Implemented at source level

- Distinct AI core InvalidResponse and OutputLimit errors, mapped to the existing shared protocol through buffered HTTP, SSE and realtime. Native IPC retains the typed contract. HTTP diagnostics distinguish invalid responses from service unavailability; Web presentation differentiates transient generation failures from unavailable services.
- Existing native JSON Schema constraint retained. Built-in validation reports first failing schema path; malformed JSON reports line, column and category; generic schemas retain protocol validator reasons. Server logs schema name, content bytes and failure reason, without generated passage content. HTTP logs prompt bytes, output budget, first observed output latency, reasoning characters and duration. These are not tokenizer counts or actual GPU benchmarks.
- Practice traces classify typed invalid responses as model response validation and use existing bounded retry admission for applicable exercises. Cancellation, transport, deadline and output-limit errors are not admitted to this retry path. Saved transformations and image scenes retain their separate bounded loops. Story Builder and Transform Sentence record schema, prompt byte length and output budget in debug logs.
- Align native HTTP clients to the existing 300-second shared completion deadline. Native socket response deadline and reqwest overall deadline are not identical end-to-end timers. Browser HTTP timeout enforcement and separate realtime deadline policy remain outstanding. No new dependency, manifest or lockfile changes.
- Regression sources cover invalid-response HTTP and SSE propagation, schema path, diagnostic classification and retry budget. No actual Qwen generation or measured inference performance; invalid JSON cause in the supplied screenshot is not established beyond reported validation failure.

## Deferred work and verification

Discover service readiness/recovery needs shared service coordination without redundant polling or suppressing cached images; unchanged here. Generic schema validation paths, actual token usage, targeted repair prompts, visual vocabulary pagination, visual representation schema implementation, Practice host decomposition and runtime acceptance remain outstanding. No canonical dictionary or personal-data changes, migrations, db-full or audio-install required. Rebuild AI sidecar, native host and frontend together. Cargo, rustc and rustfmt unavailable; no compilation, tests, Clippy, runtime, generated Docs or native unpack acceptance claimed. Static inventory, source byte, Cargo manifest, lockfile and ZIP checks performed for this checkpoint; inherited gates below remain open.

## Inherited checkpoint and unresolved gates

# R818 WIP: sense-level visual representation design

Archive: `zipeek-R818-WIP-visual-representation-design-20261211-224044.zip`. Baseline: `zipeek-R818-WIP-settings-ux-practice-diagnostics-20261211-222445.zip`. Limited-toolchain source session; documentation-only approved design checkpoint.

## Approved design

- `docs/dictionary-data/schema/visual-representation.md` owns the proposed normalized DDL, versioned representation methodology, sense-level subject and interpretation, confusability families, review/provenance/fingerprint validation, canonical compiler/interchange workflow and strict query-time ZDF filtering before limits. Existing `visual` metric remains authoritative, independent of representation kind. Initial proposed assessment threshold is reviewed sense-specific scores 1–3 with standalone reviewed representation and compatible distractors. Discover keeps contextual illustration.
- Added navigation and cross-links from schema, difficulty, compiler, vocabulary selection, Practice foundation and current state. Reconciled outdated difficulty framework status with present protocol, compiler and database projection source. Actual coverage remains unknown.
- No active DDL, schema version, wire contract, source code, generated assets, dependencies, lockfile or personal data changes. This is an approved design specification, not implementation of new tables or query behavior. The existing image sampling limit and Transform Sentence timeout remain unchanged. A coordinated implementation and classified corpus are required before the strict policy cutover; regenerate dictionary assets using the prescribed workflow at that point, without migrations.

## Verification and handoff

Static inspection of current DDL, protocol, compiler and exercise eligibility, new/changed documentation link checks, complete archive inventory/source-byte comparison, all Cargo manifest parsing, manifest/lockfile comparison and ZIP integrity/UTF-8 header checks. Cargo, rustc, Rustfmt and DuckDB Python module unavailable; no executable DDL, build, runtime, generated Docs or native unpack acceptance claimed. No rebuild, db-full or audio-install required for this documentation checkpoint. Inherited source and acceptance gates below remain open.

## Inherited source checkpoint

# R818 WIP: Settings UX and Practice preparation diagnostics

Archive: `zipeek-R818-WIP-settings-ux-practice-diagnostics-20261211-222445.zip`. Baseline: `zipeek-R818-WIP-browser-speech-ownership-20261211-212631.zip`. Limited-toolchain source session.

## Implemented at source level

- Language AI provider selection immediately persists and highlights the saved choice; remembered external endpoint/model restore, validated blur commits and model dropdown selection replace the standalone Save action. API keys remain in session memory. Native service lifecycle remains explicit.
- Compact model presentation, path disclosure/copy and conditional running-model display; contextual service controls and Settings presentation cleanup across image, external services, speech, appearance and exercises. Shared text-field blur support. Existing browser regression sources updated for automatic persistence.
- Correct misleading Word Set terminology in assessed image preparation. Report sampled pool size, visual candidate count and required grid size; capture actual selected subjects/distractors and Transform Sentence vocabulary/grammar in bounded, secret-redacted failure diagnostics. Context is optional and cleared on skip with the existing response cleanup.
- No dependency, grading, dictionary, migration or deadline changes. The bounded dictionary sample still needs a dedicated eligibility-aware selection review; the 180-second AI timeout needs local inference investigation. Live preparation progress, broader settings and Practice host decomposition remain outstanding.

## Verification and handoff

Static source review, changed call-site search, Cargo manifest parsing, manifest and lockfile byte comparison, ZIP integrity, inventory, source byte and UTF-8 header checks. Cargo/rustc/rustfmt unavailable; native/WASM compilation, tests, Clippy, browser acceptance, generated Docs and native unpack acceptance remain pending. Rebuild frontend and retain inherited sidecar/host gates. No db-full, audio-install or model downloads required.

## Inherited checkpoint and unresolved gates

# R818 WIP: browser speech resource ownership

Archive: `zipeek-R818-WIP-browser-speech-ownership-20261211-212631.zip`. Baseline: `zipeek-R818-WIP-ai-failure-continuation-20261211-204347.zip`. Limited-toolchain source session. Previous Codex AI protocol work, typed AI failure continuation, FLAC encoder and reconciled lockfile are retained without further dependency changes.

## Implemented at source level

- Ordinary playback and local speech share a scoped `PlaybackMedia` resource and completion listeners. The owner detaches its audio element before the URL is revoked; cancellation and drop cannot clear a replacement playback slot. Prepared speech owns immutable reference-counted Blob data, waveform and duration instead of a manually transferred URL. Matching and Record reference preparation retain their existing limits and provider behavior.
- Split local speech into focused capture, playback, prepared-audio and synthesis modules, retaining the existing operation lease, trusted origins, transport and public capability facade. Move existing generation/origin regressions into their owning module; preserve waveform regression coverage. Remove redundant comments and use direct owning-module imports in touched code.
- Matching and Multiple Choice share abortable preparation and pending playback starts. Record uses the existing RequestScope for synchronous operation admission and stale completion rejection. Both quiz and Record consume generation-specific `SpeechPlayback` handles, eliminating globally addressed playback progress and seeking. Prepared audio and discarded results release naturally through ownership. Record's explicit cancellation and generic speech fallback still use the existing service cancellation contract.
- Browser microphone acquisition checks generation after permission and context resume; stale resume cannot release a newer capture. Recorder callbacks are registered in owned state before start, deadline callbacks verify generation, failures detach handlers and release capture, and final owner drop releases resources. No new persistence, schema, grading, model or service-wire change.
- Update owning browser speech/crate documentation and current project state. Preserve existing direct-DOM infrastructure and UI controls. The continuation does not implement speculative prefetch, additional pronunciation scoring, new dependency edges or legacy cache migration.

## Remaining work in this area

Physical microphone and playback acceptance, pending browser permission behavior, missing browser stop events, shared service-wide resource coordination, reference preparation cancellation, export URL lifetime, remaining capture decomposition and provider-side cancellation require further verification or work. Broader service lifecycle, Practice session host decomposition and the remaining technical debt audit are not completed by this checkpoint.

## Inherited WIP gates

Retain all baseline implementation and unresolved requirements in `docs/project-management/current.md`. Multimodal Discover, Multiple Choice and Sentence Translation still require compiler/runtime acceptance; durable/model-aware image caching and retention, visual semantics, polyphonic reading validation, equivalent nonvisual assessment, replay, image/listening/Matching migration, responsive placement/accessibility, optional image timing, resource groups and GPU residency remain unresolved. Discover sentence mode and broader capability/error UI remain outstanding. No new speculative Discover generation. Preserve the supplied baseline's historical Codex compilation/browser/Docs/native-unpack evidence as historical only, not validation of newer checkpoints. Earlier reported simulator warning lacks source detail; existing formatting/Clippy issues remain open. Prior persistence/recovery, authored sessions, Matching replay, pointer interaction/review geometry, AI retries, service/FTS/storage/OPFS/SQL/onboarding, physical speech, Windows sidecar containment/CUDA/packaging/updater, generated Docs and full browser/desktop gates remain outstanding. AI Tutor is deferred.


Broader service lifecycle consolidation, browser speech resource ownership, Practice session lifecycle, further import/comment/markup audit and provider-side cancellation remain follow-ups. This increment does not claim the complete approved batch 5 scope is finished. No Codex build logs supplied; no acceptance inferred from the source or resolved lockfile.

## Verification and handoff

Source review and call-site search, all workspace Cargo.toml files parsed, unchanged dependency manifests and Cargo.lock, full source archive byte comparison and ZIP integrity/path/UTF-8 checks. Cargo, rustc and Rustfmt unavailable; compilation, feature isolation, Rustfmt/Clippy, regression execution, generated Docs and runtime acceptance deferred. Rebuild the frontend; inherited AI sidecar/native host and speech-sidecar rebuild requirements from the previous checkpoint still apply. Verify browser audio-only and local-speech feature profiles, WASM web build, quiz audio replacement/unmount, Record playback seeking and target switching, microphone permission/start/error/discard/restart and inherited service/AI gates. No db-full, audio-install or new models required. See docs/build-deployment/commands.md and docs/testing-quality/acceptance/testing.md.
