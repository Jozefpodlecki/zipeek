## R706 WIP — App stage and theme transitions (2026-11-29)

- Added reusable Animato stage transitions for landing/onboarding and the database-ready handoff.
- Added a first-dashboard entrance when onboarding is completed; no transition on ordinary startup for existing users.
- Added scoped CSS color interpolation for explicit theme and appearance-preset changes, with reduced-motion handling.
- Changes are uncompiled and require browser acceptance for keyboard focus, route changes and theme behavior.

## R706 WIP - Explicit imports and AI service cleanup (2026-11-29)

- Normalized additional explicit imports in selected AI, CLI, E2E and data-generator modules while preserving intentional qualification.
- Removed redundant JSON serialization/deserialization of native AI message arrays in the completion adapter.
- Isolated scene provider-error classification into a named pure helper without changing its categories.
- No dependency, schema, endpoint, persistence or UI contract changes intended.
- As requested, formatting, compilation, tests, linting and archive-validation checks were not performed. Run local Cargo build and provide `build.log` for compiler-driven follow-up.

## R706 WIP - Targeted explicit imports (2026-11-29)

- Normalized 54 repeated, unambiguous type/constant paths into explicit module-level imports across 50 Rust files, with approximately 140 references shortened.
- Left ambiguous identifiers, enum variants, qualified namespaces, existing imports, and ordinary one-off references unchanged.
- No intended application behavior, dependencies, database formats, or project asset changes.
- Validation performed: static replacement/collision screening and full ZIP CRC/inventory verification. Rust formatting, compilation, WASM verification, and Clippy were not run in this environment.

## R706 WIP - Typed speech notifications, CharacterBuilder slots, and monitoring scheduler (2026-11-28)

- Replaced speech status `window.dispatch_event` calls and raw toast DOM listeners with a typed `SpeechNotification` subscription owned by `AppNotifications`. Speech services receive the channel through `AppEnvironment`; toast subscriptions are released on hook cleanup.
- Extracted individual interactive `CharacterSlot` component from `SelectedCharacters`. The parent prepares slot values and owns reducer dispatch, click suppression, and tile-placement validation. Slot buttons retain keyboard, touch, HTML drag/drop and accessibility attributes.
- Encapsulated service-monitor polling ticks and backoff counters in `ProbeSchedule` without changing the existing probe schedule or cancellation behavior.
- Added a unit test checking typed speech notification delivery and unsubscription.
- Verification: static source inspection and ZIP integrity only. Cargo formatting, WASM compilation, unit tests, and browser interaction testing were not available in this environment.

## R706 explicit imports continuation (2026-11-28)

Converted additional repeated, unambiguous fully qualified type and constant paths to module-level imports across 10 Rust files. Qualified standard-library operations, ambiguous names, and low-value one-off paths were retained. ZIP source checks passed; Rust formatting, compilation, tests, and Clippy were not run in this environment.

## R706 WIP explicit imports follow-up (2026-11-28)

Continued the qualified-path cleanup using explicit module-level imports in targeted Rust modules. The change is intentionally restricted to unambiguous symbols, including web hooks, E2E script constants, and service/domain identifiers. No runtime behavior, public contracts, dependencies, or storage formats were intentionally changed. ZIP structure and unchanged-entry integrity checked; Cargo formatting, compilation, and Clippy remain unverified in this environment.

## R706 WIP: Practice Session Store ownership and inventory subscriptions (2026-11-28)

- Construct `PracticeSessionStore` once in `AppEnvironment` with its local storage and application session notification channel. A focused `use_practice_session_store` hook retrieves the injected capability; non-Yew launch and history functions receive it explicitly.
- Replace repeated constructor calls in Practice Setup, local Practice session lifecycle, and the recovery reminder. Add `use_practice_session_inventory` to subscribe to in-app session changes and cross-tab browser storage changes, release listeners on unmount, and memoize inventory decoding between notifications.
- Derive the reminder's recoverable/warning presentation from the shared inventory result rather than maintaining a separate reducer snapshot. Session creation, revision checks, storage keys, and persistence behavior are unchanged.
- Added a focused reminder inventory test. Existing notification subscription tests remain. Rust formatting, locked WASM compilation, E2E and browser recovery checks were unavailable in this environment. This is an unverified source candidate.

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

## R706 WIP: explicit imports cleanup (2026-11-28)

Reviewed fully qualified Rust type paths across the workspace and replaced unambiguous in-body paths with explicit `use` imports in 69 files. Intentionally retained qualified paths where names conflict, the path documents a namespace boundary, or substitutions could alter method or trait resolution. This is a source-level cleanup only; Cargo/rustfmt and tests were unavailable in the packaging environment.
