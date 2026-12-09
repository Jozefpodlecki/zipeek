# R818 WIP: Word Set dictionary admission

Archive: `zipeek-R818-WIP-word-set-dictionary-admission-20261209-135958.zip`

Profile Word Sets now support direct debounced dictionary lookup, five-result pages, shared clear/paste actions, pronunciation and icon-only addition and dictionary navigation. Explicit idempotent membership commands replace toggles. Native and WASM repositories independently validate all replacement IDs against the installed dictionary using bounded parameterized queries; local storage, imports and storage transfers also validate. Existing schemas and dependencies remain unchanged. Unknown expressions remain blocked pending verified lexical extension and AI admission implementation. Regression source added; compilation, Rustfmt and tests not executed.

---

# R818 WIP: Practice evidence persistence

Archive: `zipeek-R818-WIP-practice-evidence-persistence-20261209-133321.zip`

Practice persistence now separates storage, locking, inventory, recovery, mutation and evidence submission. A monotone acknowledgement cursor in the saved session record tracks processed completed rounds; acknowledgement-only writes do not advance the exercise revision. Each round event identity derives from its persisted step identity. Queries retrieve at most 64 requested event IDs and their committed evidence; conflicting payloads are rejected. Fixed completion captures its timestamps before submission. Existing locks, consent, idempotency and recognition transactions remain authoritative. The WASM history repository is split by responsibility. The 1,000-round ceiling, full saved-session snapshots and observation journal remain; rolling compaction is not implemented. No database schema or dependency changes. Source-only; compilation and runtime verification pending.

---

# R818 WIP: Practice session controller

Archive: `zipeek-R818-WIP-practice-session-controller-20261209-131226.zip`

- Separate validated launch and replay services, material resolution, capability preflight, exercise configuration and shared persistence finalization. Replay retains saved material and obtains a fresh logical identity and seed.
- Validate UUIDv7 session identities and typed vocabulary snapshots while retaining canonical string and vocabulary serialization for valid non-Hunt sessions. Move Character Hunt difficulty into its exercise configuration; obsolete Hunt sessions require explicit discard. No migration or silent deletion.
- Reducer-owned launch and replay admission; unmount suppresses obsolete navigation without interrupting admitted persistence. Update regression source for material plan equivalence and persisted Hunt configuration.
- Source-only checkpoint: no compilation, Rustfmt, tests, Docs index generation or runtime acceptance. Existing database schemas, dependencies, artwork, evidence event identity algorithm and Endless ceiling unchanged.

---

# R818 WIP: recorded audio inspector and shared search actions

Archive: `zipeek-R818-WIP-recorded-audio-inspector-20261209-123440.zip`

- Move recorded asset validation into Settings → Speech → Recorded Audio, available for every provider. Search the existing validated index by Hanzi or Pinyin; deterministic five-result pages and debounced lookup do not fetch archive bytes.
- Validate exact recording identity and use the existing audio player for direct playback without synthesis or substitution. Compare normal word pronunciation with the actual provider and selected archive ranges. Export original MP3 bytes, inspect decoded duration, sample rate and channels, and expose revision, offset and size. Source filenames are not in the index.
- Reuse the shared file-export and notification services. Recording row operations use a private revision-correlated reducer and scoped playback cancellation. Add shared clear and clipboard-paste actions to Write Hanzi and the inspector. Preserve the active writing target and invalidate obsolete lookup results.
- Update Speech and writing E2E scenarios, including a synthetic index-only fixture. No compilation, Rustfmt, E2E execution, Docs index regeneration or real audio validation performed. No dependency, schema, dictionary, artwork or audio archive changes.

---

# R818 WIP: acquired material collections and feedback

Archive: `zipeek-R818-WIP-acquired-material-collections.zip`

- Reuse the application notification service for committed Courses acquisition success and failure, and the shared spinner for pending ownership. Keep the contextual map catalogue set-only.
- Share material summary and vocabulary Practice action presentation between Courses and Profile. Expose acquired Word, Hanzi, Radical, Grammar and Pinyin collections without copying curated membership into mutable personal sets. Select a collection to browse parameterised search and 24-member pages; reuse the existing Hanzi/radical flashcard review. Show authored grammar explanations and Pinyin examples.
- Add versioned, bounded acquisition identity backup and additive restore to Profile. Validate dictionary membership before merge; use the existing native/browser acquisition stores and transaction/readback semantics. No ownership deletion or recognition credit.
- Preserve dictionary and personal database schemas, dependencies, curriculum and V28 SVG. Existing vocabulary Practice snapshot bounds remain; scored non-vocabulary Practice and recognition contracts remain open. No Cargo, Rustfmt, tests, Docs index regeneration or runtime acceptance performed.

