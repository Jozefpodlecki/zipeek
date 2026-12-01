## R711 audit remediation batch 2 (2026-12-01, unverified source candidate)

Typed image generation and browser WebSocket transport errors, indexed grammar exact-example lookups and strengthened observation inbox consistency checks are implemented in source. The latter is best-effort mutation detection, not a transactional persistence solution. No dependencies or persistent data formats changed. Rust toolchain unavailable here, so build/tests/browser verification remain outstanding. The next architectural decision is the authoritative transactional browser storage design for session revisions and observation commits.

## R711 catalogue grammar evidence (2026-12-01, unverified WIP)

A conservative pedagogy matcher now identifies exact examples for all 550 packaged grammar points and explicit ordered-marker candidates for 13 authored constructions. The Sentence Translator displays these with catalogue provenance separate from AI-provided grammar observations. Other patterns still require validated match rules; Cargo/WASM, browser and linguistic accuracy checks remain pending.

## R711 realtime protocol and grammar evidence refactor (2026-12-01, unverified WIP)

Typed Postcard protocol/request and response errors, explicit response lifecycle state, and multi-observation grammar evidence are implemented in source. The broad AI observation classifier remains heuristic; canonical curriculum grammar catalogue matching is not implemented and must not be treated as authoritative evidence. Browser/server error adapters updated. Cargo, rustfmt, WASM and browser checks pending.

## R711 Matching assessment tolerance and Practice visual corrections (2026-12-01, unverified WIP)

Approved global Settings > Learning > Assessment tolerance (0, 1, 2) is persisted as a preference, captured into new Practice sessions, and applied to completed Matching rounds. Mistakes and item evidence remain unchanged. The summary's outcome bar now follows the active theme, and the horizontal crane's unrevealed silhouette is more visible. Focused tests are authored; Rustfmt, WASM compile, unit and browser tests are still pending in the source-authoring environment.

## R711 Write Hanzi workspace redesign (2026-12-01, unverified WIP)

Approved changes update the standalone Write Hanzi word picker and theme styling. The picker stays open after a word is selected; Word Sets use name-filtered autocomplete, the search box has no duplicate label, and writing navigation/pinyin placement is simplified. Character/Radical Study Sets require a distinct typed source and are pending. Rust/WASM checks and desktop browser acceptance have not run in this authoring environment.

## R711 Latin typography and contrast pass (2026-12-01, unverified source)

Approved UI-only work adds Inter to the preexisting Google Fonts stylesheet, sets a system fallback stack and introduces semantic text hierarchy used by Practice navigation and cards. The selected Hanzi font and all theme accent palettes remain unchanged. Loading Inter offline requires separately approved asset bundling; this checkpoint uses the existing online font provider with system fallback. WASM compilation and all-preset composited contrast review remain outstanding.

## R711 Recognize Hanzi dual recognition UI (2026-12-01, unverified source)

Approved two-button recognition design implemented in source. Offline stroke matching ranks against dictionary reference medians, with no new dependency or AI service requirement, while existing AI recognition remains available for drawings/images. Errors and no-match results appear within Suggestions and keep the input intact. Candidate quality, WASM compilation, native/browser integration and responsive visual acceptance remain unverified.

## R711 Postcard binary WebSocket migration (2026-12-01, unverified WIP)

Approved work changes Local AI realtime and live speech WebSocket application frames to Postcard binary messages. Shared speech types reside in `zipeek-tts-stt-client`; PCM16 remains binary data. The JSON HTTP endpoints and learning data are unchanged. Source inspection and protocol tests were authored, but no Rust toolchain or browser runtime is available in the packaging environment. Locked Cargo tests, native/WASM compilation, sidecar rebuild, and live inference and microphone acceptance remain outstanding.

## R711 Sentence Translation component refactor (2026-12-01, unverified source candidate)

Approved source refactor extracts the generated sentence prompt, answer actions, and async evaluation hook; splits word-bank answer and available tiles; uses shared validated tile moves and a narrow optional boundary-hint map. The Practice-only setup hint controls, pinyin, visual design, and existing lint allowances remain unchanged. Static consistency checks and archive verification are planned; Rustfmt, locked WASM build, reducer tests, and desktop browser drag/drop acceptance are outstanding.

## R711 Practice skill tabs and Sentence Translation UI (2026-12-01, unverified source candidate)

Approved design implemented in source: category tabs replace the Choose stage tab while preserving selection state; Sentence Translation uses the shared minimal draggable/keyboard-reorderable word bank, icon-only reset/submit, and saved pinyin display option, with generated pinyin added to the strict sentence-pair AI schema. Ink progress uses a compact decorated horizontal crane and a dim idle silhouette. Preparing and ready exercise surfaces use the same card-width/minimum-height treatment, and the X stays inside the outer card. Existing lint allowances and dependency versions are preserved. This changes generated sentence JSON and saved exercise configuration shapes. Rust/WASM compilation, E2E and live-GGUF validation are not run here.

## R711 realtime transport extraction (2026-12-01, unverified source candidate)

Approved narrow refactor moves typed WebSocket frame I/O, outbound timeout, parse errors and policy-close handling into private `RealtimeConnection`. The session continues to own active request lifetime and cancellation. Malformed text and unsupported binary inputs now result in a logged policy-close instead of a silent termination. Existing broad lint suppressions are retained by user decision. No dependency, persistence or wire-contract change. Native compilation, formatting, websocket integration and browser validation remain pending.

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

