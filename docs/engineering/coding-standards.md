# Coding standards

Conventions for application code. Process rules live in the [agent workflow](agent-workflow.md);
testing strategy in [testing/TESTING.md](../testing-quality/acceptance/testing.md); architecture in
[architecture/ARCHITECTURE.md](../architecture/architecture.md).

## General principles

- **Prefer clarity over cleverness.** A reader should understand the code without
  tracing types across files.
- **Fail loudly in development, gracefully in production.** `unwrap` / `expect` is
  acceptable in tests and unreachable branches; never in request handlers, DB
  queries, or user input parsing.
- **No silent fallbacks for correctness bugs.** If a query returns unexpected
  data, log it. If a computation can fail, return `Result`, don't `Option`-swallow
  it.
- **Preserve intent when editing.** Do not refactor adjacent code to "clean up"
  while fixing a bug; keep diffs focused.
- **Derive UI affordances from typed state.** Do not hide or enable actions by matching user-facing error-message text; pass explicit props from reducer-backed containers.
- **Keep pagination contracts shared.** Query limits, lookahead checks and displayed results must use the same page-size constant.

## Rust

### Rust module layout

- Use `mod.rs` as the module root whenever a Rust module has a directory of submodules. Do not pair `name.rs` with `name/` for the same module. Standalone leaf modules remain `name.rs`; crate entry points (`lib.rs` and `main.rs`), Cargo binary roots under `src/bin/`, and data-only directories are not directory module roots.

Prefer ordinary `pub` for intentional exports throughout the workspace. In private implementation modules, use ordinary `pub` for intentional sibling-facing interfaces and keep selective exports at the owning module root. Reserve `pub(super)` for meaningful parent-only restrictions, especially construction invariants and implementation methods on re-exported types; do not use it as the default visibility. Do not use `pub(crate)` merely to mark an internal feature interface. The web crate root exports only its startup entry point; private feature modules may re-export their intentional interfaces with ordinary `pub`. Keep local implementation details private, and group web code by functional domain. Expose deliberate feature interfaces through exports from the domain root; avoid public implementation submodules. Use `pub use child::*;` when the entire public child interface is intended for export. Restrict implementation-only declarations in the child; use named exports for deliberately selective interfaces. Consumer wildcard imports are preferred for cohesive internal domain interfaces; they do not change the rules for intentional public exports. Capability hooks belong to their owning domains. Multi-step workflows should use a focused controller and typed errors rather than long procedural callbacks. The web crate must not contain unit tests or test-only module wiring; frontend behavior belongs in `zipeek-e2e`. Do not use ancestor-scoped `pub(in ...)` declarations. Extract lengthy class expressions and callbacks into local bindings before Yew markup. Use `use_scroller()` for document scrolling in components, including returning to the top. Domain-owned hooks construct controllers from their dependencies. Contexts expose named query and command methods, not their reducer handles or callback fields. Use a single reducer for coupled workflow transitions. Provide a named domain-owned hook for required contexts (for example, `use_notification_service()`); the hook checks the provider invariant once. Keep intentionally optional contexts optional. Extract meaningful view components from large rendering expressions. For DOM types guaranteed by the event registration or the component markup, prefer the appropriate unchecked cast; validate uncertain event targets and external data.

### Associated methods and behavioural ownership

- Prefer inherent methods for behaviour that has a natural owning struct, enum or newtype. Operations that primarily inspect, validate or mutate a value should generally use `&self`, `&mut self` or `self` instead of a standalone function taking that value as its first argument.
- Use associated constructors, validated factories and type-specific conversions where appropriate. Preserve construction invariants, especially for types that own resources or implement `Drop`.
- Keep enum-specific configuration, validation and intrinsic mappings on the owning enum. Use `Self::Variant` within its implementation.
- Place substantial implementations in focused domain modules with additional `impl` blocks where useful; do not gather every method into the type declaration file. Keep construction-only methods private or scoped to the immediate parent where needed. Do not use ancestor-scoped `pub(in ...)` declarations or widen public APIs merely to move a function.
- Keep multi-object use cases in their existing owning workflow/controller/service when no single value naturally owns the operation. Standalone functions remain appropriate for operations without a natural type owner. Do not invent artificial types, traits or namespaces just to eliminate free functions.
- Preserve crate direction and portability: method placement must not require a reverse dependency, unrelated application coupling or duplicated policy. Apply these conventions to new and modified code; avoid unrelated mechanical conversions across the workspace.

### Database and browser interfaces

- Domain repositories own SQL statements, parameter construction, typed result decoding and query intent. Keep substantial SQL in private, readable `sql.rs` modules, bind untrusted values, and interpolate only controlled identifiers or placeholders. The common database adapter owns execution and shared row projection, not feature workflows.
- Prefer enums for closed vocabularies such as lexical relationship kinds, and associated methods for intrinsic presentation mappings such as notification icons. Keep error source chains intact until the presentation boundary.
- Prefer typed `web-sys` bindings to reflective property and method access when the pinned dependency supports the interface. Enable only the necessary features; do not upgrade the dependency incidentally. Use the performance-clock hook for elapsed UI time, not wall-clock timestamps.

