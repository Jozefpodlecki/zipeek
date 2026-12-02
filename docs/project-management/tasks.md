## R736 canonical lexical protocol

- [x] Implement lexical domain types, identity wrappers, structural validation and Protobuf schema, including sense-specific grammar links.
- [ ] Run locked Rust formatting, compilation, Clippy and unit tests.
- [x] R737 source implementation: approved Prost codec, strict buffered JSONL, deterministic compile/export, source coverage/omission ledger, identity high-water and source/grammar/category verification.
- [ ] R737 locked Cargo resolution, Rust formatting, native compilation, Clippy, compiler/protocol tests and real compile/export/reimport with reviewed records. Initial metadata and the R740 partial editorial batch are source-verified structurally; native compiler checks remain outstanding.
- [ ] Confirm historical classification redistribution status and resolve idiom source licensing before final publication.
- [ ] Review idiom source licensing and preserve required attribution.
- [ ] Continue manually curating 1,000-entry numbered batches. R742 contains 50 entries and 92 senses; 48 reviewed and 2 pending. Continue from the first unaccounted source ordinal (CC-CEDICT 27). Generate development bundles from the partial curated corpus.
- [ ] Resolve the HSK-only pan2 gloss "to build" and historical proverb OCR before marking those two entries reviewed.
- [ ] Establish replacement workflows for the removed root-level model/grammar pinning and pedagogy generation scripts if needed.

## R735 category taxonomy

- [x] Implement explicit numeric category identities, expanded taxonomy v4, hierarchy validation, reference import, publication and transitive filter query changes.
- [ ] Locked formatting and compilation, DuckDB reference import and artifact reopening tests, regenerated database installation, and Browse/practice nested-filter acceptance.
- [ ] Subsequent manual lexical review across five source datasets and Protobuf compilation tracked under R736 and follow-up work.

## R734 Browse redesign

- [x] Implement compact search/filter/results UI, exact count pagination, separate entry route, stable viewport and existing Animato animation wiring.
- [ ] Locked WASM build, formatting, reducer/query tests, browser acceptance at root and `/zipeek/`, keyboard/focus and reduced-motion checks, and route-state restoration.
- [ ] Future, not part of this checkpoint: sense-level POS, lexical identities, classifier/abbreviation/expression relationships, JSONL editorial pipeline and Protobuf.

## R733 DB source cleanup

- [x] Remove db-gen build script, obsolete October dictionary and WebSocket diagnostic from source candidate.
- [ ] Locked compilation, formatting, category tests, dictionary regeneration and classification export regeneration for the November source.

## R732 Hanzi Writer Git object acquisition

- [x] Replace extracted stroke JSON inputs with explicit bare Git object acquisition, pinned SHA-256 validation and streaming transactional insertion. Keep source index and original notice outside the obsolete folder.
- [ ] Locked compilation, formatting and focused tests; actual upstream acquisition and offline reuse; full dictionary regeneration, logical geometry comparison and read-only reopening.
- [ ] Retain the earlier AI-server migration and E2E acceptance work below; the previous snapshot reported native checks in progress, not verified by this handoff.

## AI server mistralrs migration (2026-12-02)

- [x] Replace llama-cpp-2 implementation and backend-specific public module; preserve HTTP and binary realtime boundaries.
- [x] Use local GGUF selection, SDK JSON Schema constraints and reasoning control; retain validated completion, cancellation and bounded output.
- [ ] Native locked compilation and focused tests; downstream Tauri check; real GGUF and CUDA acceptance.
- [ ] Verify and deliver complete source snapshot with current evidence.

## E2E and coverage repair, implementation retained

- [x] Update stale Settings tests; add updater retry, export/notification, dialog focus and external service health assertions.
- [x] Expose notification reducer tests to native CI and extend export validation tests.
- [ ] Complete browser execution at root and Pages after the prioritized AI server migration. Earlier 13-test unit evidence predates the Rust upgrade; a lifetime test was added later and awaits execution.

## R731 Data crate scaffolds

- [x] Add two empty workspace packages and root lockfile entries.
- [ ] Local locked compilation of both packages.
- [ ] R737 implements the offline compiler in source; native verification and dictionary integration remain follow-up work.

## R730 Category CSV, schema separation and AI probe fix

- [x] Source implementation: Result-returning async native AI health command; pinned vocabulary category CSV and richer semantic definitions; DDL-only schema creation and transactional reference import; reference table publication and snapshot checks; classifier v8 and cache version derivation.
- [ ] Local locked compilation, formatting, database generation/installation, AI smoke and runtime acceptance.
- [ ] Run fresh fine-grained classification if new subcategory assignments are desired.

## R729 Settings UX consolidation

- [x] Source implementation: stable layout and animated navigation, themed status notices, shared confirmation dialog for reset/wipe/Word Sets/session exit, structured updater failures, Speech subtabs and existing model cards.
- [ ] Local native/WASM compilation and desktop/browser acceptance: theme contrast, stable settings geometry, modal focus/animation and deletion boundaries, updater error states, microphone and playback tests.
- [ ] Separate speech-service work for global playback rate, independent TTS provider/voice selection. Model removal remains subject to a separate storage/removal policy.

## R728 Language AI and services

- [x] Source implementation: provider subtabs, model resolution and actual launch path, shared transfer bar, external service health and endpoint configuration.
- [ ] Local native/WASM compilation, GGUF detection and startup, LM Studio health and custom loopback ports, transfer and theme acceptance.

## R727 Full exports and taxonomy v3

- [x] Source implementation: full exports, timestamped filenames, cell interactions, expired-session discard and hierarchical taxonomy.
- [ ] Local compilation, dictionary regeneration, export and UI acceptance.
- [ ] Populate new subcategories with fresh v3 classification output.

## R726 Notifications and query export

- [x] Typed bounded queue, lifetime policies, fade transitions, reduced motion, theme-aware icons and surfaces.
- [x] Shared CSV/JSON query export, native Downloads receipt and restricted reveal, browser download initiation.
- [ ] Local native/WASM compilation and runtime acceptance; check notification deduplication, hover/focus pause, queue overflow, light/dark themes, repeated exports, clipboard and folder reveal.

## Desktop app update widget and model downloads (2026-12-02)

