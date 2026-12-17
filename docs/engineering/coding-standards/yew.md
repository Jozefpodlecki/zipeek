# Yew coding standards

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
[UI_ARCHITECTURE](../../architecture/ui-architecture.md#tailwind-styling-implementation--d31---a35).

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

- One principal function component per file (no class components); small cohesive private helpers may remain together.
- Props are `#[derive(Properties, PartialEq)]` structs.
- Use `#[function_component]` with a clear component name matching the file
  (`WordCard` in `word_card.rs`).
- Review prop drilling past two levels; introduce context only for a genuine shared ownership boundary.
  The 2026-10-27 review's concrete provider/reducer proposal is in
  [UI_ARCHITECTURE](../../architecture/ui-architecture.md). Shared services and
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

- Choose state representation independently of distribution: local independent state uses `use_state`; coupled transitions use a pure reducer, with a provider only when shared ownership requires it. See [component and state decisions](yew-component-state.md). Keep I/O outside `Reducible::reduce`.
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


## User-facing failures

- Keep typed errors through domain operations; map them once at the presentation boundary. Distinguish unavailable capabilities, invalid requests, missing data, transient failures and actual schema incompatibility. Do not infer recovery from error-message substrings.
- Use shared `ErrorState` for failed page or panel loading, `InlineError` for localized failures, and ordinary empty states for successful empty results. Preserve usable prior data and clearly label it as previous results. Do not display pagination for failed or empty results.
- Raw exceptions, SQL, filesystem details and developer build commands do not belong in ordinary learner-facing messages. Keep useful diagnostic details collapsed by default, accessible and copyable. Recovery actions must reflect actual capabilities and must not imply an operation succeeded before it does.
- Resolve stable browser capabilities in the composition root. Inject `StorageManager`, `Location`, `Performance`, or an existing capability service where appropriate. Do not recover a window through `Document::default_view()` merely to locate storage or locks.
- Use consistent numeric SQL projection contracts across native and WASM. `count(*)` returns BIGINT; explicitly cast bounded dictionary counts to UINTEGER when the result DTO is `u32`, or decode a compatible 64-bit value and perform checked conversion. Never truncate or globally coerce BigInt values.

