# Coding standards

Conventions for application code. Process rules live in the [agent workflow](../agent-workflow.md); testing strategy in [testing](../../testing-quality/acceptance/testing.md); architecture in [architecture](../../architecture/architecture.md).

## Standards index

- [CSS](css.md)
- [Data](data.md)
- [Documentation](documentation.md)
- [JavaScript](javascript.md)
- [PowerShell](powershell.md)
- [Protobuf](protobuf.md)
- [Rust](rust.md)
- [SQL](sql.md)
- [Testing](testing.md)
- [TOML](toml.md)
- [XML](xml.md)
- [Yew](yew.md) and [component structure and state decisions](yew-component-state.md)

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


## Additional implementation review contracts

- **Required contexts:** Trace the actual provider tree, routes, tests and callers before changing `Option<T>` hooks to required accessors. Required providers should have an explicit accessor contract and actionable absence diagnostics; intentionally optional providers remain optional. A provider's runtime loading/failure state is not its absence.
- **Workflow state:** Identify authoritative, derived, transient, request and persisted state before major refactors. Verify coordinated resets, invalid states, overlapping requests, stale callbacks and lifecycle cleanup; use a reducer only when it clarifies the invariant.
- **Markup and events:** Keep `html!` markup expanded and reviewable, name callbacks before markup rather than constructing them in attributes, and prefer typed callbacks over avoidable DOM parsing. If DOM `data-*` routing is justified, validate values, choose `current_target` when appropriate and test nested clicks and keyboard activation.
- **UX and accessibility:** Preserve shared shell, tokens, icons, semantic controls, focus, touch and keyboard behavior, and explicit loading/failure/recovery states. Inspect rendered UI when available; compilation alone does not verify usability.
- **Async performance:** Review browser work, cancellation, stale results and cleanup before adding timers or workers. Use measurable evidence before claiming performance improvements; deferring synchronous computation does not make it nonblocking.
- **Source audits:** For material findings cite file/line evidence, observed behavior, concrete impact, minimal remedy, priority and remaining uncertainty. Avoid judgments based only on line count, hook count or stylistic preference.
- **No legacy compatibility:** The development-phase policy in [agent workflow](../agent-workflow.md) applies to all historical formats. Deterministic current behavior, input validation and intentional handling of local data loss remain required.


## Additional implementation contracts

- Select the WASM target in build commands, not through architecture guards in the web crate. Exclude the browser-only web crate from native workspace checks. Do not recreate native test hierarchies or test-only dependencies in `zipeek-web`; meaningful frontend behavior belongs in `zipeek-e2e`, with substantial JavaScript in browser probe fixtures. Pure algorithms retain tests in their owning non-web crates.
- Do not add crate-wide warning suppressions. Define callbacks outside complex HTML attributes, prefer typed actions over DOM data round trips, and use `yew_icons` for application chrome.
- Preserve the Tailwind design system, responsive presentation, accessible controls, keyboard and focus behavior, and explicit loading, empty, failure and retry states. Avoid unrelated redesigns.
- Manage async ownership, cancellation, listener cleanup and stale responses explicitly. Deferring synchronous CPU work does not make it nonblocking.
- Do not add code comments; express intent in naming, types and module boundaries, and keep rationale in documentation. Avoid em dashes and long dash typography in code, UI, documentation and replies.
- Select database runtime once in `ServiceFactory`. Inject database capabilities and the shared personal database factory, separate initialization from session acquisition, and preserve connection cleanup and persistence verification. Capability availability is not recording consent. Dictionary transport retains verified assets and typed HTTP and gzip boundaries.
- Preserve typed errors across domain operations. `LearningClock::capture(utc_ms)` acquires browser-local timezone information without adding browser dependencies to the pedagogy model. The learning-history repository owns database requests and typed decoding; cross-domain progress reset preserves its window/session guards.