---

# R818 WIP: browser transport and Courses architecture

Archive: `zipeek-R818-WIP-browser-client-courses-refactor-20261209-113405.zip`

- Inject a reusable browser GET client and static-asset resolver through application context. Share HTTP status, cache policy, cancellation, typed failures and decoded response limits between Docs and the world artwork loader. Preserve same-URL revalidation and independent SVG distribution. Private transparent cancellation lease uses Deref without exposing AbortController to callers. Enable ReadableStream and ReadableStreamDefaultReader on the existing web-sys dependency; no version or lockfile changes.
- Replace primitive geographical identity lists and fragmented artwork state with a shared typed inventory and revision-correlated reducer. Admit retry through the reducer, correlate attachment failure, abort obsolete requests, reject stale completions.
- Encapsulate Courses state and commands; validate world regions, feature IDs and association counts. Use typed catalogue requests and per-set acquisition state, preserving committed ownership and named retry operations. Split the set-only catalogue into focused components. Preserve six-set pagination, local vocabulary Practice launch and map interaction implementation.
- Move material progress refresh scheduling to one app-level provider under pedagogical coordination. Coalesce learning notifications, retain committed rows on refresh failure and let Courses consume the projection rather than independently refreshing it.
- Preserve V28 SVG bytes, dictionary schema, material membership, learning evidence and personal storage contracts. No regeneration required for these source changes.
- Source-only continuation: no Cargo compilation, Rustfmt, test execution, Docs index generation or runtime acceptance. Stream bindings and changed cross-crate contracts require compiler acceptance. GET transport covers static resources; broader API clients, full map gesture/DOM decomposition, overlapping multi-set progress, remaining pedagogical domains and Practice persistence debt remain open.

---

# R818 WIP: lazy Courses SVG resource

Archive: `zipeek-R818-WIP-lazy-courses-svg-20261209-110200.zip`

- Remove compile-time embedding of the Courses map. Fetch `courses/world.svg` asynchronously through the browser capability layer, using the deployment document base for desktop, browser development and hosted `/zipeek/` assets.
- Preserve independent browser HTTP caching. Explicit retry conditionally revalidates the same URL without cache-busting parameters.
- Validate SVG namespace, allowed structure, illumination mask and all 392 authoritative feature identities before attaching the opaque parsed node. Reject unsafe content and oversized responses.
- Own loading, ready and failed states in a Courses resource hook. Use the shared spinner and an icon-only retry control; prevent concurrent retry admission, reject stale completions and abort obsolete requests.
- Parse and attach once per map lifecycle. Preserve existing camera, gestures, selection, acquisition and illumination updates without refetching or rebuilding the artwork. Detach on cleanup.
- Preserve the accepted V28 artwork byte-for-byte: 8,121,409 bytes; SHA256 `fd7a4def2e5adbe1b179badfe7724a8da5717b9160fb7a28e35f0e23b2731323`. No dependency, manifest, geometry or feature-identity changes.
- PASS: debug and release WASM compiler checks for `zipeek-web` and `zipeek-browser`, with existing web warnings (202 debug, 206 release).
- PASS: static SVG inventory/checksum and preserved map interaction source comparisons. Formatting, Docs regeneration/source asset validation and source ZIP integrity checks are completed during handoff.
- No test suites or desktop/browser runtime acceptance run, following the user's direction. This is a compiler-checked WIP source handoff; runtime acceptance remains pending.

---

# R818 WIP: web module import cleanup

Archive: `zipeek-R818-WIP-web-import-cleanup-20261209-101339.zip`

Continues the architecture audit's technical-debt work. No test suites, desktop/browser acceptance, database generation or audio workflows were run.