The source implementation and focused evidence are recorded in [completed work](../archive-history/completed/2026-12-02.md#desktop-updater-and-model-downloader-implementation). The owning [workflow](../architecture/modules/desktop-updates-and-model-downloads.md) distinguishes implemented controls from remaining release acceptance. Startup plus manual checks and current-family model packs are approved; STT and Live STT share the current ASR model.

- [ ] Provision the owned release manifest endpoint and signing key/public key, enable updater artifacts through a release overlay and publish signed platform artifacts. No actual endpoint or key is embedded yet.
- [ ] Verify an actual signed installed-app upgrade, bad signatures, concurrent/late cleanup, pending result saves and Windows sidecar replacement. Run Desktop WebView and non-Windows installer/restart acceptance.
- [ ] Download each actual pinned model pack, verify real service loading/inference and confirm source/license obligations and hardware guidance. No multi-gigabyte download or model inference is claimed by the fixture tests.
- [ ] Broaden theme, reduced-motion and accessibility review beyond the focused browser flows. Reconcile existing desktop unit-test failures and unrelated formatting/Clippy/asset-validator drift in their own scopes.
- [ ] Design gated/private model authentication and storage/removal policies separately if needed; do not silently add shared credentials or delete existing models.

## R724 Ambient practice and Word Set storage

- [x] Opt-in ambient vocabulary, bounded sampling and replenishment, motion preference and side-gutter presentation.
- [x] Personal database Word Set schema, shared DTOs, native and browser repository operations.
- [x] Activation transfer, recovery marker, conflict checking, asynchronous consumers, export and backup integration.
- [ ] Local compilation, visual acceptance, transfer/recovery tests and wipe/export checks (user-owned).

## R723 Learning settings

- [x] General, Progression, Review and Data panels; activation-driven animal visibility.
- [x] Checkpointed database export and confirmed progress-only wipe on both storage backends.
- [x] Reuse supported assessment/replay preferences and persist review evidence focus.
- [ ] Local build, export/reset and responsive browser/desktop acceptance (user-owned).
- [ ] Future engine work: mastery policy controls, skill requirements and scheduled review.

## R722 Unified Sentences workspace

- [x] Unified route, modes, dictionary and grammar entry points, shared analysis and results.
- [ ] Dedicated keyboard autocomplete navigation and full contextual sentence pinyin when observations are incomplete.
- [ ] Local WASM, Tailwind, browser and provider acceptance (user-owned).

## R721 Practice shell and generation recovery

- [x] Shared stable session layout, icon actions, Pause and Exit.
- [x] Global Hanzi spacing and narrative typography, gap count and pinyin controls.
- [x] Recoverable count deviations, structured diagnostics and bounded response inspector.
- [x] Compact paused-session reminder and theme contrast.
- [ ] Local Rust/WASM, Tailwind, provider and visual acceptance (user-owned).

## R720 compact exercise controls

- [x] Compact Tailwind configuration controls, grammar picker, picture grid, selection toolbar.
- [x] Wire supported learning settings into session behavior.
- [ ] Extend authored exercise content and speech capabilities for remaining proposed settings.
- [ ] Local compilation and visual acceptance (user-owned).

## R725 reconciliation

- [x] Merge R720-R724 source changes with the user desktop maintenance snapshot.
- [ ] Local merged native/WASM build and runtime acceptance (user-owned).

## R719 frontend build fixes and Tailwind correction

- [x] Correct reported Yew class macro and select option key failures.
- [x] Migrate bespoke configuration and stroke progress CSS to Tailwind utility classes under D31.
- [ ] Local WASM compilation, Tailwind build and visual acceptance (user-owned).
- [ ] Make decomposition preparation recover safely from missing source manifest entries when verified local corpus bytes exist (separate task).

## R718 exercise configuration and grammar selection

- [x] Consolidate redundant grammar entries, add missing constructions and preserve separate course teaching content.
- [x] Add dedicated pattern pinyin, update CSV pins and shared search.
- [ ] Linguistic review of canonical catalogue and draft pinyin.

- [x] Implement multi-pattern catalogue selection and generation integration.
- [x] Introduce categorised navigation and shared configuration treatments.
- [ ] Verify native/WASM build, AI requests, persistence, keyboard and responsive UI locally.
- [x] Add grammar tables, import, artifact snapshot/copy, database-backed picker and AI selection, and picker keyboard handling.
- [x] Consolidate remaining specialised configuration controls and migrate exercise settings panels to shared primitives. HSK alignment is outside the approved scope.
- [x] Centralize exercise presentation, Quick eligibility, configuration aliases/order and service requirements in domain definitions.
- [x] Mount database-backed Grammar Explorer in active Statistics > Grammar and reuse shared catalogue loading/search.
- [x] Move grammar data to normalized filesystem CSVs and import verified files; generate offline course content from the same source.

## R717 AI Sentence Transformation and shared sentence UX (approved WIP)

- [x] Author generated transformation path, schema, validation and persistence.
- [x] Share sentence presentation across all three exercises; audit actual AI capabilities.
- [x] Author fixture and persistence regression checks.
- [ ] Run locked native/WASM builds and tests; verify configured model, failure/retry, reload, tile drag and keyboard interactions, and linguistic quality.
- [ ] Evaluate optional AI grading for unlisted valid answers.

## R716 Practice results and sentence UX (approved WIP)

- [x] Author centred summary with labelled theme-derived verdict bars and updated title.
- [x] Reuse translation word bank and shared sentence prompt/actions; add transformation reordering and authored pinyin setting.
- [x] Add persisted Settings > Exercises Hanzi size and live preview; update documentation and ZIP-only contract.
- [ ] Run locked Rust unit tests and WASM/E2E compilation, then verify all sentence modes, keyboard/drag interactions, settings persistence, short viewports and light/dark themes on desktop.

## R715 diagnostics and Hanzi UX (approved WIP)

- [x] Group diagnostics, rename Storage, consolidate storage estimates and existing inspection controls.
- [x] Share theme-derived stroke progress; remove persistent counters and preserve replay and accessible counts.
- [x] Improve Build Hanzi prompt, icon actions, spatial review and independent slot replacement; author domain regression tests.
- [ ] Run locked Rust tests and WASM compilation, then verify desktop interactions, replay and light/dark variants of every palette.

## R714 desktop build fixes and insertion tuning (approved WIP)

- [x] Correct both reported handwriting borrow-checker errors; retain typed SlotBounds correction.
- [x] Increase shared SQL insertion batch size to 2,048, independently report progress, and record elapsed time and primary-row throughput.
- [x] Add beginner dictionary regeneration walkthrough and refresh Docs index.
- [x] Correct reported Practice setup visibility and unavailable icon errors (source only).
- [ ] Run locked handwriting and database tests, WASM check, native desktop launch and same-input database timing comparison.
- [ ] Investigate pinned duckdb_neo Appender capabilities and benchmark before replacing the existing SQL insertion implementation.

## Build Hanzi corpus and Git acquisition (R713 WIP)

- [x] Author shared GitProvider and migrate Hanzi Writer checkout.
- [x] Author pinned source acquisition, graph import, spatial projection and database-backed exercise.
- [x] Replace ambiguous enclosure projection arrays with validated SlotBounds values (user-reported E0282; compilation pending).
- [x] User-reported upstream acquisition and import completed with 85,238 records, zero missing intermediate edges, 9,638 playable dictionary characters and 117,902 playable words. Exact pin inspection and final artifact acceptance remain open.
- [ ] Run Rust formatting, locked tests, WASM check, dictionary regeneration and browser acceptance.

## R711 audit remediation batch 2 (2026-12-01, source candidate)

- [x] Introduce typed image inference/worker errors without changing API-visible image job status text (#8).
- [x] Distinguish browser realtime endpoint/connect/send errors and unsupported frames from transport failures (#9).
- [x] Index grammar exact examples once instead of scanning all 550 points per sentence (#14).
- [x] Add best-effort observation inbox mutation detection (#3, partial).
- [ ] Design and implement transactional or single-writer session revision enforcement, atomic observation recording/clearing, and failure recovery (#1–#3). No atomicity claims for `localStorage`.
- [ ] Run locked Rust tests and native/WASM builds, browser WebSocket and practice session restore acceptance, and model-backed image generation.

## R711 grammar catalogue matching (approved WIP)

- [x] Add stable catalogue-point identities and conservative exact-example and explicitly curated marker-sequence matching in pedagogy.
- [x] Surface catalogue results with provenance separate from AI observations in Sentence Translator.
- [ ] Author and validate match rules for remaining catalogue points; do not infer from titles or single-character substrings.
- [ ] Run locked pedagogy tests, WASM check, and sentence translator browser acceptance; evaluate false-positive and recall rates on Chinese examples.

## R711 global Matching assessment and Practice results (2026-12-01, approved WIP)

- [x] Store strict, one-mistake, or two-mistake Matching tolerance under Settings > Learning > Assessment, defaulting to zero.
- [x] Snapshot tolerance at new session creation and grade completed Matching rounds from the snapshot without erasing mistake or item-level evidence.
- [x] Replace fixed summary verdict colors with theme-aware styles and increase the horizontal crane's idle visibility.
- [ ] Run locked WASM compilation, unit tests, end-to-end matching scoring, all-palette visual review, and session-resumption acceptance on Windows.

## R711 Write Hanzi workspace redesign (approved WIP)

- [x] Widen the word-picker column; keep the selected word visible within search results rather than replacing the result list.
- [x] Replace the Word Set select with a name-filtered, keyboard-operable autocomplete and remove duplicated search labels.
- [x] Move pinyin beneath Hanzi, use compact character navigation, and align desktop panel shells.
- [x] Use theme-derived canvas and stroke-progress styling instead of fixed blue colors.
- [ ] Add Character/Radical Study Sets as a distinct typed writing source; do not treat study-set items as dictionary Word IDs.
- [ ] Run locked Rust/WASM compilation, unit tests and desktop mouse/touch, keyboard and theme acceptance.

## R711 Recognize Hanzi dual-engine workspace (approved WIP)

- [x] Add distinct offline stroke and AI recognition buttons with input-aware disabled states.
- [x] Implement local stroke-median candidate ranking using existing dictionary references without new dependencies.
- [x] Move typed failures, diagnostics and empty results into Suggestions while preserving canvas input.
- [ ] Run locked web WASM compilation, UI tests, and real mouse/stylus/touch recognition benchmarks.
- [ ] Verify AI image-capable configuration, source privacy and native service failure recovery in desktop WebView.

## R711 WASM database error-boundary refactor (approved WIP)

- [x] Move prepared execution into `DbConnection`, and retain both query and close errors in typed causes.
- [x] Introduce `JsInteropError`, `PreparedError`, `TransactionError` and dictionary transport classifications under public `DbError`.
- [x] Update affected `zipeek-web` error adapter and source-level regression tests.
- [ ] Run locked WASM/web compilation, focused tests, Clippy and browser tests on Windows.
- [ ] Consider separate `RowDecodeError` and persistence-specific errors after validation of their current callers; existing `DbError::Decode` remains unchanged.

## R711 Postcard realtime and live speech migration (approved WIP)

- [x] Replace local AI WebSocket JSON text frames with Postcard binary request and response framing.
- [x] Define shared typed live STT binary frames in `zipeek-tts-stt-client`, and migrate speech server and browser producer/consumer together.
- [x] Update AI server WebSocket integration test framing and Postcard round-trip unit tests.
- [ ] Run locked native protocol, AI-server, speech client and speech server tests, followed by WASM browser and web builds.
- [ ] Verify actual WebSocket streaming, reasoning separation, speech capture, partial/final recognition, invalid frames, cancellation and timeouts in both root and `/zipeek/` browser modes.
- [ ] Rebuild and restart all desktop sidecars and retest with native model/audio devices.

## R711 Practice skill tabs and translation UX (approved WIP)

- [x] Refactor generated Sentence Translation into prompt, action and evaluation units; split answer/available tiles, share validated tile state transitions, and pass only typed boundary hint identities.

- [x] Add theme-aware first/last word-bank tile highlights, configured only under Sentence Translation setup and saved in the session.
- [ ] Migrate translation E2E journeys away from inspecting correct solution positions in rendered tile attributes; use test-owned known sentences or an authorized test fixture instead.

- [x] Replace exercise Choose navigation with skill categories without dropping selections or Configure.
- [x] Reuse the translation word-bank interaction surface in a minimal Practice presentation; add keyboard reorder and icon actions.
- [x] Add saved translation pinyin display configuration and generated sentence pinyin field.
- [x] Rework Ink progress crane artwork and stable centered exercise shell.
- [ ] Run locked Rust formatting, focused protocol/web tests, WASM compilation, and both root/Pages browser journeys.
- [ ] Confirm genuine GGUF pinyin quality, drag/drop reordering, reduced-motion behavior, and mobile touch interaction.

## R711 local AI reasoning-mode enforcement (approved WIP)

- [x] Extend realtime and HTTP generation requests with typed `auto`, `disabled`, and `enabled` reasoning modes and map them to core options.
- [x] Fail explicit unsupported modes rather than silently ignoring them in the embedded llama.cpp backend.
- [ ] Implement real model-template thinking controls once a supported pinned API and model capability contract are approved.
- [ ] Run locked core/protocol/server tests, WASM build, and installed-model confirmation of reasoning modes on Windows.

## Local AI sentence translation remaining acceptance

Current-format protocol, fixture, reducer and root/Pages browser verification is recorded in [completed work](../archive-history/completed/2026-12-01.md#sentence-translation-test-correction-after-current-implementation-changes-2026-12-01).

- [ ] Run separate installed-GGUF and Tauri WebView acceptance; deterministic browser fixtures do not establish model quality or desktop acceptance.

## R711 Learning Simulator (approved, staged implementation)

- [x] Add an isolated deterministic historical scenario engine and Diagnostics configuration/preview tab.
- [x] Implement exact seven-day Hanzi/word recognition distribution and validation with three sessions and ten qualifying credits per day.
- [ ] Bind simulated identities to actual vocabulary-course, Hanzi, radical and grammar catalogue IDs.
- [ ] Implement one atomic repeated-run personal DuckDB replacement workflow for browser and native backends, including preservation on failure, clean staging, independent ledger identities and synthetic provenance. No confirmation dialog is required for this development tab.
- [ ] Integrate generated persistent history into Stats using real evidence projections and distinguish recognition from verified proficiency; remove or migrate independent Stats fixture generation.
- [ ] Connect course-specific character/radical reveal percentages to validated persisted progress, without changing the approved mosaic geometry.
- [ ] Add scale/performance tests, timezone policy and award-day edge cases, WASM/native/desktop acceptance and formatting/Clippy verification.

## R711 async generator boundary verification

- [x] Remove nested generator/CLI Tokio runtimes and propagate async through artifact and command entry points.
- [x] Convert affected integration tests to async.
- [ ] Run `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-db-gen`, and `cargo test --locked -p zipeek-cli`.
- [ ] Run strict Clippy and confirm artifact behavior and output determinism.

## R711 artifact integration fixture repair (blocked on verification)

- [x] Correct the stale character-readings SQL-location assertion after query extraction.
- [ ] Create complete, checksum-verified minimal source fixtures for artifact integration tests without relaxing required-source validation.
- [ ] Revalidate the zero-row dictionary contract with a genuinely empty CEDICT fixture.
- [ ] Verify snapshot/table expectations against the current schema and add behavioral assertions rather than Rust-source string matching.
- [ ] Run `cargo test --locked -p zipeek-db-gen --test artifact` and the full generator release gate on Windows.

## R711 dictionary persistence refactor (approved, WIP)

- [x] Extract named SQL constants, typed derived sense records and persistence repository from dictionary storage.
- [x] Limit derived display, qualifier and relation allocation to one 256-row source-sense batch.
- [ ] Run locked dictionary, artifact and full generator tests plus formatting and Clippy checks.
- [ ] Confirm data and artifact determinism against the previous implementation before acceptance.
- [ ] Continue with proverb provenance and artifact failure-recovery review.

## R711 database generator persistence review (approved, WIP)

- [x] Move Unicode persistence SQL to named multiline queries and use a focused borrowed connection repository.
- [x] Make Unicode import transactional with rollback diagnostics and bounded borrowed parameters.
- [x] Apply the same batching, transaction and repository boundaries to Hanzi Writer references.
- [x] Add integration regression tests for persistence and rollback/retry behavior.
- [ ] Run locked generator integration tests, rustfmt and strict Clippy; fix any compiler or behavior regressions.
- [ ] Profile DuckDB batch throughput before changing the shared 256-row default.
- [ ] Review proverb and dictionary persistence for further opportunities after measurement; avoid speculative ORM abstractions.

## Remaining synchronous ZIP dependency removal (approved, WIP)

- [x] Convert E2E evidence export to an async ZIP writer module, retain manifest semantics and filtering.
- [x] Convert Unicode in-memory member extraction to `async_zip`, preserving size, CRC and SHA-256 verification.
- [x] Replace `zip` use in CLI archive and evidence tests and remove direct manifest dependencies.
- [ ] Resolve and commit the root Cargo.lock using the configured toolchain and registry.
- [ ] Run Rustfmt, locked CLI/DB generator tests, strict Clippy, and archive interoperability/regression checks.
- [ ] Verify remaining transitive dependency graph (`cargo tree -i zip`) before claiming `zip` is fully removed.

## CLI asynchronous source ZIP migration (approved, WIP)

- [x] Convert archive pack/unpack I/O to `async_zip` and Tokio-copy adapters.
- [x] Replace globally buffered path collection in pack with a deterministic async file cursor.
- [x] Introduce typed `ArchiveError` for pack/unpack internals; retain existing shared CLI error ABI for other commands.
- [ ] Regenerate the root `Cargo.lock` with Rust Cargo after obtaining registry access.
- [ ] Run rustfmt, locked CLI tests and Clippy; resolve any compilation and regression failures.
- [ ] Test ZIP interoperability, CRC corruption, extraction size limits, path collisions and rollback with current toolchain.

## Desktop LAN multiplayer (approved, WIP)

- [x] Establish native Tauri multiplayer room lifecycle and typed lobby protocol.
- [x] Add desktop-only Iroh QUIC transport and mDNS LAN discovery source implementations.
- [x] Expose host, discover, join and leave/close through typed Tauri service commands.
- [ ] Resolve dependency graph and regenerate root Cargo.lock with native Cargo.
- [ ] Compile native desktop crate and run two-PC encrypted LAN discovery/join/disconnect tests.
- [ ] Implement host approval, lobby UI, ready-state handling and multiplayer Matching.

## Header dragon proportions (approved)

- [x] Generate and integrate a wide transparent dragon without nonuniform scaling.
- [ ] Verify artwork, header controls and details at desktop/mobile widths and both deployment bases; inspect captured screenshots.

## Type Hanzi input manual acceptance

Automated coverage completed with eight passing root/Pages Chrome scenarios; see [2026-11-30 completed work](../archive-history/completed/2026-11-30.md).

- [ ] Complete Windows Microsoft Pinyin and mobile IME candidate-window acceptance separately from automated event checks.

The approved Tauri shutdown compiler fix and supplied proverb importer are recorded in [2026-11-29 completed work](../archive-history/completed/2026-11-29.md). The proverb candidate is verified separately from dictionary installation and browser acceptance, which remain pending under the existing tasks.

## R711 WASM compile and Courses integration (WIP)

- [x] Correct missing browser `BlobPropertyBag` and `JsCast` imports.
- [x] Expose focused `BrowserDocument::active_element()` for recognition paste focus inspection.
- [x] Add Characters & Radicals navigation with existing practice entry points.
- [x] Add Classifiers grammar entry point to Classifier Market.
- [ ] Run WASM `cargo build` and browser navigation tests under both `/` and `/zipeek/`.
- [ ] Verify generated Unicode radical and stroke-count table coverage.
- [x] Add a database-backed 100-region Characters & Radicals acquisition mosaic, paged explorer, saved study sets and basic reveal/review.
- [ ] Validate all 100 regions and complete character/radical inventory coverage against regenerated DuckDB.
- [ ] Integrate acquired Character/Radical sets with the existing exercise session engine, progress scheduling and specialised writing/radical activities.
- [ ] Author pedagogically sequenced character lessons and radical meanings once approved sources are available.
- [ ] Import noun-classifier associations before offering data-backed classifier lessons.

## R711 Unicode ZIP ingestion verification (WIP)

- [x] Read and verify the Unicode Unihan ZIP directly in Rust with a pinned member hash.
- [x] Remove the Python Unicode input preparation prerequisite and derived manifest entry.
- [x] Locked native generator tests, full regeneration/read-only reopening and radical/stroke row-count audit passed on 2026-11-30; see [completed migration](../archive-history/completed/2026-11-30.md#direct-hanzi-writer-json-database-migration).

## R710 Hanzi Writing workspace refactor (WIP)

- [x] Keep one authoritative writing reducer and extract typed action callbacks.
- [x] Extract pure character-scoped view state and a dedicated canvas paint/resize hook.
- [x] Coordinate assistance settings and timers through one hook; consolidate equivalent reducer reset transitions.
- [x] Add focused reducer and derived-state tests.
- [ ] Run Rustfmt, native/WASM builds and focused unit/browser E2E verification; correct any diagnostics before acceptance.

## R710 configurable Type exercise (WIP)

- [x] Consolidate the vocabulary typing exercise under one `type` ID, with configured prompt and answer kinds.
- [x] Reuse shared `ChineseTextInput`, `PracticeCheckbox`, and typed-callback `PracticeChoice` components.
- [x] Keep answer scoring in pure functions and state transitions in existing reducers; validate session options.
- [x] Update exercise registry, setup controls, session serialization and E2E selectors to the new current format.
- [ ] Run Rustfmt, locked native/WASM builds, unit tests, Clippy and browser IME/E2E flows; resolve diagnostics before release acceptance.
- [ ] Evaluate true semantic Chinese synonym assessment only if dictionary-backed definitions or an approved scoring design are added.

## R710 shared Chinese input (2026-11-29)

- [x] Implement one reusable Yew Chinese text input with local composition reducer and controlled answer callbacks.
- [x] Integrate existing Hanzi authored exercises and Spot Mistake, plus Pinyin-reading practice.
- [x] Add reducer tests and document native IME ownership, accessibility and E2E selectors.
- [ ] Run native and WASM compilation, Rustfmt and Clippy; fix diagnostics.
- [ ] Browser-test Microsoft Pinyin and mobile IME composition, Enter candidate selection, resets, focus, disabled fields and retry.
- [ ] Migrate additional eligible text-answer exercises after checking their existing E2E selector contracts, especially Sentence Transformation.
- [ ] Add optional built-in Pinyin-to-Hanzi suggestions only after a separate approval and provider design; native OS IME is the baseline.

## R709 residual qualified-path cleanup (20261129-173736 UTC)

- [x] Review 236 carried-forward qualified-path matches and import the unambiguous implementation types/functions.
- [ ] Verify the new R709 checkpoint using Rustfmt, native/WASM Cargo checks, Clippy and relevant browser tests before release acceptance.

## R709 final explicit-import audit (20261129-173258 UTC)

- [x] Normalize non-ambiguous remaining qualified paths with explicit imports and aliases.
- [x] Retain intentional namespaces, macro definitions, visibility paths and collision-prone references.
- [ ] Run Rustfmt, native/WASM Cargo checks, Clippy and relevant browser E2E; resolve diagnostics before release acceptance.

## R709 application import normalization (20261129-171850 UTC)

- [x] Review and shorten non-ambiguous application-qualified paths in the R709 source checkpoint.
- [ ] Run Rustfmt and Cargo native/WASM checks; resolve import visibility, unused-import and name-collision diagnostics.
- [ ] Verify representative Yew workflows and E2E selectors after successful compilation.

## R706 live speech module split and next web refactor opportunities (2026-11-29)

- [x] Split live speech by capture ownership, WebSocket transport, protocol decoding, PCM packetizing and connection coordination while retaining public exports.
- [x] List ten source-grounded `zipeek-web` refactor regions without changing those features: `docs/engineering/zipeek-web-refactor-candidates-20261129.md`.
- [ ] Compile and exercise local live speech in WASM/browser, including microphone denial, finish/flush, disconnect and cancellation during setup.
- [ ] After build stabilization, choose *one* next web region based on impact and current ownership; do not refactor all ten at once.

- [ ] WASM compile and browser-verify the R706 typed AudioWorklet capture pipeline, lifecycle and protocol; check cancellation while getUserMedia is pending.
- [ ] Verify typed practice continuation selectors and exercise review rendering in WASM and E2E tests; confirm existing Type Pinyin wrapper selector remains correct.
- [ ] Verify R706 diagnostic-simulator module split, monotonic elapsed timing and recording preference notifications with a native/WASM build and browser flow.
## R706 theme transition ownership and SQL Terminal module layout (2026-11-29)

- [x] Move SQL Terminal page composition to `pages/system/debug/sql_terminal/mod.rs` beside its existing state and results modules.
- [x] Replace the theme transition timeout type alias and free function with an owned `ThemeTransitionTimer`.
- [x] Use the owned timer in Theme and Appearance providers and clean up its DOM attribute on drop.
- [ ] Verify theme transitions, rapid repeat changes and SQL Terminal in WASM/browser after local compilation.

## R706 cancellable stage animation controller (2026-11-29)

- [x] Share stage animation and frame ownership across application stage, database entrance, and practice exercise transitions.
- [x] Replace reflective matchMedia access with typed web-sys bindings.
- [x] Replace fixed 16 ms intervals with animation frames and isolate owned CSS custom properties.
- [ ] Compile WASM and verify transition cancellation, repeated navigation, focus, reduced-motion settings, and rendered appearance.

## R706 typed appearance snapshot and document application (2026-11-29)

- [x] Make PreferencesService return a typed, validated appearance snapshot.
- [x] Move bootstrap DOM attribute application into AppearanceManager and mark ready after successful application.
- [x] Reuse typed font and character-size values in Character Settings without reconstructing PreferencesStore.
- [ ] Build WASM frontend and verify font, character size, theme background and first paint in the browser.

## R706 Tailwind palette preview cleanup (2026-11-29)

- [x] Move preview layout and component styling into statically discoverable Tailwind v4 utilities.
- [x] Retain the six isolated palette CSS custom-property definitions.
- [ ] Verify both preview variants and Tailwind-generated styles in browser/WASM build.

## R706 image settings and HSK selector cleanup (2026-11-29)

- [x] Move image endpoint read, validation-backed save, and reset into PreferencesService.
- [x] Consolidate Image Server Settings UI state into a reducer with typed actions.
- [x] Preserve stale-response protection and blob preview URL release.
- [x] Replace unnamed HSK standard tuples with named options and extracted buttons; use multiline Yew attributes.
- [ ] Verify native/WASM builds and browser interactions on the R706 candidate.

## Deferred: zipeek-web root module organization (future, not R706 priority)

- [ ] **Deferred, not scheduled:** Reassess root-level `zipeek-web/src` modules for responsibility-based grouping after build and runtime stabilization; do not pursue folder-only churn now.

**Decision (2026-11-29): defer.** Do not move `crates/zipeek-web/src/*.rs` merely to make `main.rs` and `lib.rs` the only top-level files. The current module layout remains acceptable. Revisit after compiler/runtime verification and higher-value service/component work. If a module is moved later, group by responsibility (e.g. bootstrap/runtime, appearance/theme, persistence, routing, Hanzi references), preserve stable public Rust paths where practical, and migrate one cohesive area at a time. Avoid a sweeping move-only diff without a concrete maintenance benefit.

## R706 accessible Profile tabs (2026-11-29)

- [x] Replace duplicated Profile tab callbacks and button markup with a typed tab component.
- [x] Add data-tab attributes and keyboard arrow/Home/End navigation with synchronized focus and selection.
- [x] Link tabs to their panel and format changed Yew attributes on individual lines.
- [ ] Verify the tab keyboard, focus and panel behavior in the browser and compile the WASM frontend.

## R706 CSS-owned theme palette previews (2026-11-29)

- [x] Move the six preview palette colours to scoped CSS custom properties.
- [x] Render Settings and Themes previews through a reusable Yew PalettePreview component.
- [x] Remove Preset::colors and runtime inline colour formatting in palette previews.
- [ ] Confirm compact swatches, detailed previews, theme isolation and selection in the browser, and run the WASM build.

## R706 practice profiles and OPFS capability ownership (2026-11-29)

- [x] Inject an owned PracticeProfilesStore into Practice Setup without passing raw Storage to the hook.
- [x] Confine Navigator and OPFS reflective calls to an owned OpfsStore.
- [x] Classify missing OPFS entries with typed DOMException instead of error-string matching.
- [x] Consolidate small infrastructure hooks into hooks/mod.rs.
- [ ] Build WASM and verify saved practice profiles, snapshot deletion and OPFS probe.

R706 WIP: PreferencesService now owns a single owned PreferencesStore (rather than holding Storage and rebuilding the store per operation); migrated direct routed UI consumers to the shared preference capability. Build not run.

## R706 performance clock capability (2026-11-29)

- [x] Wrap `web_sys::Performance` behind an application-owned `PerformanceClock` type.
- [x] Provide `use_performance_clock()` for components inside `AppEnvironment`.
- [x] Migrate CharacterBuilder click suppression and pointer-drop timing to the wrapper.
- [x] Migrate stage entrance and practice transition elapsed-time measurements.
- [x] Review remaining optional provider contexts without treating recoverable absence as a defect.
- [ ] Build the WASM target and exercise drag/click suppression, landing/setup/dashboard transitions, and practice transitions.

## R706 required navigator hook (2026-11-29)

- [x] Define a dedicated required-router hook returning `Navigator` instead of `Option<Navigator>`.
- [x] Migrate Word Set Panel, Settings, and Practice Setup to the required hook.
- [x] Preserve query-navigation error reporting and optional Word Set selection.
- [ ] Verify native and WASM builds, Settings deep links, Word Set practice launch, and Practice Setup routing.

## R706 Yew composition cleanup (2026-11-29)

- [x] Convert Settings `navigation::view(...)` into `SettingsNavigation` with typed named props.
- [x] Replace deeply qualified Yew tags in Practice, Pinyin Courses and Not Found with explicit imports.
- [x] Make the pedagogy knowledge model's `AssessmentEvent` import explicit.
- [ ] Review remaining positional view helpers for genuine component boundaries rather than mechanically converting every pure formatting helper.
- [ ] Verify the WIP with native/WASM builds and Settings and Practice browser interaction tests.

## R706 injected storage and typed observer follow-ups (2026-11-29)

- [x] Move saved Word Sets reducer/provider persistence through `WordSetsStore` instead of passing raw `Storage` into the reducer.
- [x] Pass typed HSK default preferences into Practice Setup flow construction.
- [x] Centralize repeated route HashMap queries in `use_query_params()` where the route does not use a typed query model.
- [x] Replace recognition theme inline JS MutationObserver with typed browser bindings and explicit listener teardown.
- [ ] Continue migrating remaining browser-local storage consumers to appropriate domain capabilities, keeping existing persistence contracts unchanged unless explicitly approved.
- [ ] Validate this unverified batch with native/WASM Cargo builds and recognition, Word Sets, and practice setup browser flows.

## R706 ready-database capability migration

- [x] Move Icon Pairs, mini-game word loading, Crossword, and Write Hanzi to the injected ready-only `WordQueryService`.
- [ ] Continue reviewing Word Spotlight, browse/results, translation, handwriting, and diagnostics for appropriately scoped ready-only database capabilities.
- [ ] Review remaining JS reflection in AI configuration against existing typed model support.
- [ ] Build and test the recent Yew and browser refactor series on Windows and WASM before considering it accepted.

## R706 ready-only word query capability expansion (2026-11-29)

- [x] Route Cloud Match vocabulary loading through `WordQueryService`.
- [x] Route standalone and resumable Character Hunt vocabulary loading through `WordQueryService`.
- [x] Route saved Word Sets page vocabulary retrieval through `WordQueryService`.
- [x] Move word-by-ID and Character Hunt filter queries into the ready-only capability and remove selected triple-parent statistics test paths.
- [ ] Build and test workspace and WASM frontend; check HSK, Word Sets and filtered Character Hunt loading in the browser.
- [ ] Continue domain-specific migration of other database consumers only after integration feedback.

## R706 typed browser speech events and module-path cleanup (2026-11-29)

- [x] Replace reflective MediaRecorder `ondataavailable` and `onstop` assignments with typed `web-sys` setters.
- [x] Replace WebSocket open/error/close/message event assignments with typed setters and typed `MessageEvent` payload access.
- [x] Consolidate the connect event race to one awaited completion with cleanup on error or dropped future.
- [x] Replace HTML audio playback event assignments and abort signal listener reflection with typed browser APIs.
- [x] Normalize selected deep module paths in practice registries, statistics tests and learning settings.
- [ ] Build and test workspace plus `wasm32-unknown-unknown` target; browser-test recording, playback, live connection failure and cancellation.

## R706 monotonic UI timing and CharacterBank tile extraction (2026-11-29)

- [x] Enable the pinned `web-sys` Performance binding in `zipeek-web` and inject the clock from `AppEnvironment`.
- [x] Use `ClickSuppression` for the CharacterBuilder click/drag interaction deadline, avoiding wall-clock jumps.
- [x] Change Animato stage and exercise transition frame intervals to monotonic elapsed time.
- [x] Extract CharacterBankTile and move per-tile event handlers out of the bank render loop.
- [ ] Run Rust formatting, locked WASM build, relevant tests and browser drag/touch and reduced-motion acceptance.

## R706 word-query injection and Listening Choice composition (2026-11-29)

- [x] Fix CLI duplicate `fs` import shown in the supplied build log.
- [x] Construct ready-only `WordQueryService` at the database boundary and migrate three practice consumers.
- [x] Split Listening Choice into reducer, page and question/answer components.
- [ ] Compile the workspace and WASM frontend on Windows, then fix compiler diagnostics.
- [ ] Browser-test Listening Choice switching, answer selection, speech playback, and practice vocabulary sources.

## R706 application stage and theme transitions (2026-11-29)

- [x] Introduce reusable Animato stage animation for landing and onboarding.
- [x] Animate the dictionary-loading to ready handoff and the dashboard after onboarding.
- [x] Scope CSS colour transitions to explicit theme and preset changes.
- [ ] Run Rust/WASM compilation and browser acceptance, including reduced motion and keyboard navigation.

## R706 imports and AI service cleanup (2026-11-29)

- [x] Normalize another focused batch of explicit imports in AI, CLI, E2E and generator modules.
- [x] Remove redundant AI completion message JSON round-trip and extract scene error categorization.
- [ ] Run local `cargo build` and inspect `build.log`; run formatting and additional checks before acceptance.

## R706 targeted explicit-import follow-up (2026-11-29)

- [x] Review repeated qualified paths across the workspace and convert 54 unambiguous symbols to module-scope imports in 50 Rust files.
- [x] Preserve intentionally qualified enum variants, ambiguous names, namespace operations, source assets and manifests.
- [ ] Run `cargo fmt --all -- --check`, locked workspace and WASM builds, and Clippy; resolve any integration errors before acceptance.

## R706 explicit imports continuation (2026-11-28)

- [x] Convert additional repeated, unambiguous type and constant paths to module-scope imports.
- [ ] Run `cargo fmt --all -- --check`, locked workspace checks and WASM compilation.
- [ ] Resolve any Clippy unused imports or namespace conflicts discovered by the compiler.

## R706 explicit import cleanup follow-up (2026-11-28)

- [x] Replace additional unambiguous qualified Rust symbols with module-level imports.
- [x] Preserve qualified paths with ambiguous names or clearer namespace semantics.
- [ ] Run `cargo fmt --all -- --check` and locked Rust/WASM compilation.
- [ ] Run workspace Clippy and resolve any import collisions or unused imports.

## R706 Practice session store ownership acceptance (2026-11-28)

- [x] Construct the Practice session capability in the application environment.
- [x] Replace page-level constructors with a focused store hook and inject the capability into non-Yew operations.
- [x] Unify session inventory subscriptions, including cross-tab storage changes, with effect cleanup.
- [x] Remove duplicate recovery inventory reducer state from SessionReminder.
- [ ] Run locked WASM compilation, Rust formatting and relevant tests.
- [ ] Verify live browser restore, retry, remove, cross-tab refresh, and unaffected Word Sets behavior.

## R706 first-batch Yew composition acceptance (2026-11-28)

- [x] Extract Practice Setup speech readiness and retry lifecycle into a focused hook.
- [x] Extract CharacterBuilder's available-tile bank into a component with typed callbacks and replace anonymous pointer-drag state with a named type.
- [x] Extract SpeechSettings provider/recording/playback operation controller from view markup.
- [x] Extract Record reference audio/readings preparation lifecycle into a focused hook.
- [ ] Run `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-web` and `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`.
- [ ] Browser-test speech readiness/retry, CharacterBuilder click/touch/drag/keyboard and auto-check, Speech Settings provider switches/cancellation, and Record reference replay/target switching/unmount.
- [ ] Consider a subsequent reducer consolidation for CharacterBuilder selection/review and SpeechSettings operation phases after live tests.

## R706 typed browser speech compilation and response-boundary verification (2026-11-28)

- [x] Address the four user-reported Rust errors in `local_speech/live.rs` and `local_speech/mod.rs`.
- [x] Remove response-body reflection and use `web_sys::Response` consistently for native IPC and browser HTTP speech paths.
- [x] Keep the existing microphone, VAD, audio formats, service endpoints and cancellation contracts unchanged.
- [ ] Run `cargo fmt --all -- --check` and `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown` on Windows.
- [ ] Run `cargo test --locked -p zipeek-browser` and relevant wasm32 Clippy checks, then manually test TTS playback, STT capture, matching audio, and cancellation in Tauri and hosted modes.
- [ ] Continue separate AI service capability injection after the browser speech build blocker is cleared.

## R706 AI-server module and E2E fixture ownership (2026-11-28)

- [x] Extract `AiServer` and `RunningAiServer` into `zipeek-ai-server/src/server.rs`, keeping public re-exports in `lib.rs`.
- [x] Remove the public `fixture-backend` feature and move fixture ownership to E2E and private unit tests.
- [x] Preserve the existing isolated loopback E2E HTTP fixture, avoiding a `window.ai_service` production global.
- [x] Update the E2E path dependency and lockfile package entry for `zipeek-ai-core`.
- [ ] Run locked AI-server and E2E tests plus native build, Clippy and actual browser fixture scenarios on the Rust/Windows toolchain.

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

## R706 service capability injection follow-up (2026-11-28)

- [x] Retain `AppServices` in the application environment after factory initialization.
- [x] Inject process and lifecycle capabilities into their Yew controllers instead of globally looking them up.
- [x] Use typed service errors internally for process/image adapters and typed image IPC command output.
- [ ] Run locked WASM and services tests, format and Clippy on Windows.
- [ ] Exercise native service start/stop/recovery, app shutdown and hosted/browser monitoring.
- [ ] Migrate remaining database, AI, image and personal-data calls away from `ServiceFactory::shared()` as a separately verified slice.

## R706 service capability injection: dictionary and AI error boundary (2026-11-28)

- [x] Retain injected native database capability inside the dictionary handle for follow-up queries.
- [x] Inject `DatabaseService` into the native storage inspector.
- [x] Return typed service errors from AI and database capability methods; retain transitional string wrappers for existing callers.
- [x] Inject the selected database capability into saved history, completion, deletion, and diagnostics; select the reset database capability explicitly from its standalone window.
- [x] Inject the selected image capability into Settings, readiness probing, standalone Picture Vocabulary and generated Practice images. Remove unused global process, lifecycle, database and image wrappers.
- [ ] Migrate AI completion, schema requests and model discovery away from the remaining global factory calls.
- [ ] Run `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-services`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, and Clippy.
- [ ] Verify desktop native dictionary opening/querying, storage inspector and AI error presentation, and hosted DuckDB behavior.

- [ ] Verify automatic Picture Vocabulary local AI discovery on Windows with AI and image services started before and after entering Practice Setup; confirm the selected model persists, custom LM Studio configuration remains untouched, and image placeholder mode remains blocked.
- [ ] Migrate remaining AI completion and model-discovery consumers off the global factory to injected capabilities, then remove legacy `zipeek-services::ai` global wrappers.

## R706 typed browser personal storage verification

- [x] Move recognition evidence and persistence simulator into the typed shared Web Locks runner.
- [x] Inject `Document` through constructors and update persistence diagnostics.
- [ ] Run locked WASM compilation and database tests, then verify recognition evidence readback, duplicate/conflict handling, simulator reload and Web Locks contention in the browser.

## R706 WIP follow-up acceptance: speech events, character slots, service monitoring (2026-11-28)

- Run locked WASM build and Yew tests after typed speech notifications, `CharacterSlot` extraction, and `ProbeSchedule` consolidation.
- Validate browser speech fallback and unavailable toasts, CharacterBuilder keyboard/touch/drag/drop and 350 ms click suppression, and service-monitor cancellation/backoff in the running desktop and hosted UI.
- Review any remaining raw `EventListener` usage individually; genuine DOM listeners may remain.

- R706 ready-query continuation: migrated Word Spotlight, Browse meanings and relations, vocabulary courses, Hanzi recognition, Character Hunt fallback, sentence verification and translation practice vocabulary into injected WordQueryService; no new dependencies or database changes. Native compilation and WASM checks not run for this handoff.

- R706 WIP: Centralized browser cross-tab storage events with typed domain notifications (preferences/navigation/recording, saved Word Sets and practice sessions); switched drawer navigation updates to in-process notifications, and extracted an owned global browser error monitor. Unverified pending local build.

- [ ] Verify R706 ready-only word/debug query migration, SQL tab reducer extraction, and OPFS inspector lifecycle with local WASM build and browser tests.

R706 WIP: SpeechService now owns browser synthesis, request/cooldown state, utterance callbacks and monotonic retry scheduling. Speech requests return typed SpeechError; Mandarin playback uses SpeechService::speak_mandarin(). Matching autoplay read/write operations live on PreferencesService. No new dependencies or storage format changes. Build and browser checks not run.

- [ ] R706 appearance owner follow-up: build the owned `AppearanceManager` injection on the WASM target and verify initial appearance, palette preview, theme switching, and transition-timer cleanup in browser. Source migration complete; verification pending.

- R706 pedagogy: split recognition into model/evidence/projection modules; move vocabulary regions and grammar course/check content to JSON authored assets, with checked-in generated Rust tables preserving static APIs and offline behavior. The original root generator script has been removed; a replacement regeneration workflow remains to be established. Characters/Radicals course tracks remain a separate feature task; no new dependencies. Compilation/browser verification pending.
- [ ] Design and implement actual Characters and Radicals curricula, routes, and progression in a separately approved feature batch.

- [ ] Verify the R706 Practice Setup profile reducer and Summary components in WASM: save, update, load, delete, invalid profile name, disabled launch, and navigation.

## R711 lexical knowledge and stroke database regeneration (WIP)

- [x] Document existing source inventory, schema relations and generator provenance contract.
- [x] Define additive empty SQL schema for radicals, components, stroke references, expressions and source provenance.
- [ ] Select and approve a component-decomposition source and its licence/notice obligations. Unicode radicals are pinned; Hanzi Writer geometry and Arphic attribution were approved and integrated on 2026-11-30. The supplied proverb corpus and notices were approved on 2026-11-29.
- [ ] Implement typed importers, source coverage checks, CC-CEDICT refinement and deterministic source-linked data snapshots.
- [ ] Complete remaining native Tauri stroke-lookup and standalone reference-viewer interaction acceptance. Direct JSON import, native/read-only validation, dictionary installation and root/Pages writing/database acceptance are recorded in [completed work](../archive-history/completed/2026-11-30.md#direct-hanzi-writer-json-database-migration).
- [ ] Regenerate/install DuckDB through verified CLI; compare compression/load/query metrics.
- [ ] Validate schema with native generator, WASM, Rust tests, browser E2E, attribution and path checks.

### R711 Unicode radical import (2026-11-29)

- [x] Pin Unicode 17.0.0 radical, Unihan and licence inputs in the existing generator manifest.
- [x] Add deterministic source preparation and radical/stroke-count importer with unit tests.
- [x] Keep manual CC-CEDICT refinement and classifier population separate from Unicode radical ingestion.
- [x] Native generator checks/tests and full DuckDB regeneration against pinned Unicode sources passed on 2026-11-30; counts are in [completed migration](../archive-history/completed/2026-11-30.md#direct-hanzi-writer-json-database-migration).
- [ ] Browser-verify Courses radical queries. Installed radical counts and Unicode notice placement passed native audit on 2026-11-30.
- [ ] Implement classifier import from source-attested CC-CEDICT and subsequently reviewed JSONL.
## Compiler repair follow-up verification (2026-11-30)

- [ ] Resolve existing exercise runtime failures: `cloud_match::tests::unlimited_lives_keep_mistakes_and_finish_after_all_waves`, `practice_draft::tests::local_vocabulary_session_support_requires_fixed_count_and_hosted_types`, and `sentence_builder::tests::session_uses_distinct_prompts_for_twenty_steps`. Compiler repair changes only test imports in the affected domain files.
- [ ] Reverify existing AI server runtime failures: `completion::tests::complete_stream_emits_stop_and_done` and `request::tests::accepts_only_the_exact_image_scene_schema`. The removed llama.cpp GBNF test is superseded by SDK JSON Schema mapping and final structured-output tests in `local_model` as part of the approved mistralrs migration.
- [ ] Complete the existing Characters route-matrix coverage gap: `route_matrix_tracks_all_declared_paths` compiles again and fails because `/courses/characters` has no matrix entry. Preserve the assertion.
- [ ] Reconcile repository-wide Rustfmt drift and Clippy findings in a separately scoped cleanup. `cargo fmt --all -- --check` fails on existing formatting; WASM web Clippy with `-D warnings` stops in core, pedagogy and database dependencies. Compiler repair formats only its affected Rust files.

- [ ] Reconcile existing `settings_diagnostics` Chrome tests with settings font controls and tabbed diagnostics. The normal-permission compiler-repair retry opened Chrome but failed on `[data-hanzi-font-options]` and `[data-duckdb-diagnostics]`; diagnostics remained on Overview while the test expected DuckDB-tab content. Root evidence: `target/e2e/root-27508-1796047150183918300`. SQL inspector interactions and Pages-base browser acceptance remain unverified.


## R738 E2E reconciliation acceptance

- Run locked E2E checks, GPU-free dependency tree, root and Pages browser suites, and opt-in native speech lifecycle contracts. Verify new narrative and vocabulary fixtures and retained Browse detail/pagination assertions.


## R739 WIP: reconciliation cleanup

Corrected nine missed file deletions from the incoming Codex snapshot. Preserved the pinned idiom source and three documented maintenance scripts pending confirmation. Full path-set audit and duplicate-content checks completed; Cargo and browser acceptance remain outstanding.

- [ ] R742: native compile and tests, import, artifact publication, Browse FTS/WASM and practice checks. Sense-specific exercise selection and query performance measurement remain outstanding.
