# Rust coding standards

## Rust

### Rust module layout

- Use `mod.rs` as the module root whenever a Rust module has a directory of submodules. Do not pair `name.rs` with `name/` for the same module. Standalone leaf modules remain `name.rs`; crate entry points (`lib.rs` and `main.rs`), Cargo binary roots under `src/bin/`, and data-only directories are not directory module roots.

Prefer ordinary `pub` for intentional exports throughout the workspace. In private implementation modules, use ordinary `pub` for intentional sibling-facing interfaces and keep selective exports at the owning module root. Reserve `pub(super)` for meaningful parent-only restrictions, especially construction invariants and implementation methods on re-exported types; do not use it as the default visibility. Do not use `pub(crate)` merely to mark an internal feature interface. The web crate root exports only its startup entry point; private feature modules may re-export their intentional interfaces with ordinary `pub`. Keep local implementation details private, and group web code by functional domain. Expose deliberate feature interfaces through exports from the domain root; avoid public implementation submodules. Use `pub use child::*;` when the entire public child interface is intended for export. Restrict implementation-only declarations in the child; use named exports for deliberately selective interfaces. Consumer wildcard imports are preferred for cohesive internal domain interfaces; they do not change the rules for intentional public exports. Capability hooks belong to their owning domains. Multi-step workflows should use a focused controller and typed errors rather than long procedural callbacks. The web crate must not contain unit tests or test-only module wiring; frontend behavior belongs in `zipeek-e2e`. Do not use ancestor-scoped `pub(in ...)` declarations. Extract lengthy class expressions and callbacks into local bindings before Yew markup. Use `use_scroller()` for document scrolling in components, including returning to the top. Domain-owned hooks construct controllers from their dependencies. Contexts expose named query and command methods, not their reducer handles or callback fields. Use a single reducer for coupled workflow transitions. Provide a named domain-owned hook for required contexts (for example, `use_notification_service()`); the hook checks the provider invariant once. Keep intentionally optional contexts optional. Extract meaningful view components from large rendering expressions. For DOM types guaranteed by the event registration or the component markup, prefer the appropriate unchecked cast; validate uncertain event targets and external data.

### Associated methods and behavioural ownership

- Expose semantic operations on behavioral handles, controllers and services rather than public callback fields, reducer handles, mutable state, transport clients or lifecycle machinery. Keep these details private unless their exposure is an intentional contract. Plain data and configuration records may expose fields. For example, use `clipboard.write_text(&text).await` rather than `clipboard.copy.emit(text)`. Preserve typed errors and caller-owned feedback; do not add fire-and-forget aliases that hide failures.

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
  See [Rust/WASM browser interoperability](../../architecture/modules/rust-wasm-interop.md)
  for ownership, newtype, dynamic-import, lifecycle and verification rules.


## Shared crate (`zipeek-core`)

- Must compile on both `wasm32-unknown-unknown` and native.
- No `web_sys`, `js_sys`, `wasm_bindgen` imports.
- No I/O - it holds types and pure logic only. Queries take data as arguments,
  not a DB handle.
- Public API is versioned by the repo, not semver; breaking changes to
  `zipeek-core` are fine during development (see the agent workflow).


## CLI tooling

Keep public argument parsing and dispatch in `zipeek-cli/src/cli/`; domain-owned operations belong in archive, database, native, web, desktop, resources, pedagogy, geography, evidence and docs modules. Use newtypes for validated domain values (workspace, nonzero release number and candidate directory), named structures for validated bundles and enums for mutually exclusive modes. Preserve meaningful safety, integrity and rollback tests. Do not add tests that merely assert fixed source strings, historical archive naming variants, constant values or standard-library behavior. The native generator uses a narrow subprocess contract without a second Clap hierarchy.


## Crate placement

Consult and maintain the [crate responsibility register](../../architecture/crate-responsibilities.md) for every workspace member. Do not introduce reverse entry-point dependencies or platform handles into portable application models. Keep typed domain-state failures distinct from storage/transport failures. Declare actual optional dependency edges and preserve full default capabilities.