- Replace redundant implementation-level `crate::` and `super::` paths with explicit module-level imports throughout the web crate. Full module paths remain in import and re-export declarations.
- Clean up 143 web modules spanning Practice, startup/shell, Courses, Hanzi, repository hooks, browser capabilities, diagnostics, Settings, Simulator, Statistics, Sentence Bank and Translation. Practice history capture, submission, finalization and discard use imported operations.
- Import application/dependency types, functions, service errors, identities and view components explicitly. Descriptive aliases distinguish draft/exercise translation directions, browser/native database errors, JavaScript/Rust errors, image selection, transformation helpers, provider model discovery, browser window access, writing summary and formatting results.
- Move all local use declarations to module boundaries and replace the grammar-function and game-flow enum wildcard consumers with named variants. Group related imports and preserve release-only deterrent and debug-only refinement import guards. Remove explanatory comments in touched modules; owning UI architecture documents the preserved boundaries.
- Preserve function bodies apart from imported names, qualified type spelling, explicit enum variants and formatting. No route, persistence ownership, storage generation, cancellation, consent, submission policy, UI text, SQL, serialized values or dependency changes.
- PASS: debug WASM `cargo check --locked --target wasm32-unknown-unknown -p zipeek-web`, with 202 warnings.
- PASS: release WASM `cargo check --locked --release --target wasm32-unknown-unknown -p zipeek-web`, with 206 warnings. This includes the release-only startup path.
- PASS: static scans find no local use declarations or redundant fully qualified application/browser/dependency references in web implementation bodies. Full paths remain in imports, intentional serialization namespaces and macros. String-literal sequence comparison preserves all 143 changed modules' literals, accounting for the additional matching release import guard.
- Rustfmt, Docs regeneration/source asset validation and ZIP integrity/layout checks are completed during handoff. Compiler checks are not runtime acceptance, and warnings remain visible.
- Other workspace crates and the remaining architecture backlog still require contextual review. Earlier artifact integration fixture failures are unchanged.

---

# R818 WIP: generator repository technical debt

Archive: `zipeek-R818-WIP-generator-repository-cleanup-20261209-010646.zip`

Continues the architecture audit and review-location queue with source refactoring. No test suites, desktop/browser acceptance, database generation or audio workflows were run in this checkpoint, following the user's instruction.

- Replace the large lexical repository root with private modules for values, bounded batch writing, entry rows, metadata, sentence links, source records, projections and artifact table inventory. Directory roots contain declarations and deliberate exports; the repository writer coordinates the existing insertion stages.
- Centralize checked integer/text/NULL and enum conversions, including difficulty values. Keep row assembly separate from database execution and shared prepared-batch lifecycle.
- Preserve the 2,048-row limit, prepared full-batch reuse and tail handling, parameter order, metadata/entry/sentence/projection order, source-before-resolution publication and existing SQL. The importer remains the transaction/rollback owner.
- Use explicit imports in touched code, remove the explanatory importer comment and retain existing batch regression coverage in its new owning module.
- Remove four crate-wide warning suppressions from the generator. Move test-only imports to their owners. Catalogue prompt definitions and slug collections, which have no production consumers, are materialized only during test compilation; production validation and hierarchy construction remain unchanged.
- Existing world query checks drain their results rather than silently aborting lazy results on drop. They were compiled, not executed.
- PASS: `cargo check --locked -p zipeek-db-gen --all-targets`, without generator warnings or blanket suppressions. This compiles targets without running tests.
- PASS: Rustfmt and diff whitespace checks; static comparison confirms entry row assembly differs only in imports, visibility and formatting.
- Documentation index regenerated and source assets checked during handoff. Source ZIP integrity/layout is checked without running test suites.
- No dependency, lockfile, source data, schema, evidence, stored personal data or generated database changes. No runtime/performance improvement is claimed. Earlier artifact-fixture failures and broader Clippy findings remain outside this source refactor.

---

# R818 WIP: Package A compiler and source handoff recovery

Archive: `zipeek-R818-WIP-compiler-recovery-20261209-005723.zip`

This is a compiler-checked WIP checkpoint, not accepted Package A or a major release. Packages B/C are not started. The architecture audit and review-location TSV remain the contextual backlog.

