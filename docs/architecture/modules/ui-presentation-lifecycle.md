# UI presentation lifecycle and ownership

This source contract complements [UI architecture](../ui-architecture.md), [state ownership](../ui-state-ownership.md) and [web shell](web-shell.md). It records checked-in behavior, not browser acceptance or a replacement for approved UX policy.

## Composition and admission

`crates/zipeek-web/src/app/root.rs` owns application composition. Entry providers supply storage generation/session, browser handles, preferences, clock, notifications and application services. Theme wraps the application. Desktop adds window chrome and desktop lifecycle; browser and Android use the ordinary application; unknown runtime displays an error. Storage reloading and unavailable states replace the routed application. Browser error, learning and storage event listeners are dropped on effect cleanup.

`EntryBoundary` detects existing preferences, Word Sets or exclusions in local storage; a non-home route admits the operational application unless forced onboarding is active. Enter requires ready database status and a usable dictionary. Forced onboarding completion can fail and leave the entry state unchanged. Operational providers are mounted beneath `DatabaseBoundary`; they supply document, OPFS, Practice, speech and AI capabilities. The boundary publishes database diagnostic attributes on the document root and clears them on cleanup. Loading and failure replace operational children. Retry is suppressed while WAL recovery is busy; successful recovery requests retry. These are source-level contracts, not evidence of successful recovery.

## Database request ownership

`platform/database/provider.rs` uses `use_reducer_eq` for status and request generation and a mutable `DatabaseOwner` for the request gate and shared database slot. Retry increments the gate generation, clears the slot and dispatches Retry. The open effect accepts only the current non-cancelled generation before storing a database or publishing failure. Cleanup cancels the gate and clears the slot only for the accepted generation. This is publication fencing, not proof that the underlying open operation is aborted. `platform/database/state.rs` accepts Opened and Failed only for the current loading request. The provider exposes separate Dictionary, DatabaseCommands, DatabaseStatus and WordSetRepository contexts. The repository is memoised from its actual dependencies, including the optional secure-context lock service result.

## Route and feature ownership

`app/routing/mod.rs` owns the built-in route enum and switch. Plugin paths resolve through the registered web product; unresolved paths render NotFound. Plugin metadata controls workspace layout and optional Word Sets provider. Browse and BrowseEntry share BrowseProvider and WordSetsProvider; detail is keyed by entry ID. Local Practice is keyed by session ID. Themes redirects to Settings; Debug is unavailable outside debug assertions. The router does not own feature reducers or persistence.

## Shared UI contract

`crates/zipeek-ui/src/lib.rs` exports attributes, button, config, display, feedback, input, interaction, layout, navigation, overlay, progress and typography. Listener implementation is private. Shared components receive typed properties and callbacks; feature state and service calls belong in feature controllers. `button/native.rs` renders a native button with variant classes, native type, disabled state, optional label, pressed/expanded/controls/busy ARIA values, tabindex and node reference. The caller supplies meaningful accessible names and state; the component does not infer them. `attributes.rs` accepts static names beginning with `data-` (asserts otherwise), omits absent values and applies attributes only to a VTag. This is a diagnostic hook, not an accessibility guarantee. Preserve semantic controls and verify keyboard, focus, reduced motion and screen-reader behavior in the actual browser.

## Request ownership and Sentence Bank example

`shared/request_lifecycle.rs` creates a stable application `RequestScope` in a mutable hook reference and closes it on unmount. This fences publication; it does not abort provider work or roll back committed writes. See [application policy](application-services.md).

`sentence_bank/page.rs` owns a workspace-local BankState reducer, initialized from initial text. The selected set controls editor visibility; compact mode omits the saved-sentence list and uses a stacked layout rather than CollectionWorkspace. Busy state disables Refresh. Operation status is exposed with role=status; load failure has a retry instruction. Initial text is a reducer initializer, not a continuously synchronized prop.

`sentence_bank/bindings.rs` maps Load/Create/Assess/Save commands to operations, snapshots draft and target before spawning, rejects inadmissible Save and overlapping requests, and invalidates the request scope when controller identity changes. Completion checks the ticket before publishing final reducer actions. Create and Save success notifications occur **before** the current-ticket check; they can therefore outlive a stale workspace. The Save callback and refresh are gated by the current ticket. Do not claim that all side effects are fenced. Controller and repository own actual assessment and persistence validation; UI admission is not a transaction guard. See [Sentence Bank storage](../../dictionary-data/schema/sentence-bank-storage.md).

## Verification boundaries

Check onboarding, deep links, database loading/failure/retry, plugin omission, route remount, compact and full Sentence Bank, overlapping commands, navigation during save, stale notifications, accessible names, focus and keyboard navigation. Verify both root and hosted base paths. Existing source wiring is not a passing WASM build or browser test. TODO-07 and the shared presentation roadmap remain open.
