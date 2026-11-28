# R706 WIP: Remaining Yew state and lifecycle composition (2026-11-28)

- IconPairs setup now uses one reducer for vocabulary source, HSK standard, and level, so standard changes reset level atomically. Existing board generation and stale-load guards are preserved.
- SessionReminder uses a typed recovery-inventory reducer to keep recovered sessions, corruption warnings, and invalid record counts consistent.
- LocalPracticeSessionPage uses one retry reducer for history and session restoration revisions.
- CloudMatch timer, feedback expiration, and visibility listeners are owned by a dedicated Yew lifecycle hook; gameplay remains in the existing CloudSession reducer.
- DatabaseDiagnostics stores storage statistics and version tags as one metadata snapshot, avoiding partially updated pairs.
- WritingWorkspace uses a named WritingTarget and a single character lookup instead of an anonymous tuple and repeated parsing.
- Added focused state transition tests for IconPairs, SessionReminder, and retry revision ownership.
- No dependency, schema, seed algorithm, or intended visual design changes. Source validation and archive integrity only; Rust formatting, wasm32 compilation and browser tests were not available here.

# R706 WIP: First-batch Yew component composition (2026-11-28)

- Extracted Practice Setup local speech readiness into an isolated hook preserving the existing retry and stale-request behavior.
- Extracted SpeechSettings stateful speech test lifecycle into a controller; view presentation remains in the existing component.
- Extracted Record reference-audio and reading preparation into a dedicated hook, preserving the shared recording-audio resource owner and cancellation guards.
- Extracted the CharacterBuilder tile bank into a presentational component with typed action callbacks, and replaced anonymous drag state with a named type and movement test.
- No dependency, schema, navigation or visual design changes intended. The other six Yew audit targets are unchanged.
- Verification: source-level consistency checks and ZIP integrity only. Rust formatting, compilation, unit tests and browser interaction tests were not run. This is an unverified WIP source candidate.

## R706 WIP: personal storage session completion and Yew audit

- Centralized personal DuckDB session completion in `finish_session`, including explicit close on failed operations and warning logs when both operation and cleanup fail.
- Updated learning history, recognition history and persistence simulator to use the shared completion path.
- Added tests for operation-versus-close error precedence.
- Recorded ten source-reviewed Yew state/composition candidates in `docs/architecture/yew-state-composition-audit.md`. No Yew components have been changed in this handoff.
- Verification: source inspection and ZIP integrity only; Rust formatting, compilation, WASM/browser database tests and component UI tests were not run.

# R706 WIP: Typed recognition history and persistence simulation

- `PersonalRecognitionHistory` and `PersonalPersistenceSimulator` now own an injected browser `Document` and use instance methods.
- Reused `HistoryLock::run` for exclusive OPFS access, retaining typed Rust results and `DbError` without JavaScript serialization round-trips.
- Migrated database diagnostics callers to construct the simulator explicitly.
- Preserved existing recognition evidence validation, transaction/rollback, persisted checkpoint verification, SQL, and OPFS database path.
- No dependency or persisted-data format changes.

## Verification

Static source and archive integrity checks only. Rust formatting, locked tests, wasm32 build, browser OPFS and cross-tab Web Locks contention not run in this environment.

Recommended commands: `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-db`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`. Browser acceptance must include duplicate recognition attempts, conflict detection, simulator checkpoint cycles/reload and lock contention.

# R706 WIP: Browser learning-history architecture refactor

- `PersonalLearningHistory` now owns its browser `Document` and a typed history lock.
- `HistoryLock::run` owns Web Locks/Promise interop and retains typed Rust results without serializing them through `JsValue`; failures preserve `DbError`.
- Introduced validated `HistoryRows` newtype, with explicit conversion back to the existing frontend contract.
- Centralized DuckDB session initialization and table/row access helpers.
- Extracted formatted SQL statements into `personal_history/queries.rs`, preserving table names, prepared statements and limits.
- Borrowed DuckDB connections rather than cloning underlying JavaScript handles.
- Added narrow Rust tests for row validation and newtype iteration.
- Existing recognition history and persistence simulator still use the shared raw Web Locks interface; those separate services were not migrated.

## Verification

Static source and archive integrity checks only. Rust compiler, rustfmt, WASM tests, browser Web Locks and DuckDB operations not run in this environment.

Recommended local checks: `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-db`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`. Verify commit, duplicate commit, reload, count, summary, rows, erase and cross-tab lock contention in browser.

## R706 WIP: shared browser personal-storage infrastructure (2026-11-28)

- Unified DuckDB/Arrow bootstrap, OPFS database location, and verified reopen connection through a browser-only `PersonalDatabase` adapter.
- Reused a typed transaction runner for recognition evidence and persistence simulation, retaining rollback failure detail and explicit checkpoint/readback.
- Centralized recognition and simulator SQL in domain-specific `queries.rs` modules.
- Retained Web Locks serialization, typed personal-data services, current SQL semantics, and existing local data layout.
- Static source and ZIP checks completed; Rust/WASM compilation, browser persistence, transaction rollback, and cross-tab tests remain unverified in this environment.