### Workspace ownership

- Keep portable application configuration, snapshots and workflow logic independent of Yew, Tauri and browser globals. Use `zipeek-application` for application-owned models rather than feature-local duplicates. Prefer an existing domain crate for domain-specific algorithms and projections: `zipeek-simulator` owns simulation generation and catalogue identity resolution, while the application layer owns evidence encoding and recording coordination. Do not use application as a catch-all for portable algorithms.
- `zipeek-browser` owns reusable browser operations and resource handles; `zipeek-services` owns typed service adapters and runtime-dependent repository execution; `zipeek-db` owns backend-neutral SQL, parameters and storage contracts. Preserve Yew providers and application-specific presentation policy in web.
- `zipeek-native` owns native infrastructure without Tauri handles. Resolve host paths and register authorized commands in `zipeek-app`.
- Prefer capability-based Cargo features that enable the optional dependencies and platform APIs they actually require. Default features preserve the full current product. Feature flags are not authorization boundaries; do not claim a supported reduced build until its dependency closure is verified.

### Dependency declarations

For dependencies with substantial feature lists, use a dedicated dependency table such as `[dependencies.web-sys]` or the corresponding target-specific table. Keep feature arrays readable. Formatting changes must preserve the parsed dependency configuration and lockfile.

### Formatting and lints

- `cargo fmt --all` - mandatory, no exceptions.
- Clippy checks deny warnings; use affected packages/targets during routine
  work and workspace/all-targets for full regression under the testing and acceptance contract. Avoid `#[allow(...)]` without an approved technical reason. Do not add code comments. Prefer resolving the lint through code changes.
- Edition 2024; use the Rust version pinned in `rust-toolchain.toml` and the workspace manifest.

### Readability of expressions and match arms

- Keep match arms on separate lines when a match has multiple variants. Do not
  compress whole match expressions or control-flow branches onto a single line,
  even if Rustfmt accepts it.
- Format multi-step closures, error handling and long function calls as readable
  multi-line blocks. Short single-expression closures may stay inline when clear.
- Prefer `const fn` for genuinely compile-time-capable pure methods, such as
  enum-to-static-string mappings; do not mark functions `const` merely to save lines.
- Treat `cargo fmt` as the minimum formatting requirement, not permission to
  squeeze several logical operations onto a single line.

### Imports and qualification

- Preserve short owning-module APIs such as `serde_json::to_vec`, `thread::spawn` and `sql::WORD_BY_ID`; importing every function or SQL constant individually reduces useful context. Import the module when a longer standard-library prefix would otherwise be repeated. Wildcard imports, established preludes and intentional public re-exports are permitted. Use `use yew::prelude::*;` and `use yew_router::prelude::*;` rather than enumerating prelude members; retain selective imports or aliases only for actual ambiguity.
- Import application, standard-library and dependency types, functions, traits and constants at module scope. Do not use fully qualified crate/module paths in implementation expressions or type declarations as a substitute for imports. Use import aliases to resolve collisions.
- Keep imports at the module boundary, not inside callbacks, effects or render expressions. Prefer wildcard consumer imports for cohesive internal domain interfaces, including `use zipeek_db::refinement::*;` and `use super::model::*;`. Import individual functions at module scope when appropriate; use named imports or aliases to resolve ambiguity. Do not repeat deep qualified application paths in contribution tables or callbacks.
- Use imported enum/type names for associated functions and variants (for example `BTreeSet::new()`, `RuntimeKind::Browser`). A short namespace-oriented API such as `serde_json::from_str` is not a deep fully qualified path; prefer the established local convention and either explicit or wildcard imports. Only genuinely necessary language-level qualification, such as associated-type or trait disambiguation, may bypass normal imports.
- Apply the rule to new and modified code. Do not perform unrelated import churn across the workspace merely to satisfy a mechanical count.

### Modules and platform API boundaries

- A stateful browser integration such as microphone capture must separate the
  public recorder API, owned state, event/capture wiring, waveform processing,
  and error conversion when those concerns become substantial. Keep the parent
  `mod.rs` limited to exports, shared constants, and module declarations.
- Keep JavaScript-API return types faithful to the pinned `web-sys` signatures.
  In particular, `BlobEvent::data()` is `Option<Blob>`; handle absent chunks
  without panicking, and pass `blob.as_ref()` to `js_sys::Array`.
- Keep tuple fields private by default. A sibling module requiring controlled
  construction should use an associated constructor, not a public inner field.
  Prefer ordinary `pub` for interfaces of private modules; retain `pub(super)`
  where it protects construction, fields, or selective glob-export boundaries.
  Keep coupled non-rendering lifecycle state in one mutable reference with
  associated transition methods; do not hold mutable borrows across awaits.
