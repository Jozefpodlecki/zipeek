# Yew component structure and state decisions

Normative engineering standard for new and changed frontend code, not a claim that every existing component conforms. Apply with [Yew standards](yew.md) and [UI state ownership](../../architecture/ui-state-ownership.md).

## Component boundaries

Use typed properties and semantic callbacks. A substantial feature may contain `mod.rs` (declarations and deliberate exports), `page.rs` (composition), `state.rs` (state/actions/pure transitions), `controller.rs` or `hooks.rs` (effect orchestration), `context.rs` (shared interfaces), `provider.rs` (shared ownership), and focused `components/` modules. These are optional roles, not a mandatory directory skeleton. Do not create empty abstractions for small features. Extract cohesive views rather than arbitrary line counts; keep the outer `html!` tree readable. Presentation receives focused properties and does not independently access unrelated services. Shared `zipeek-ui` primitives own native semantics and visual contracts, not application state, domain rules or persistence.

## Choose state representation and distribution independently

| Mechanism | Selection rule |
| --- | --- |
| `use_state` | Independent local value, such as disclosure or draft text. |
| `use_state_eq` | Same, when meaningful equality avoids redundant rendering. |
| `use_reducer` | Coupled fields, atomic transitions, typed actions, workflow invariants or request phases, even with only one consumer. |
| `use_reducer_eq` | Reducer with meaningful equality where unchanged state should not rerender. |
| Props and callbacks | Default for explicit parent-child dependencies; lift state to the nearest common owner. |
| `use_context` / `ContextProvider` | Shared service or state with a genuine common lifetime and multiple consumers; not a substitute for ordinary props. |
| `use_mut_ref` | Non-rendering handles, admission gates or mutable resource references; never hide visible state here. |
| `use_effect_with` | External synchronization with explicit dependencies and cleanup. |
| `use_memo` / `use_callback` | Expensive derived values or meaningful callback identity; avoid speculative memoization. |
| Custom hook | Reusable stateful behavior or lifecycle, with explicit ownership. |

A reducer does not require context; a provider does not require a reducer. More than two levels of prop forwarding is a review signal, not an automatic context mandate. Prefer a local reducer for a complex page with one owner; use a scoped provider when sibling or distant descendants share a capability or lifecycle. App scope is reserved for genuinely cross-route services and durable preferences. Keep high-frequency input and animation updates local. Do not duplicate authoritative state in writable derived stores. Derive busy flags, counts and eligibility from the authoritative typed state.

## Reducer and effect contracts

Represent mutually exclusive phases with enums where appropriate; dispatch typed intent and completion actions. Reducers must be deterministic and pure: no I/O, timers, DOM mutation, random generation or hidden writes. Pass external results as inputs. Keep portable learning/game rules in their owning domain crates; Yew adapters translate events and render outcomes. Effects and controllers own request admission, cancellation where supported, stale-result fencing, subscriptions and cleanup. Cancellation of publication is not cancellation of durable writes. Capture request identity and reject obsolete completions, including after owner disposal. Never expose a raw setter as a cross-feature command API.

## Provider contracts

Mount at the smallest shared lifetime boundary; document whether route changes dispose or preserve the owner. Expose focused read snapshots and semantic commands, separating interfaces when consumers or update rates differ. Avoid a universal mutable context or nested providers without distinct ownership. Do not recreate repositories in leaf components. Preserve stable service identities and equality semantics; do not assume memoization eliminates all context updates.

## Source examples and limitations

The workspace pins Yew 0.23 in `Cargo.toml`. `crates/zipeek-web/src/dictionary/provider.rs` demonstrates a feature-scoped `use_reducer_eq`, request generation, an abortable query effect and a `BrowseController` context. `crates/zipeek-web/src/word_sets/provider.rs` demonstrates a scoped reducer, controller bindings, notification subscription and disposal. These are inspected implementation examples, not proof of runtime correctness or universal compliance. The latter exposes a combined typed context; separate read/command contexts are a design choice, not a claim about that implementation.

## Review and acceptance

For each changed feature identify state authority, lifetime, transition invariants, external effects and consumers. Check that independent controls remain local, derived values are not independently writable, and shared primitives do not import feature services. Inspect stale completions, duplicate admission, route disposal, keyboard interaction and stable diagnostic selectors. Verify pure transitions in the owning portable crate where applicable; exercise integration through existing browser/desktop acceptance policy. Do not add frontend unit tests to `zipeek-web`. Record unexecuted checks separately.
