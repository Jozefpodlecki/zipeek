## Sentence translation test corrections (2026-12-01)

Source snapshot: `zipeek-source-0.1.0-20261201-173822.zip`. The ZIP contains the current project source with the corrected tests applied, using the native source-snapshot root layout. Packaged dictionary/model files and generated build/vendor outputs remain separate under the existing source archive contract.

Updated stale AI-server fixtures, current binary Postcard and pinyin response expectations, visible-word tile matching, submit/setup selectors, assessed outcomes, HSK6 direction selection, Endless queue assertions and database readiness polling. No application implementation, manifest pin, dictionary or learner-data format was changed by this correction task. The root lockfile was reconciled with the existing Postcard configuration; four required transitive packages were added and no existing package/version pair was removed or upgraded.

Verification: 63 AI protocol tests, 65 AI server unit tests, seven server contract integration tests, five translation reducer tests and all 81 E2E harness unit tests passed. All 23 final Chrome scenarios passed: eight realtime scenarios at each deployment base and seven deterministic HTTP scenarios. Root/Pages WASM builds passed; every final scenario has a validated video, and representative screenshots were reviewed. All E2E targets type-check and focused Rustfmt checks pass.

The full workspace suite, real GGUF inference and Tauri acceptance were not run. Existing workspace formatting and strict E2E Clippy findings remain. Windows test builds used command-scoped matching native C runtime flags and cached Chrome drivers. See [completed verification](docs/archive-history/completed/2026-12-01.md#sentence-translation-test-correction-after-current-implementation-changes-2026-12-01) and [test instructions](docs/testing-quality/e2e/e2e-architecture.md#windows-native-test-build).

## R711 technical debt remediation batch 2 (2026-12-01, unverified WIP)

- **Image inference (#8):** `ImageBackend::generate` now returns `ImageGenerationError`, preserving the inference error source and differentiating a failed Tokio blocking worker from model inference. The existing user-safe job error text is unchanged. Focused error-source regression test added.
- **Realtime browser transport (#9):** `TextSocket` now returns `TextSocketError` for connection, endpoint and send failures; event handlers distinguish unsupported frames from WebSocket transport failure. The web AI caller preserves the existing user-facing connection guidance. Added typed error classification tests.
- **Grammar exact-example lookup (#14):** replaced a 550-point scan per invocation with an on-demand `OnceLock<HashMap<...>>` index. Duplicate examples remain supported, existing marker candidates and result ordering are unchanged. Added catalogue index identity/coverage test.
- **Practice observation inbox (#3, partial):** inbox reads now verify the enumerated key set and record values are unchanged during the read, returning an explicit error instead of accepting an observed mid-read mutation. This is best-effort detection, **not atomic snapshot isolation**. Existing post-save reconciliation on session restore is retained.

Unresolved high-risk persistence work (#1–#3): `localStorage` provides no cross-tab compare-and-swap, multi-key transaction or atomic erase. The remaining fix requires a separately approved authoritative storage design (for example a coordinated IndexedDB transaction) and recovery semantics. This batch does not claim such guarantees, add dependencies, migrate saved records or change browser storage keys. There is no browser/Selenium verification or Rust toolchain in the authoring environment; all Rust compilation, locked tests, Clippy, WASM and native image-model checks are outstanding.


## R711 audit remediation batch 1 (2026-12-01, unverified WIP)

Completed audit candidates #6 and #7: generated exercise validation uses a typed `GeneratedInstanceError` with distinct decode, size, exercise-kind, vocabulary, sentence, narrative, matching, and image variants. The generation service preserves `GenerationError` through orchestration. Human-readable formatting happens only when persisting an exercise generation failure to the existing session `Failed(String)` state. No schema, dependency or application-visible validation behavior changed. Added focused typed-error assertions. The high-risk #1-#3 browser persistence changes remain pending: `localStorage` offers no cross-key atomic transaction and the audit did not approve a specific authoritative storage/locking design. Remaining audit candidates are also pending. Rustfmt, Cargo and WASM checks were not run in this environment.

## R711 WIP: catalogue-backed grammar findings (2026-12-01)

Added a grammar-catalogue matcher to `zipeek-pedagogy` with stable `(course region, point index)` identities for all 550 currently packaged grammar points. Exact catalogue-example matches are distinguished from explicitly curated two-marker sequence candidates (13 rules). The Sentence Translator shows these catalogue findings separately from AI observations, retaining their provenance. No generic label/description substring classifier is used as proof of grammar. Other catalogue patterns remain unmatchable in arbitrary sentences until audited match rules exist. Added focused tests for coverage, ordered markers, multiple patterns and false positives. No dependency or saved-data format change. Rust toolchain, WASM, browser and linguistic-quality tests were not available in this authoring environment.

## R711 WIP: realtime protocol errors and multi-observation grammar evidence (2026-12-01)

Refactored Postcard realtime requests/frames into dedicated modules with typed protocol errors. Response accumulation uses typed failures and an explicit lifecycle state; browser and server adapters preserve their existing boundary-facing diagnostics. Split sentence insights into grammar evidence, classification, and lexical coverage modules. Multiple anchored observations, repeated spans, and heuristic families can now be collected without claiming canonical grammar-pattern IDs or changing the catalogue. Catalogue-driven matching remains a separate unverified language-accuracy task. No dependencies changed; Rustfmt, Cargo tests, WASM and browser acceptance have not been run in the authoring environment.

## R711 WIP: Global Matching assessment and Practice progress (2026-12-01)

- Added Settings > Learning > Assessment with Matching mistake tolerance: strict (0), allow 1, allow 2; default strict. Not part of Practice exercise setup.
- Persisted global tolerance in preferences; new Practice sessions snapshot the choice and retain it for resumption. Stored sessions reject values outside 0..=2.
- Completed Matching rounds return Correct only within the saved tolerance; otherwise Partially correct. The original mistake count, attempts and per-item learning evidence remain intact.
- Changed summary verdict bar to use the active theme with distinct patterned Partial and muted Incorrect segments rather than fixed green, amber and red.
- Increased horizontal creature underlay visibility at zero progress; progress still measures exercise completion independently of mistakes.
- Added grading, preference and session persistence tests. Rustfmt, Cargo, WASM compilation, and browser acceptance have not been run; this is an unverified source candidate.

## R711 WIP Write Hanzi workspace redesign (2026-12-01)

- Expanded the desktop word-picker column and aligned both main panels to a shared height.
- Replaced native Word Set select with accessible, searchable autocomplete for large collections. The word search uses a placeholder with an accessible name, not redundant labels.
- Preserved visible results and their selected state when choosing a word; removed duplicate selected-word panel and verbose result counts.
- Moved pinyin beneath the Hanzi word and added compact previous/next character controls with keyboard-accessible buttons.
- Switched canvas and progress styling to current theme tokens, removing fixed blue canvas fill and accent colors.
- Added a pure autocomplete filtering test for 100 Word Sets.
- Character and Radical Study Sets remain separate persisted item types and are not yet integrated into this picker.
- Source-only WIP. Cargo/rustfmt/WASM/browser verification not run in this environment.

## R711 Practice first-launch and translation validation fixes (2026-12-01, unverified WIP)

Fixed saved generated Sentence Translation validation after the addition of pinyin by including the saved pinyin in the reconstructed validated sentence. Tile integrity checking remains strict, and a regression test covers both valid pinyin-containing exercises and altered tiles. The initial loading state now says "Loading practice" because it also runs when opening a newly created session, not only when resuming one. The approved Practice setup cleanup removes redundant path instructions, shortens the saved-profile empty state, softens selected path borders, makes exercise cards more compact, and lists the debug-only Test Exercise last in All. No dependency or persisted schema changes. Rust/WASM compilation and live desktop acceptance remain unrun.

## R711 WIP: Latin typography and text hierarchy (2026-12-01)

Added Inter to the existing frontend Google Fonts request and set the Latin UI font stack with offline system fallbacks. The user-selected Chinese font remains untouched. Added semantic secondary and tertiary text tokens and applied them to Practice skill navigation, exercise descriptions, and service badges. Adjusted global muted colors for clearer light/dark legibility without changing individual palette accent colors or selection behavior. No Cargo dependencies or data contracts changed. Font delivery still depends on the existing Google Fonts request; fully offline Inter is not bundled in this handoff. Source checks and ZIP integrity checks only; Cargo/WASM and real-browser palette contrast acceptance remain outstanding.

## R711 WIP: Recognize Hanzi dual engine and feedback (2026-12-01)

Added separate Recognize strokes and Recognize with AI actions. Offline recognition ranks drawn strokes against the existing dictionary stroke medians using bounded normalized geometric comparisons; uploaded images continue to require the AI method. Added typed per-engine busy/error state, Suggestions-only feedback and no-match handling. Input is retained after failure, and dictionary lookup remains authoritative for candidate detail. No new crate dependency, persistence, model download or external data flow. Added geometry/reducer regressions and updated maintained recognition documentation. Source/archive checks only; Cargo, WASM, real recognition quality and desktop/browser tests were not run.

## R711 WIP: WASM DuckDB error boundaries (2026-12-01)

Refactored browser database prepared execution into `DbConnection::execute_prepared`; moved prepared, transaction and JavaScript interoperability failures under typed errors wrapped by `DbError`. Prepared execution-and-close and transaction operation-and-rollback failures preserve both causes. Classified dictionary HTTP, size and checksum errors. Updated the `zipeek-web` database error adapter. No new dependencies or database format changes. Static source checks only, Rust toolchain unavailable; run locked WASM check, tests and browser acceptance after unpacking. The broader row-decode and persistence error partition remains for a later separately validated change.

## R711 WIP Postcard realtime and speech transport (2026-12-01)

Migrated Local AI realtime WebSocket frames and live speech STT WebSocket frames to typed Postcard binary payloads, using Postcard 1.2.0 and existing shared Serde types. The speech protocol is shared through `zipeek-tts-stt-client`, while PCM16 audio remains binary. Updated round-trip tests and AI WebSocket integration test transport framing. This is a breaking development transport change: rebuild the web frontend and AI/speech sidecars together. Source-only handoff; Rust builds, Clippy, browser E2E, model inference and live audio verification were not executed.

## R711 WIP Sentence Translation composition and state ownership (2026-12-01)

Refactored generated Practice Sentence Translation into a prompt component, answer-action component, and local evaluation hook. Split the shared word-bank presentation into answer tiles and available tiles; replaced the minimal Boolean with a typed presentation variant and replaced full answer-order props with optional first/last tile identities. The Practice reducer now uses the common bounds-checked tile move implementation. Existing appearance, theme colors, Practice-only hint preferences, scoring, cancellation, and UI text are unchanged. Updated focused unit tests and the owning practice spec. No dependencies or persistent format changes. Native/WASM compilation, rustfmt, and browser acceptance were not run in this environment.

# R711 WIP: Configurable sentence boundary-word hints (2026-12-01)

- Added an opt-in **Highlight first and last words** setting only to Practice > Configure > Sentence Translation. The default is off.
- Persisted the setting in exercise configuration on session launch and passed it only to the generated Practice translation word bank. The standalone Translation route does not acquire the setting.
- Used theme design tokens (`bg-accent-soft`, `bg-brand-action/10`, `border-brand-action`) instead of hardcoded green/blue. First and last word tiles are visually distinct using solid versus dashed border treatment and accessible labels; colors adapt to all theme presets and dark mode.
- Removed learner-facing `data-solution-*` tile attributes. Existing E2E translation tests that depended on reading the solution from the DOM must be migrated to authorized test fixtures; they are not yet migrated.
- Rust/WASM builds and Chrome E2E tests were not run (toolchain unavailable). No dependencies added.

# R711 WIP: Practice categories, translation interaction and Ink crane (2026-12-01)

- Replaced the Exercises Choose stage tab with skill filters alongside Configure. Filtering does not mutate the selected exercise set.
- Reused `SentenceWordBank` for generated Practice translation with a minimal presentation: no extra instructional text, START/END markers or visible word-bank title; added arrow-key reorder support and icon-only Clear/Check.
- Added translation pinyin display configuration to setup options and saved sessions; generated bilingual sentence schema now requests a tone-marked `pinyin` field and the UI shows it only beneath Chinese source prompts. Pinyin quality depends on the model and needs live acceptance.
- Regenerated the compact horizontal Ink crane with plum branches, dimmed the idle artwork, and gave preparing/ready/failed exercise shells a consistent centered card geometry with an internal exit control.
- Aligned the affected creature orientation and exit-control E2E selectors; preserved existing lint allowances and dependencies.
- This is an unverified source handoff: Rust formatting, native/WASM builds, browser tests and real model inference were not executed in this environment.

# R711 WIP: Realtime WebSocket transport extraction (2026-12-01)

- Extracted a private `RealtimeConnection(WebSocket)` into `zipeek-ai-server/src/realtime/connection.rs` with typed receive, send, error and policy-close methods.
- `session.rs` retains request state, concurrency permits, worker routing, cancellation and idle deadline; no realtime wire-frame format, model setting, dependencies or stored data changed.
- Invalid text and binary request frames are now logged by category and closed with WebSocket policy code 1008 instead of silently dropping the connection. Transport failures and send timeouts remain distinct in the connection error type.
- Retained existing crate-level lint allowances as explicitly requested.
- Source and archive checks only. Rust formatting, compilation, unit/integration tests and live Windows/WebSocket tests were not executed in this authoring environment.

# R711 WIP: Local AI reasoning-mode contract (2026-12-01)

- Added `ReasoningMode` (`Auto`, `Disabled`, `Enabled`) to core generation options.
- Added typed `reasoning` to the strict WebSocket request and HTTP completion request; omission defaults to `auto`.
- Mapped the contract into the server request pipeline, with regression tests for serialization, mapping and unsupported modes.
- Preserved the single-Arc `LocalLlama` and separate reasoning-delta channel.
- Kept Sentence Translation on `auto` until real model-template controls are supported. The current pinned llama-cpp-2 chat-template API cannot guarantee explicit disabled/enabled; these modes return a clear invalid-request failure, not a fake success.
- No dependencies, lockfile, persisted data or model modifications. Rustfmt, locked builds, server tests and live-GGUF verification not run: Rust toolchain unavailable in this environment.

## Local AI reasoning-mode contract (2026-12-01, unverified source candidate)

Added typed reasoning modes to realtime/HTTP requests and core generation options. Existing Sentence Translation behavior remains `auto`. Explicit `disabled`/`enabled` modes fail with a clear unsupported-capability error because pinned llama-cpp-2 does not expose template kwargs. No dependency or persistence changes. Native, WASM and live-GGUF acceptance remain unrun.

## Practice session retry and local AI origin diagnosis (2026-12-01, source candidate)

Removed the failed-generation selection button, visible attempt count, and three-attempt generation cap. Retry is a labeled icon-only action; interrupted requests may resume without a fixed limit, and strict validation still rejects stale attempts. The preparing/failed card uses stable minimum height and contains its leave control; Ink crane art now uses horizontal artwork. Supplied curl evidence confirms HTTP 403 origin rejection at 127.0.0.1:1430 even though checked-in defaults allow localhost:1421; inspect and restart the running AI process rather than weakening CORS. Source review only: Rust/WASM, browser and server runtime checks have not been run in this authoring environment.

## Local AI sentence translation realtime (2026-12-01, approved WIP)

The UUID-backed Sentence translation exercise now routes Local AI generation and evaluation through the production AI server WebSocket endpoint. Browser bindings, protocol validation, service orchestration and reducer-owned exercise state remain separate. HTTP providers retain their existing transport. Protocol and reducer tests passed; WASM checking passed after narrow existing DuckDB compiler fixes. Actual server-backed root/Pages Chrome journeys and final validation are in progress. Native GGUF and Tauri WebView acceptance remain separate.

## R711 Learning Simulator timeline engine (2026-11-30, WIP)

A deterministic chronology and recognition evidence validator are implemented behind a development-only Diagnostics preview. The engine has injected end time, seeded activity, independent item targets, three qualifying sessions per day and exact day-stage allocations. The preview is synthetic and does not yet persist, claim mastery, or replace Stats demo projections. The approved repeated-run behavior must atomically replace learner data without confirmation, after validating real catalogue identities and adding both browser and native transaction support. Locked compilation, targeted unit tests, WASM build and browser checks remain pending.

## R711 generated practice composition refactor (2026-11-30, WIP)

The web generated-practice service is split into per-exercise modules with a typed GenerationKind and a narrow NarrativePlan trait. Existing generation and serialization contracts are preserved. The handoff is source-only; WASM compilation and browser regression tests are outstanding.

## R711 async database-generation boundary (2026-11-30, unverified)

The generator imports Unicode using the CLI-owned Tokio runtime, with no runtime constructed inside `import_primary`. The artifact and database-generator command paths await the asynchronous import. The changed tests were converted to Tokio tests. Compilation, formatting and full regression checks are still outstanding and block acceptance. DuckDB operations remain synchronous.

## R711 artifact regression triage (2026-11-30, not accepted)

User-reported generator unit tests: 84 passed. Artifact integration tests: 5 failed, 1 passed. Four failures originate in incomplete small fixtures missing mandatory CEDICT/Unicode/stroke/proverb inputs; the fifth is a stale source-location assertion after SQL extraction. The assertion is corrected; the incomplete fixture tests remain failing until representative verified sources are added. Do not weaken generator source validation, replace small fixture semantics with full production data, or declare the generator production-ready. Rustfmt, Clippy, locked integration tests, published artifact verification and deterministic full builds remain unverified.

## R711 Unicode and stroke persistence architecture (2026-11-30, approved WIP)

Refactored Unicode and Hanzi Writer persistence to named SQL query modules and borrowed-connection repositories. Both now own coherent transactions with explicit rollback error propagation and allocate database parameters per bounded batch; Hanzi Writer JSON row serialization is also batch-local. Added integration tests for successful Unicode import and database rollback/retry behavior. No dependency or schema changes. Source review and ZIP integrity checks only; Rustfmt, locked build, tests, and Clippy are pending because the Rust toolchain is unavailable.

## R711 Unicode decoding runtime boundary (2026-11-30, approved WIP)

The in-memory Unihan ZIP decoder and its importer are now asynchronous without owning a thread or Tokio runtime. The synchronous generator entry `import_primary` owns one current-thread runtime for the Unicode import step, preserving the public generator API and synchronous DuckDB workflow. The scoped decoding worker and its panic error variant were removed. Unicode ZIP tests now use Tokio test contexts. This handoff is source-reviewed and ZIP-integrity checked; Cargo compilation, formatting, and tests remain unverified in this environment. A synchronous generator invocation from an already-running Tokio runtime remains an unsupported nesting case and needs a separate design if required.

## R711 remaining ZIP dependency removal (2026-11-30, approved WIP)

Removed direct `zip` use from the CLI evidence exporter, Unicode importer and archive tests, using `async_zip` for streaming writes and bounded in-memory Unicode extraction. The evidence writer is a distinct module; the synchronous Unicode database API is retained. Source-level dependency searches find no remaining direct `zip` imports, but root Cargo.lock still needs full resolution and all Rust compilation/formatting/test gates are blocked by the unavailable Rust toolchain and registry. This is a source candidate, not an accepted build.

## CLI archive migration (2026-11-30, WIP)

Approved source changes switch pack/unpack entry I/O to `async_zip` 0.0.19 with Tokio adapters, replace remaining `zip` usage in evidence export and the Unicode importer, introduce typed archive errors, and stream deterministic file enumeration. No Rust toolchain or registry access is available in this environment; root Cargo.lock generation, compilation, formatting, Clippy and behavioral acceptance remain blocked. Run `cargo generate-lockfile`, `cargo fmt --all`, `cargo test --locked -p zipeek-cli` and `cargo clippy --locked -p zipeek-cli --all-targets -- -D warnings` before treating the change as accepted.

# Current work

## Direct Hanzi Writer database import (2026-11-30)

Approved implementation and focused hosted acceptance are complete. The generator imports 9,574 original checksum-pinned JSON files directly into DuckDB; writing and the stroke viewer use typed dictionary lookup. The combined browser bundle loader is removed. The installed database is `hanzi-20261130-142831.duckdb`; source paths/medians match all originals, radical export is preserved and both Unicode/Arphic notices are installed. The 10,433-character vocabulary inventory is unchanged and exported to `target/exports/characters.csv`.

Native/WASM checks, focused generator/installer/decoding tests and root/Pages Chrome writing, glyph switching, reload and SQL coverage passed. Existing global formatting/Clippy issues remain separate. See [completed verification](../archive-history/completed/2026-11-30.md#direct-hanzi-writer-json-database-migration). Next: select a decomposition source separately; retain native Tauri and standalone-viewer interaction checks as remaining acceptance work.

## Header dragon proportions (approved, WIP)

Generated a new transparent violet-and-gold dragon with a long, shallow silhouette. The header uses a proportion-preserving raster viewport instead of stretching the former artwork with `object-fill`; narrow layouts retain the head and a screen-reader-accessible brand name. The focused header test target compiles. Root/Pages Chrome checks for desktop/mobile geometry, theme contrast, keyboard details and reduced motion are in progress. Evidence state remains unavailable/unassessed.

## Type Hanzi input browser coverage (2026-11-30)

Completed the approved automated Type/Hanzi coverage: all eight Chrome scenarios passed across `/` and `/zipeek/`, with validated MP4s and captured checkpoints. They cover Hanzi entry/correction, composition/Enter guards, paste-input events, retry evidence, reload, focus and next-round reset. Both harness WASM builds passed after a one-line correction to an existing borrow-lifetime error in the Characters page. See the [completed record](../archive-history/completed/2026-11-30.md). Next: Windows Microsoft Pinyin and mobile IME candidate-window checks remain manual; full E2E acceptance is separate, including the known missing Characters route-matrix case.

## Supplied proverb import (2026-11-29)

The approved importer produces 3,035 `proverbs` rows from the supplied CSV, omitting one empty placeholder and removing `Lit.` labels while retaining the translation text. The original CSV is unchanged. Source attribution, manifest checksums, export/read-only reopening and the installer notice requirement are integrated. Passed 77 generator unit tests, 20 schema/preparation integration tests and six installer tests. The final candidate at `target/db-workflow/generated/proverbs-20261129-final` passed full generation/read-only reopening and all nine artifact file checksums, with 120,970 dictionary entries and 3,035 proverbs. See the [completed record](../archive-history/completed/2026-11-29.md). The installed dictionary and personal data are unchanged. Next: retain the separate dictionary installation/browser acceptance work below; this source handoff does not establish browser acceptance.

## R711 dictionary and learning integration (WIP)

The Rust-native Unicode radical importer reads verified Unihan ZIP inputs. The user reported successful native database generation and read-only artifact verification on 2026-11-29 (120,970 dictionary entries, DuckDB v2.0.0). Radical and stroke-table row counts have not yet been separately audited. Classifier associations and curated CC-CEDICT JSONL ingestion remain pending.

The Characters & Radicals page now offers a 100-region acquisition mosaic, with database-backed browsing of all dictionary characters and 214 Kangxi radicals, persisted Character and Radical study sets, and a simple local reveal/review drill. The collection partition is based on the first listed Kangxi radical, with unassigned characters distributed by Unicode scalar; it is not a curated pedagogical sequence. Advanced exercises do not yet consume these study sets. Grammar retains its Classifiers entry point to Classifier Market.

**Verification update:** The focused Type/Hanzi harness builds compiled the current WASM app successfully for both root and Pages. The new Type journeys passed; course mosaic/inventory acceptance remains pending.

**Next:** Run the locked WASM build and address any further diagnostics. Verify the course mosaic, all-inventory partition, local set persistence and review drill at both `/` and `/zipeek/`. Audit generated radical/stroke table contents and connect acquired sets to the established practice engine after native/browser validation.

**Specifications:** [Schema](../dictionary-data/schema/schema.md), [sources](../dictionary-data/schema/sources.md), and [regeneration](../dictionary-data/schema/regeneration.md).


### R711 WASM integration checkpoint

The latest Characters & Radicals mosaic source has compile-error fixes for missing imports, service typing, Yew composition listeners, action props, and diagnostic props. Local WASM compilation and browser interaction tests remain pending.



## R711 WIP compiler follow-up (2026-12-01)

- Fixed `Write Hanzi` `WordSetPicker` prop construction: convert the borrowed `&[UserWordSet]` to an owned `Vec<UserWordSet>` with `to_vec()`.
- Fixed observation-key identity comparison by comparing `&str` against the formatted `String`.
- These two changes address the reported `E0277` Yew prop conversion and `E0277` string-comparison errors.
- No Cargo build was executed in the packaging environment; further compiler errors, if any, remain unverified.