- Keep source tests aligned with extracted module files; never weaken runtime
  assertions just to satisfy a source-layout assertion.
- A single-field tuple struct is appropriate for an opaque wrapper, service or repository where the inner type is self-explanatory. Keep the field private and provide associated methods, for example `LearningHistoryRepository(DatabaseService)` or `MicrophoneRecorder(Rc<RefCell<State>>)`. Do not require a named field for a one-field wrapper.
- When moving code to submodules, preserve public imports, existing behaviors,
  and test coverage. Source assertions must follow the actual module graph,
  rather than forcing code back into a large parent file.
- A source-level Node pass is not a substitute for a target-specific Rust build;
  WASM/browser APIs require `cargo check --target wasm32-unknown-unknown`
  and browser acceptance before a release can be considered verified.

### Randomness, dates, and JavaScript interop

- Prefer the existing Rust randomness facilities over direct
  `js_sys::Math::random()` calls for Zipeek-owned application behavior. In
  `zipeek-web`, `getrandom` is already available for entropy; do not assume
  that a transitive `rand` entry in `Cargo.lock` makes `rand` a direct
  dependency. Adding `rand` or changing dependencies requires approval under
  AGENTS. Handle entropy failures explicitly and avoid biased bounded sampling.
- Preserve seeded, reproducible gameplay and test behavior. Do not replace a
  domain RNG stream with browser randomness, change its draw order, or alter
  seed semantics as part of an import or API cleanup. Draw entropy only where
  a nondeterministic seed is intended, then use the approved deterministic
  domain RNG for gameplay.
- Prefer the existing `chrono` crate for Rust-owned date/time values,
  timestamps, parsing, formatting, arithmetic, and UTC comparisons rather
  than using `js_sys::Date` as an application-level date utility. Use types
  such as `DateTime<Utc>` and `Utc::now()` when they meet the contract, and
  avoid repeated fully qualified type paths through module-level imports.
- Keep `js_sys::Date` or typed browser APIs at a narrow interoperability
  boundary when JavaScript date objects, browser locale/time-zone behavior,
  or platform-specific semantics are actually required. `chrono::Utc` is not
  a substitute for the user's local time zone or localized browser formatting;
  conversions must make units, offsets, and time-zone assumptions explicit.
  Do not change observable date output or clock semantics during a style-only
  cleanup.

### Stateful Yew feature components

- Use `#[function_component]` and a typed `Properties` contract for standalone
  UI components; do not expose positional rendering helpers with many unrelated
  arguments (`view(board, feedback, hint, complete, ...)`).
- Keep feature-specific modules inside a named directory (`feature/mod.rs`,
  `feature/board.rs`, `feature/state.rs`) rather than accumulating sibling files
  such as `feature_board.rs` next to route files.
- Keep the route page responsible for URL decoding and data loading. A session
  owner manages interactive state; tiles, controls, progress and results are
  focused components. Use a scoped typed context and reducer when several
  nested components need the same state and actions; do not introduce global
  state for a single game.
- Model transitions as reducer actions with explicit guards. For advancing to
  another round, generate the next board before committing the counter and
  cumulative scores. Never mutate half a session on a failed transition.
- Retain stable `data-*` hooks, `aria-pressed`, keyboard-accessible buttons,
  and difficulty-dependent Hanzi font sizes through refactors.
- Preserve the domain engine in a pure Rust crate without `web-sys`, Yew or
  JavaScript dependencies. Split domain model, generation, gameplay and tests
  when they have separate reasons to change.

### Naming

- Types, traits, enums: `PascalCase`.
- Functions, variables, modules: `snake_case`.
- Constants and statics: `SCREAMING_SNAKE_CASE`.
- Acronyms: `Url` not `URL`, `Api` not `API`, per Rust API guidelines.
- Domain types: `Word`, `CandidatePool`, `RoundFilter`, `HskSystem`, `Hsk2Level`,
  `Hsk3Level` - no `Data`, `Info`, `Item` suffixes.
- Error types: `BuildError`, `DbError`, `LoadError` - not `Error` or generic names.

### Errors

- Public functions returning fallible operations use `Result<T, E>` with a
  domain-specific error enum.
- Use `thiserror` for error enums (already a dependency). Do not use `anyhow`
  in library code; CLI-only diagnostic formatting belongs in `zipeek-cli`, not the generator library.
- Errors must be actionable: include the offending input where possible.
  - Bad: `Err(BuildError::InsufficientPool)`
  - Good: `Err(BuildError::InsufficientPool { view: View::Strict, found: 5, needed: 8 })`

### `unwrap` / `expect` / `panic!`

- **Allowed:** in unit tests, in `const fn` when the failure is a compile-time
  error, and in demonstrably unreachable branches with self-explanatory types or control flow.