Changes:
- Fix the reproduced E0425 by using the shared 2,048-row bulk constant for difficulty insertion; use explicit generator/world imports.
- Move generator lexical repository and world roots to `mod.rs`, correcting the relative projection SQL path. SQL behavior and authored inputs are preserved.
- Fix three missing serialization borrows in the lexical-source CLI.
- Move obsolete CLI generator regressions to the standalone generator binary. Reject invalid `RUST_LOG`; retain the default when absent.
- Restore artifact regression references to the retained canonical fixture. Copy staged test inputs instead of hard-linking them, preventing fixture filtering from modifying authoritative source files. Add a regression for source isolation.
- Add Unicode ZIP local/central UTF-8 header and native round-trip coverage, plus an explicit full-handoff native unpack/source-equality gate under `target/`. Give parallel pack-test fixtures an atomic sequence so Windows clock resolution cannot produce shared directories.
- Apply the required workspace Rustfmt pass. Other Rust paths outside the focused recovery modules contain formatting changes only.
- Correct the documented idiom filename to `chinese_idioms_and_sayings.json`, matching current source metadata. Preserve the existing release notes below.

Verification:
- PASS: `cargo fmt --all -- --check`; `git diff --check`.
- PASS: `cargo check --locked --workspace --exclude zipeek-web --exclude zipeek-pedagogy-worker --exclude zipeek-browser`, with warnings.
- PASS: `cargo check --locked --target wasm32-unknown-unknown -p zipeek-web -p zipeek-pedagogy-worker`; web reports 202 warnings.
- PASS: 45 generator library tests; four standalone generator CLI tests; staged-input isolation regression; 64 CLI unit tests. Full handoff test is ignored in ordinary runs and invoked explicitly during packaging.
- PASS: `cargo make db-full` and installed `zipeek-cli db-browse-check`. Schema 8, DuckDB/storage v2.0.0; 147,859 entries, 64,187 playable characters, 9,574 stroke references. Database 283,652,096 bytes; gzip 77,308,015 bytes. Previous installed dictionary backup retained under `target/db-workflow/backups/`.
- PASS: `cargo make audio-install`, reusing 10,304 cached Git objects; 8,596 words and 1,707 syllables, 45,683,592 packed bytes.
- PASS: Docs generation and source asset validation for 211 documents, including final documentation changes.
- FAIL: artifact integration suite, four export/read-only/empty-dictionary scenarios lack isolated `cedict_ts.u8`. Compilation references and staging safety are repaired; the fixture must still be rebuilt for current ingestion. No assertions were removed or relaxed.
- FAIL: focused native and WASM Clippy with `-D warnings`; existing findings in assets, geography, data protocol, pedagogy, exercises and games. Full warning-free acceptance is outstanding; no suppressions added.
- NOT RUN: full workspace tests, linked desktop executable/installer build, browser/E2E acceptance and actual spill-query profiling. Native check is not a linked desktop build.
- PASS: full-source ZIP release discovery, native CRC/path/size-guarded unpack and byte equality for 2,686 source files. Unicode ZIP regression checks bit 11 in local and central headers and restores the original content.

No dependency or lockfile changes, schema/evidence changes, personal storage reset, source membership edits or source-data renames. Dictionary/audio regeneration used their owning commands; generated binaries remain excluded from the source ZIP. Prior incompatible personal formats are not migrated or deleted.

---

# R818 WIP: database performance and native spill limits

Archive: `zipeek-R818-WIP-database-performance-20261209-003254.zip`

- Dictionary schema 8: generated ambient Hanzi projection, selective material membership indexes and artifact copy/snapshot validation. Regenerate and install via `cargo make db-full`.
- Personal schema: five secondary lookup indexes and relational logical session identity across normal inserts, simulator, Arrow transport, recognition, recovery and Statistics. Use fresh personal test storage after backup; old database files are not migrated or automatically removed. Serialized evidence remains version 4.
- Simplified dictionary substring and HSK predicates; pure Hanzi Write Hanzi search uses Hanzi mode; daily activity aggregation grouped by day.
- Native runtime spill directory outside checkout, configurable per-connection 4096 MiB default, optional explicit memory limit, 500 ms slow-query warnings and opt-in query-start traces. No browser/generator runtime resource changes.
- No dependencies, material membership, canonical lexical identity, SVG or audio changes. No Cargo, Rustfmt, database generation, runtime or Docs index checks. Actual performance and culprit query unverified; detailed operator profiling remains outstanding. ZIP integrity and static source checks only.

