# UI Browse state

## Current implementation checkpoint

This article describes checked-in source, not browser acceptance. The approved URL-authoritative contract remains in [state ownership](ui-state-ownership.md); full URL synchronisation and persistent IDs across dictionary regenerations are not established here.

## Browse feature state

All paths in this section are relative to `crates/zipeek-web/src/`. `dictionary/browse_page.rs` composes `BrowseSearchForm` and `BrowseResults`. The focused modules are under `dictionary/browse/`, including `search_form/mod.rs`, `results/mod.rs`, `results/status.rs`, `results/word_card/mod.rs`, `results/pagination.rs` and `word_set_panel/mod.rs`.

`dictionary/provider.rs` owns the route-scoped `BrowseState` reducer and exposes a `BrowseController` context. `dictionary/state.rs` owns request, requested and visible offsets, visible generation, visible words, exact total, status, blocked reason, generation, query text, filters and Word Set selection. Page size is five. There is no list-scroll-position field in this reducer. Initial query parameters initialise the request; the URL is not a continuously synchronised authoritative store.

The query effect depends on request, generation, query service and blocked state. Blocked requests do not start a query. Cleanup aborts the Rust future and drops the operation; this alone does not prove physical database cancellation. The reducer rejects completions for obsolete generations or blocked requests. Retry is admitted only for an unblocked failed state. Successful completion updates visible results and total; failure updates status without replacing the completed page.

## Route composition and component imports

`app/routing/mod.rs` wraps Browse and BrowseEntry in BrowseProvider and WordSetsProvider; detail is keyed by entry ID. WordSetsProvider also wraps Discover, Practice Setup, Profile, selected games and plugins whose metadata requests it. It is not a single app-global presentation store. DatabaseBoundary is mounted above operational routes in `app/root.rs`, not separately in the Browse branch.

`platform/database/provider.rs` supplies the shared WordSetRepository. `word_sets/provider.rs` owns the route-mounted reducer and subscribes to Word Set notifications, reloads on mount and removes the subscription on cleanup. `word_sets/controller.rs` validates mutations, writes expected and replacement snapshots through the repository, and commits presentation state on success. A mounted/revision gate controls publication; it does not undo a completed write. Deleting the selected management target clears the active dictionary set and Browse selection when present. Membership and import changes can refresh the matching active saved-set query. Practice Setup consumes the Word Sets hook rather than independently reading the localStorage key.

## Browse results component boundaries

The search form keeps filter-picker text, focus and highlighted option local. Query text changes use a 180 ms timer; filter-only changes use zero delay. The effect schedules a first-page search only when unblocked and the derived request differs from the current request; cleanup drops the timer. The form renders selected filter chips. Clear dispatches a filter reset and clears picker text.

Results resolve Browse and Word Sets contexts and the saved [Browse presentation profile](presentation/profiles.md). Cards receive typed word, profile, membership, busy state and callback properties. Pagination dispatches controller commands. Pending and failed states can retain the previous visible results. `results/fade.rs` uses a generation-keyed StageAnimator entrance of 0.15 seconds and drops the handle on cleanup; the animator checks reduced motion. The shared field renderer is reused by the Settings preview. Presentation profile changes are not query inputs.

## Verification boundaries

Verify deep links, query/filter changes, blocked saved sets, deletion/import, stale completions, pagination, profile changes, keyboard interaction and reduced motion in the browser. The approved D45/A37 layout and URL semantics remain distinct from these source observations. No retired Node source-layout check is an acceptance gate.