- **Not allowed:** on `Result`/`Option` from user input, DB queries, network
  calls, or parsing external data.
- Required provider contexts are component-tree invariants: `use_context::<RequiredContext>().unwrap()` is allowed when the parent route always mounts that provider. A missing provider is a programming defect, not a user-facing recoverable condition.
- Never panic on user input, database operations, localStorage, network failures, or other recoverable conditions in a Yew component or handler; render an error state or return a typed error instead.

### Modules and file organization

- One module per file. `zipeek-web/src/practice/foo.rs` for a Practice leaf module.
- Public API goes through `mod.rs` re-exports where it improves ergonomics
  (e.g., `pub use round::{build_round, CandidatePool, RoundFilter};`).
- Pure logic lives in `zipeek-core` when shared between `web` and `db-gen`;
  otherwise local to its crate.
- WASM-specific browser access (DOM, `js_sys`, `web_sys`) belongs in
  `zipeek-browser` or the `zipeek-db/wasm` adapter when it is not Yew-specific.
  Yew rendering belongs to its owning UI feature crate (`zipeek-web`, `zipeek-ui` or `zipeek-games`). `zipeek-games` may depend directly on Yew and `yew_icons`; it must not depend on `zipeek-web`. `zipeek-core` must compile natively.
- **Rust/WASM-first browser implementation:** Implement Zipeek-owned application behavior,
  state, validation, async orchestration, resource lifetime and cleanup in Rust.
  Prefer typed `web-sys`/`js-sys` APIs. If a browser feature or third-party
  library needs JavaScript, use the smallest `wasm-bindgen` interop boundary,
  normally `inline_js`, with typed Rust-facing functions and opaque newtypes
  for external objects. Do not add handwritten `.js` service layers merely to
  call another JavaScript module or to hold application state.
- **Exceptions are intentional:** Pinned third-party JavaScript/WASM assets
  (including D35 Chart.js and DuckDB-WASM), build scripts, test probes, and
  minimal pre-WASM bootstrap remain supported. Preserve their packaging and
  licenses. Distinguish a permitted vendor module from application logic.
  Worker bootstrap code should only import and initialize WASM. The pedagogy
  worker uses a Rust-created Blob module, not a separate bootstrap asset.
  Readiness, typed request channels, object URL lifetime, message handling,
  failure mapping and request scheduling belong in Rust.
  See [Rust/WASM browser interoperability](../architecture/modules/rust-wasm-interop.md)
  for ownership, newtype, dynamic-import, lifecycle and verification rules.

## Yew

### Tailwind styling (D31)

Tailwind CSS 4.3.4 remains the required component styling approach. A35 corrected
the shell/card stylesheet drift on 2026-10-28: mounted components use utilities,
main.css holds theme aliases and minimal foundation rules, and inline.css retains
critical bootstrap/loading styling. Rust source detection is explicit; the
unused v3 configuration and bespoke shell/card selectors are removed.

- Use Tailwind utilities in Yew markup for layout, spacing, sizing, typography,
  borders, responsive rules and interaction states. Keep conditional variants as
  complete class strings that Tailwind can detect; do not construct class names
  from fragments at runtime.
- Keep shared theme/design tokens in CSS where appropriate and consume them
  through utilities. Preserve the slate/blue theme and landscape composition.
- Allow focused custom CSS for critical pre-WASM bootstrap styling, shared
  tokens, keyframes or a concrete effect that benefits from it. A reason for one
  exception does not justify moving ordinary component styling into stylesheets.
- Use Tailwind theme animation utilities for ordinary component animation; supply only dynamic positions, sizes and timings as Rust-owned inline values. Do not introduce feature stylesheets for ordinary utility combinations.
- Do not hide the same bespoke component system behind blanket @apply rules.
  Factor repeated UI into Yew components and small explicit utility variants.
- Verify Tailwind 4 source detection for Rust/Yew files and remove obsolete
  conflicting rules as components migrate. Do not assume legacy v3 configuration
  is automatically active or upgrade packages during the correction.