# R818 WIP: DuckDB spill exclusions

Archive: `zipeek-R818-WIP-duckdb-spill-exclusions-20261209-001840.zip`

- Exclude `.tmp` directories and `duckdb_temp_*` entries from Git and native archive packing/extraction. Add extraction regression cases.
- No active spill cleanup, query, runtime storage configuration, schema or dependency changes. The excessive spill requires separate query profiling. No compilation or tests performed.

# R818 WIP: standalone Write Hanzi controls and loading feedback

Archive: `zipeek-R818-WIP-writing-controls-20261209-001631.zip`

- Standalone segmented progress reflects assessed handwriting only. Watch demonstrates the reference independently, without replacing accepted segments, altering their accessible values, or restarting the bar. Remove obsolete replay-progress styling and the visible completion label; increase separation from the control row using Tailwind utilities.
- Completed standalone characters disable Undo and guide toggling at the control and reducer boundary. Reset and Watch remain available. Character navigation and the existing stricter scored Practice completion lock are unchanged. Guide is disabled during drawing/animation or unavailable reference data.
- Write Hanzi vocabulary search retains its themed accessible in-field spinner during debounce and loading, including saved-set loading. Remove duplicate visible Searching and Loading vocabulary labels; retain meaningful error and empty-result states.
- Standalone replay stability E2E scenario authored against the current Write Hanzi route; not executed. No Cargo, Rustfmt, Tailwind compilation, database generation, browser tests or Docs index regeneration. Source-only archive checks, no dependency, dictionary, personal schema or learning evidence changes.
- Based on the incremental Practice evidence checkpoint. Previous rebuild/reset requirements still apply if upgrading from an older incompatible evidence format. No additional reset required for this UI correction. Audio feedback/prefetch remain outstanding.

# R818 WIP: incremental Practice learning evidence

Archive: `zipeek-R818-WIP-incremental-practice-evidence-20261209-001114.zip`

- Fixed sessions capture the shared segmented submission preference (completion, default, or after each round); Endless ignores that choice and always submits completed rounds incrementally. Learning-history consent remains mandatory.
- Capture eligible round time before local progress persistence; immutable round event IDs, locked pending replay and discard reconciliation use the existing personal repository. Notify the pedagogical coordinator on successful commits. Saved evidence survives interruption; active retry and existing session recovery paths retry pending work.
- Logical session IDs flow through direct, native/browser and worker recognition projections. At most one qualifying success per item per logical session. Statistics counts distinct logical sessions; history currently displays incremental rounds separately.
- Evidence/recognition projection format 4; material projection version 3. Rebuild the pedagogical worker. Previous saved sessions/evidence/summary formats are incompatible; use disposable fresh personal storage or explicitly reset obsolete history after backup. No automatic deletion or migration. No dependency or dictionary schema change. The existing Endless 1,000-step ceiling is unchanged.
- Native regression authored for duplicate round replay and recognition cap; not executed. Source-only ZIP and static reference checks; no Rustfmt, Cargo compilation, tests, database generation, Docs index regeneration or runtime acceptance. Audio loading feedback and TTS lookahead are not part of this checkpoint.

# R818 WIP: persistent text-to-speech audio cache

Archive: `zipeek-R818-WIP-persistent-tts-cache-20261208-235018.zip`

- Native TTS only: successful synthesis cached as canonical WAV on disk and in the existing memory LRU. The HTTP encoder and STT upload/live paths are unchanged. Cache keys use SHA-256 and the actual startup asset fingerprints, fixed synthesis identity and input text; filenames contain no plaintext text.
- Dedicated `tts_cache` module separates configuration, identity, disk, memory and request coordination. Default 512 MiB/4,096 entries, 16 MiB per file, configurable directory and size; zero disables persistence. Atomic WAV publication, strict header validation, disk recency eviction and stale partial cleanup. Per-key request serialization and bounded admission preserve existing synthesis worker backpressure. Disk failures warn and fall back to successful memory-only operation.
- Native tracing initialization added; disk hits and writes are visible at INFO. Windows default `%LOCALAPPDATA%/Zipeek/speech/tts-cache`. Restart after model changes. Cache revision must advance for synthesis-code changes. Single service owner per directory; no interprocess locking. Memory hits do not update disk recency. Audio content remains private data; manual cleanup while stopped is supported.
- Reuses already resolved workspace `sha2` 0.11.3 (direct dependency added to speech crate, no new package/version). No dictionary, personal schema, audio source or STT changes. Existing upstream audio filename fix retained.
- Regression cases authored for reopen, truncated WAV, eviction, key separation and duplicate requests. Source-only: no Cargo, Rustfmt, model inference, runtime cache or Docs index checks. Full unpack command not executed. Historical documentation refers to a non-ASCII idiom filename absent from the supplied baseline; actual existing source filename preserved.