The implemented styling boundary and visual checks are in
[UI_ARCHITECTURE](../architecture/ui-architecture.md#tailwind-styling-implementation-d31--a35).

### `classes!` macro arguments

Yew rejects a direct string literal containing multiple whitespace-separated classes at compile time. This applies to nested `classes!` calls as well as the outer invocation. Use one literal per utility; use nested `classes!` calls for conditional groups and retain complete class names for Tailwind source detection.

Incorrect:

```rust
classes!("font-semibold tracking-wide", "text-3xl sm:text-4xl")
```

Correct:

```rust
let size_classes = if compact {
    classes!("text-3xl", "sm:text-4xl")
} else {
    classes!("text-5xl", "sm:text-6xl")
};
let header_classes = classes!("font-semibold", "tracking-wide", size_classes);
```

Static HTML `class="font-semibold tracking-wide"` is valid. Existing typed runtime class groups are also valid. Do not use `String`, `AttrValue` or `Classes::from` merely to evade the macro's compile-time validation. Review every changed macro invocation and compile the affected WASM target before acceptance.

### Components

- One component per file, function components only (no classes).
- Props are `#[derive(Properties, PartialEq)]` structs.
- Use `#[function_component]` with a clear component name matching the file
  (`WordCard` in `word_card.rs`).
- Avoid prop drilling past 2 levels; use contexts.
  The 2026-10-27 review's concrete provider/reducer proposal is in
  [UI_ARCHITECTURE](../architecture/ui-architecture.md). Shared services and
  feature state belong behind scoped hooks/providers; simple leaf inputs still
  use props. Do not expose raw state setters as another feature's public command
  interface.

### Shared UI design system

- Consult `zipeek-ui` before introducing a native control or reusable interaction surface. Extend a matching primitive instead of creating a competing implementation; migrate genuine consumers when extracting a component.
- Group related interaction implementations in directory modules with private leaves and deliberate exports. Shared presentation owns DOM semantics, theme utilities and callback interfaces; feature code owns domain state, admission, asynchronous requests, linguistic editing and application services.
- Prefer existing semantic theme tokens and typed style variants for identical visual contracts. Preserve distinct existing styles where the semantics differ. Do not hide behavior changes inside styling consolidation or add arbitrary attribute passthrough to bypass controlled APIs.
- Keep native form behavior, refs, event types, keyboard and pointer semantics, ARIA relationships and diagnostic data attributes on the original native node. For comboboxes distinguish the active descendant from selected values, preserve IME behavior, and avoid overriding feature-specific key handling. Native disclosure expansion stays browser-owned unless a controlled state is required.
- Demonstrate new shared component families in the debug UI gallery. Use actual components with local example state; never perform persistent writes, AI requests, or other domain operations just to demonstrate a visual state. The gallery supplements, but does not replace, compilation and browser acceptance.

- Use `Typography` and the typed `GridStyle`, `PanelStyle`, `FlowStyle`, `ButtonVariant` and `FieldStyle` mappings for repeated exact-match class groups; retain native heading levels, landmark tags, and feature-specific class overrides. Do not create one-off semantic variants to eliminate every literal utility.
- Reuse `Panel` and `ResponsiveGrid` when their native section/div semantics match; do not wrap semantic tables, lists or named landmarks merely to reduce markup. Use `use_disclosure` and its toggle adapter for simple local boolean disclosure, not coupled workflows or external dismissal policy. Browser motion preference reads belong to `zipeek-browser::motion`; listeners and animation ownership remain with their features.
- Keep startup inline CSS independently available before WASM, keep theme tokens in the existing theme layer, and import domain motion stylesheets in the original cascade order. Preserve reduced-motion rules and completion behavior when reorganising styles.

### Yew presentation composition

- Import components explicitly at the module boundary (`use crate::components::{BrowseProvider, WordSetsProvider};`) rather than repeating qualified paths in `html!` markup. Wildcard imports are not required for component composition.
- Write nested providers and other multi-element Yew trees across multiple lines, with each element's closing tag aligned to its opener; do not compress provider nesting into one line.
- Keep page-specific callback conditions and view-building chains readable with normal Rust multiline blocks, even where the formatter would tolerate a dense expression.
- For nontrivial status-specific markup, compute `let status_component = match &state.status { ... };` before the parent `html!` and insert `{status_component}` in the shallow outer view.
- Extract meaningful loading/error/empty, result-card, and pagination views into focused components. Prefer keeping short related status components in one module over one file per line of markup.
- Container components access reducers/providers and wire callbacks; presentational components take focused `Properties` and do not reach into unrelated feature contexts.
- Keep stable `data-component` and existing `data-*` E2E hooks during refactors.

### Hooks

- `use_state` for temporary form input local to the owning component; use a pure `use_reducer` plus a scoped provider for shared feature state and interdependent transitions. Keep I/O in the provider/service, never inside `Reducible::reduce`.
- `use_effect_with` for side effects, with explicit dependency lists - do not
  use empty dependency lists unless the effect is genuinely once-only.
- `use_memo` for derived state that's expensive to compute; do not memoize
  cheap operations.
- `Callback` for event handlers passed to children; `use_callback` when the
  identity matters (prevents unnecessary re-renders).

### State ownership and refactor discipline

- A page with multiple interdependent request/output/error/loading fields should use
  a typed `Reducible` state machine. Independent controls such as a font preference
  may remain `use_state`; hook count is a review signal, not an automatic failure.
- Reducers must be pure. Network requests, browser storage and DOM operations stay
  in effects, callbacks or services; render state transitions are dispatched
  atomically, with stale asynchronous results rejected using request epochs.
- Refactoring a substantial stateful component must address physical module organisation as well as logical component composition. Extracting multiple components into the same oversized source file does not constitute complete structural refactoring. Place feature-specific state, interaction ownership and substantial presentation components in focused modules within the owning feature directory. Keep the module root limited to declarations and deliberate exports.
- Place substantial reducer implementations in a feature-local `state.rs` module.
  Do not replace independently managed hooks with a large mutable "controller"
  that merely hides the same coupling.
- Split oversized presentation trees into focused feature components or view
  functions. Prefer short, named sections to nested 100-line `html!` expressions.
  Keep event types explicit (`FocusEvent` for focus, `MouseEvent` for clicks).
- A module declared as `mod foo;` may use either `foo.rs` or `foo/mod.rs`, never
  both. Parent modules named `foo.rs` may own child files `foo/bar.rs` without
  a second `foo/mod.rs`; do not use `#[path]` to paper over moves.
- A source-only Node suite does **not** validate Rust syntax or type checking.
  Before declaring a refactor compiled, run `cargo fmt --all -- --check`,
  `cargo check --workspace --exclude zipeek-web`, `cargo test --workspace --exclude zipeek-web`, Clippy,
  and the WASM target. Report unexecuted checks explicitly.

### Events and handlers

- Never `unwrap` on `event.target_dyn_into::<HtmlInputElement>()` - the DOM can
  change. Use `if let Some(el) = ...`.
- Every interactive element has a keyboard equivalent (Enter/Space for buttons,
  arrow keys for navigation). See UX.md's accessibility section.

### Async

- Use `wasm_bindgen_futures::spawn_local` for fire-and-forget effects, or
  `use_async` patterns for stateful async work.
- Do not block the render loop. Long queries go through a state machine
  (Idle → Loading → Ready / Error), never a synchronous await in render.

## Shared crate (`zipeek-core`)

- Must compile on both `wasm32-unknown-unknown` and native.
- No `web_sys`, `js_sys`, `wasm_bindgen` imports.
- No I/O - it holds types and pure logic only. Queries take data as arguments,
  not a DB handle.
- Public API is versioned by the repo, not semver; breaking changes to
  `zipeek-core` are fine during development (see the agent workflow).

## Database generator (`crates/zipeek-db-gen`)

- Standalone native generator with its own library and executable; invoke through the CLI and `cargo make db-check` or `cargo make db-generate`. Database-independent acquisition and source verification belong in `zipeek-assets`; the general CLI must not link the generator or native DuckDB. Never generate the dictionary as part of an app build.
- DuckDB native driver ownership, session and transaction lifecycle live in `zipeek-db`; the generator depends on `zipeek-db`, never directly on `duckdb-neo`.
- Reads pinned inputs only - no network calls. Source fetching is a separate
  shell script (see DB.md).
- Verifies SHA-256 of every input file against `MANIFEST.toml` before parsing;
  aborts on mismatch.
- Logs every dropped word, unknown PoS code, level conflict, and gloss-pipe
  replacement.
- D22 requires deterministic logical output: identical verified inputs and
  pinned tooling produce the same ordered rows, IDs, schema/index definitions,
  and import/drop diagnostics. Record SHA-256 for each final `hanzi.duckdb`
  artifact as an integrity check; different runs need not have identical file
  bytes. Do not patch or mask database headers to force a matching checksum.
- Before generation, query `SELECT version()` against the native
  engine, log the returned version, and fail unless it is exactly `v2.0.0`
  (D23 supersedes D21's earlier v1.4.3 condition). Configure and verify
  `storage_compatibility_version = v2.0.0` before creating output; check the actual installed runtime and artifact format rather than relying on an older compatibility claim. Future artifact creation
  must use this configured connection and explicitly compatible storage.
  This is a generator invocation check, not a Cargo build script or an
  automatic application-build generation step.

## Tests

- Unit tests in the same file as the code (`#[cfg(test)] mod tests { ... }`)
  for pure logic.
- Integration tests in `tests/` for cross-module behaviour.
- Test names describe the scenario, not the function:
  - Bad: `test_build_round`
  - Good: `build_round_returns_insufficient_pool_when_strict_view_is_small`
- Fixtures live in `tests/fixtures/` as data, not inline structs, when larger
  than ~20 lines. See TESTING.md's fixture patterns.
- Golden tests (round builder, seed encoding) assert both the input string and
  the expected output hash - see ROUND_GENERATION.md for the contract.

## E2E component selectors

- Give significant mounted Yew page and feature roots a unique, stable
  `data-component="kebab-case-name"` value. Prefer identifying the component
  (for example, `browse-page`) rather than its current heading or CSS layout.
- Use `data-action` for controls where action identity improves testing, and
  `data-state` or an existing dedicated `data-*` attribute for observable state.
  Retain semantic roles, accessible labels, and native keyboard behaviour.
- E2E selectors must not infer a route from an incidental tag structure or
  placeholder once the route renders a real component. Placeholders may still
  be asserted for genuine unimplemented or not-found routes.
- Preserve existing test-specific attributes during gradual migration; no
  dependency or round-URL format changes are required.

## Documentation

Code carries no doc comments and no explanatory inline comments. The code
should be self-explanatory through naming and structure; if a reader needs a
comment to follow it, the fix is clearer names, smaller functions, or an entry
in the relevant `docs/` file.

- No `///` doc comments on functions, types, or modules.
- No `//` explanatory comments above or inside code.
- `// TODO:` and `// FIXME:` comments are also forbidden. If work is needed,
  add a task to `TASKS.md` and reference it in the commit message or PR body.
- Rationale and design decisions live in `docs/architecture/architecture.md`,
  `docs/games/round-generation.md`, `docs/dictionary-data/schema/db.md`, or the
  relevant decision record - not in the source tree.
- No comment exceptions apply to lint suppressions or unreachable branches. When a lint allowance is necessary, record rationale in maintained technical documentation and obtain approval for the change.

## Feature module organization

- Put feature-specific Yew components under `components/<feature>/`; Practice has
  `setup/`, `exercises/` and `session/` subdivisions. Generic primitives remain at
  the component root. Pages live under `pages/<feature>/`, keeping stable route
  module names through explicit Rust `#[path]` declarations where appropriate.
- Preserve existing public reexports while moving implementation files. Avoid
  adding icon abstractions: use `yew_icons::{Icon, IconData}` directly in views.
- Only use icon constants present in the pinned `yew_icons` inventory.
  Verify icon identifiers against the currently pinned `yew_icons` crate and compile affected Rust views. Historical icon fixture details are preserved in the linked source snapshot.
- When moving files, update the owning `mod.rs`, import paths, source-contract
  tests and living documentation in the same change. Do not move files merely
  to shorten individual names or add wrappers without an actual dependency need.

## Additional implementation review contracts

- **Required contexts:** Trace the actual provider tree, routes, tests and callers before changing `Option<T>` hooks to required accessors. Required providers should have an explicit accessor contract and actionable absence diagnostics; intentionally optional providers remain optional. A provider's runtime loading/failure state is not its absence.
- **Workflow state:** Identify authoritative, derived, transient, request and persisted state before major refactors. Verify coordinated resets, invalid states, overlapping requests, stale callbacks and lifecycle cleanup; use a reducer only when it clarifies the invariant.
- **Markup and events:** Keep `html!` markup expanded and reviewable, name callbacks before markup rather than constructing them in attributes, and prefer typed callbacks over avoidable DOM parsing. If DOM `data-*` routing is justified, validate values, choose `current_target` when appropriate and test nested clicks and keyboard activation.
- **UX and accessibility:** Preserve shared shell, tokens, icons, semantic controls, focus, touch and keyboard behavior, and explicit loading/failure/recovery states. Inspect rendered UI when available; compilation alone does not verify usability.
- **Async performance:** Review browser work, cancellation, stale results and cleanup before adding timers or workers. Use measurable evidence before claiming performance improvements; deferring synchronous computation does not make it nonblocking.
- **Source audits:** For material findings cite file/line evidence, observed behavior, concrete impact, minimal remedy, priority and remaining uncertainty. Avoid judgments based only on line count, hook count or stylistic preference.
- **No legacy compatibility:** The development-phase policy in [agent workflow](agent-workflow.md) applies to all historical formats. Deterministic current behavior, input validation and intentional handling of local data loss remain required.

## Cargo dependency version requirements

- Use ordinary semver requirements without a leading equals sign. For example, write `sha2 = { version = "0.11.1" }`, not `sha2 = { version = "=0.11.1" }`.
- Preserve the checked-in root `Cargo.lock` and run native checks with `--locked`. A plain version requirement does not waive the locked resolution or approved version-change controls.
- Exact immutable source revisions such as a reviewed Git `rev` are separate provenance contracts and must remain intact.

### Build workflow ownership

- The repository root has no `scripts/` directory. Do not add Node.js or Python workflow wrappers; implement native orchestration in `zipeek-cli`, use Rust tests for regression coverage, and declare build prerequisites in `Makefile.toml`.
- The source archive pack/unpack tasks invoke the existing CLI binary and must not silently spawn Cargo. Do not maintain a separate `crates/zipeek-web/scripts/` directory. Use installed npm packages as vendor bundle inputs, invoke the pinned bundler from the CLI, and implement application-specific interoperability in Rust. Retain required third-party notices.

## Additional implementation contracts

- Select the WASM target in build commands, not through architecture guards in the web crate. Exclude the browser-only web crate from native workspace checks. Do not recreate native test hierarchies or test-only dependencies in `zipeek-web`; meaningful frontend behavior belongs in `zipeek-e2e`, with substantial JavaScript in browser probe fixtures. Pure algorithms retain tests in their owning non-web crates.
- Do not add crate-wide warning suppressions. Define callbacks outside complex HTML attributes, prefer typed actions over DOM data round trips, and use `yew_icons` for application chrome.
- Preserve the Tailwind design system, responsive presentation, accessible controls, keyboard and focus behavior, and explicit loading, empty, failure and retry states. Avoid unrelated redesigns.
- Manage async ownership, cancellation, listener cleanup and stale responses explicitly. Deferring synchronous CPU work does not make it nonblocking.
- Do not add code comments; express intent in naming, types and module boundaries, and keep rationale in documentation. Avoid em dashes and long dash typography in code, UI, documentation and replies.
- Select database runtime once in `ServiceFactory`. Inject database capabilities and the shared personal database factory, separate initialization from session acquisition, and preserve connection cleanup and persistence verification. Capability availability is not recording consent. Dictionary transport retains verified assets and typed HTTP and gzip boundaries.
- Preserve typed errors across domain operations. `LearningClock::capture(utc_ms)` acquires browser-local timezone information without adding browser dependencies to the pedagogy model. The learning-history repository owns database requests and typed decoding; cross-domain progress reset preserves its window/session guards.

### SQL layout

Consolidate static dictionary reference data in one `reference_data.sql` resource, with explicit target columns, multi-row `INSERT ... VALUES`, dependency ordering and set-based `INSERT ... SELECT` where appropriate. Execute complete SQL resources via the native database parser, never by splitting lines or semicolons. Batch execution does not manage transactions; static reference seeding needs no explicit transaction in the disposable generator database. Keep source-derived transformations separate and preserve their existing transaction policies. Use direct parameterized execution for one-shot bulk inserts, including conflict-tolerant inserts and short final batches. Require a cacheable prepared plan only when the same statement is deliberately reused; do not impose this requirement on one-shot operations. Report the target operation and batch dimensions on insertion errors without logging input values.

Use column-zero SQL in multiline Rust raw strings, uppercase SQL keywords, lowercase identifiers and functions, readable projections, and an indented `ON` beneath each `JOIN`. Indent nested queries and use explicit INSERT column lists. Inline single-use static SQL; extract reused or substantial expressions and use the query builder for genuinely dynamic composition. During development, rebuild incompatible generated databases rather than adding historical migrations solely for WIP revisions.

### User-facing failures

- Keep typed errors through domain operations; map them once at the presentation boundary. Distinguish unavailable capabilities, invalid requests, missing data, transient failures and actual schema incompatibility. Do not infer recovery from error-message substrings.
- Use shared `ErrorState` for failed page or panel loading, `InlineError` for localized failures, and ordinary empty states for successful empty results. Preserve usable prior data and clearly label it as previous results. Do not display pagination for failed or empty results.
- Raw exceptions, SQL, filesystem details and developer build commands do not belong in ordinary learner-facing messages. Keep useful diagnostic details collapsed by default, accessible and copyable. Recovery actions must reflect actual capabilities and must not imply an operation succeeded before it does.
- Resolve stable browser capabilities in the composition root. Inject `StorageManager`, `Location`, `Performance`, or an existing capability service where appropriate. Do not recover a window through `Document::default_view()` merely to locate storage or locks.
- Use consistent numeric SQL projection contracts across native and WASM. `count(*)` returns BIGINT; explicitly cast bounded dictionary counts to UINTEGER when the result DTO is `u32`, or decode a compatible 64-bit value and perform checked conversion. Never truncate or globally coerce BigInt values.

### CLI tooling

Keep public argument parsing and dispatch in `zipeek-cli/src/cli/`; domain-owned operations belong in archive, database, native, web, desktop, resources, pedagogy, geography, evidence and docs modules. Use newtypes for validated domain values (workspace, nonzero release number and candidate directory), named structures for validated bundles and enums for mutually exclusive modes. Preserve meaningful safety, integrity and rollback tests. Do not add tests that merely assert fixed source strings, historical archive naming variants, constant values or standard-library behavior. The native generator uses a narrow subprocess contract without a second Clap hierarchy.

## Crate placement

Consult and maintain the [crate responsibility register](../architecture/crate-responsibilities.md) for every workspace member. Do not introduce reverse entry-point dependencies or platform handles into portable application models. Keep typed domain-state failures distinct from storage/transport failures. Declare actual optional dependency edges and preserve full default capabilities.

## Documentation ownership

Maintain the root agent guide as a concise mandatory contract and keep specialist implementation details in their owning documents. Keep the root README beginner-oriented; the [local development guide](../getting-started/local-development.md) owns setup, and the [command reference](../build-deployment/commands.md) owns the Makefile task catalogue. Follow [documentation maintenance](../project-management/documentation-quality.md) for in-app relative links, topic entry guides, current state and catalogue regeneration.