# R818 WIP: recorded audio filename normalization

Archive: `zipeek-R818-WIP-audio-filename-normalization-20261208-234217.zip`

- Fix the reported `cmn-_hm1.mp3` rejection by removing a single leading underscore in the syllable namespace before existing normalization and validation. Word keys, MP3 validation, duplicate-object handling and conflicting-key errors are unchanged.
- Regression cases added for prefixed syllables, malformed names and collisions. Existing cached Git objects can be reused by `cargo make audio-install`.
- No dependency, schema, source-data or personal learning changes. ZIP static checks only; Rustfmt, Cargo, tests, full upstream inventory and audio installation not run.

# R818 WIP: single-success-per-session recognition

Archive: `zipeek-R818-WIP-single-session-recognition.zip`

- Removed the configurable session credit cap from Settings, recognition policy, and serialized evidence. One qualifying correct observation per item per completed session is enforced across day/policy boundaries. Repeated correct observations remain in history but do not add recognition successes; mistake handling is unchanged.
- Four recognition controls remain. Defaults remain seven days, 24 hours, ten daily successes and three minimum sessions; the fixed cap makes ten distinct sessions necessary. Fast preset is 1 day / 0 hours / 3 successes / 1 minimum session (three actual sessions). Immediate manual test: 1 / 0 / 1 / 1.
- Simulator now schedules ten independent sessions across three existing daily time bands; recognition and native persistence fixtures updated. Stats explanation and owning documentation corrected.
- Evidence/recognition projection version 3, material progress projection version 2. Rebuild the worker. Prior serialized policy, learning evidence and saved sessions are incompatible; use fresh disposable personal test storage or explicitly reset after backing up wanted records. No migration or automatic deletion. Existing dictionary schema 7 and assets unchanged; no dictionary regeneration specifically for this change.
- Source-only handoff. ZIP integrity and static reference checks only; no Cargo, Rustfmt, Tailwind, database generation, Docs index regeneration, tests or runtime acceptance.

# R818 WIP: Courses acquisition catalogue and shared recognition controls

Archive: `zipeek-R818-WIP-courses-catalogue-shared-controls-20261208-233259.zip`

- Courses contextual widget contains only paginated acquirable material-set cards (six sets per page). The material-kind icon, title, member and learned counts, acquisition and acquired state, and vocabulary Practice action are displayed. No individual-item preview, coordinate heading, vocabulary list or character grid.
- The world camera starts in aspect-preserving viewport-cover mode, supports initial bounded panning, cursor-anchored wheel zoom, touch pinch, double-click zoom, fit and viewport resize handling. The opaque themed canvas hides the decorative wallpaper; panel visibility does not remount or resize the map. Artwork and all 392 geographical/material associations are unchanged.
- Extracted the existing Simulator themed range field into shared browser UI. Simulator and recognition settings now use the same track, thumb, exact-value editor and typed callbacks. Tailwind hides the number field's native spinner chrome; native keyboard semantics remain. Settings use a responsive two-column layout and shared icon control classes. No new stylesheet or dependency.
- Recognition bounds and defaults unchanged. Qualifying days 1–365; interval 0–24 hours; daily successes, distinct sessions and session credit cap 1–1,000. Only interval accepts zero. Multiple qualifying days still require consecutive local calendar dates. For immediate manual testing use 1 day / 0 hours / 1 success / 1 session / 1 credit. The existing fast preset remains 1 / 0 / 3 / 1 / 3.
- Previous dictionary batching, offline Matching, material progress and Practice integration are included. No new schema change or dictionary regeneration requirement beyond the existing schema 7 checkpoint. No additional personal data reset requirement.
- Static source/ZIP inventory and CRC checks only. No Rustfmt, Cargo, Tailwind compilation, database generation, Docs index regeneration or runtime acceptance performed. Existing grammar/radical/Pinyin recognition and editorial refinement remain outstanding.

- Lexical ingestion now shares the 2,048-row batch size and reuses full-batch prepared statements per table. Final partial batches are prepared separately. Authored IDs, raw records and source resolutions use the same streaming writer. Raw records are inserted before dependent resolutions, preserving foreign keys and the existing transaction. No schema, dictionary inputs, material assignments, dependency pins or personal learning changes.
- INFO reports table starts, known expected rows, cumulative completed batches, elapsed times, throughput, projections, material import, artifact copying, commits and FTS construction. DEBUG reports per-batch and preparation timings. No per-row logs. One long batch or SQL statement may remain silent until completion.
- Regression authored for repeated full batches, tail, NULL/empty/Unicode values; not executed. Source-only handoff: no Cargo, Rustfmt, native generation, runtime benchmark, tests or Docs index regeneration. No speedup claimed without measurement.

# R818 WIP: offline Matching and manual recognition loop

Archive: `zipeek-R818-WIP-offline-matching-20261208-230147.zip`

- Matching is dictionary-only. Removed the optional generated Matching workflow, setup and stored configuration fields, generation dispatch, generated-instance variant, protocol parser and dedicated AI-server schema. Other AI exercises unchanged. Obsolete generated Matching sessions must be discarded explicitly; no migration or automatic deletion.
- Retains the previous R818 material-progress checkpoint, all 392 V28 assignments and original SVG geometry, dictionary schema 7 and Tailwind-only Courses presentation.
- Settings → Learning → Progression now exposes the five recognition policy parameters, an explicit fast manual-test preset (1 day, 0 hours, 3 successes, 1 session, 3 credits) and a restore-defaults icon. Default policy remains 7 days, 24 hours, 10 successes, 3 sessions and 4 credits.
- Practice captures the current policy at launch/replay. Learning evidence version 2 records it; native/browser recognition queries and worker evidence consume it. Changed policy starts a new pending streak without revoking an earned award. Strict recognition mistake handling is retained. Enable learning recording before manual testing.
- Acquired vocabulary can be selected in Practice, or opened directly using the play icon in the acquired map panel. The local Matching/Multiple Choice launch rechecks ownership, material kind and canonical vocabulary eligibility and snapshots up to 1,000 IDs. No duplicate personal Word Set is created. The acquired union and other exercise types are deferred.
- Canonical local unassisted vocabulary meaning rounds with at least four unique visible choices qualify for recognition. The last Matching pair is supporting-only. Assisted formats remain supporting-only. Seeded answer shuffle removes the fixed reverse-order cue. Candidate shuffle before visible-choice deduplication permits alternate same-Hanzi identities to appear across rounds.
- Map panel shows learned/total from the existing projection. Feature illumination remains independent of acquisition.

Manual smoke test after build and dictionary installation: enable learning, set policy to 1 day / 0 hours / 1 success / 1 session / 1 credit, acquire a vocabulary set, select its play icon, complete a local Hanzi/meaning Matching session (at least four pairs, Pinyin and audio off), return to Courses and compare learned count and feature brightness. Use three successes for repeat-evidence testing. Restore defaults afterwards. Awards earned under relaxed policy remain earned, so use disposable personal test storage if permanent awards are unwanted.

Compatibility: dictionary regeneration to schema 7 is required if still using an earlier installed dictionary. Evidence format 1 and older in-progress sessions are not compatible with this format; back up any wanted personal records and use fresh test storage or explicitly reset obsolete learning history and sessions. No automatic deletion, migration or old-format reader is included.

Verification: static source review, ZIP inventory/CRC checks and unchanged dictionary authoring/atlas files compared with the previous archive. No Rustfmt, Cargo compilation or tests, Tailwind compilation, dictionary generation, Docs regeneration, browser/desktop manual acceptance or performance tests performed. Runtime and compiler issues may remain. Grammar, radical and Pinyin recognition, broader Practice integration, editorial refinement and production visual acceptance remain outstanding.
