# UI state ownership

> **Current approved target behavior:** [Shared visitation boundaries](../dictionary-data/vocabulary/vocabulary-visitation.md). Older implementation descriptions below record prior contracts and may not match the latest approved behavior or verified source.


Current composition and request publication limits are documented in [UI presentation lifecycle](modules/ui-presentation-lifecycle.md). In particular, component request fencing is not provider cancellation.

## State ownership

| State | Authority and lifetime | Access and status |
| --- | --- | --- |
| Theme | App lifetime; existing approved saved preference | Implemented ThemeProvider, read/command hooks and persistence effect |
| Motion preference | Browser media preference; read by consuming features | `zipeek-browser/src/motion.rs` queries matchMedia; CSS media rules and feature-local consumers handle motion. No MotionProvider implementation found. |
| Database client | One app-owned runtime session | Implemented stable Dictionary context; typed read-only Database facade |
| Database readiness | Routed application lifetime, above operational routes; storage lifecycle can remove it | Implemented status context, typed Retry command and pure reducer |
| HSK, PoS, mode, count, seed, offset and URL exclusions | Current URL, normalized by A08 | Route adapter produces immutable typed inputs; no second writable global filter store |
| Saved and pending exclusions | Explicit user actions, approved D13 lifecycle | A11 local setup hook validates saved IDs and exposes Retry/Reset; generation only, never union into loaded URLs. Shared feature commands can follow their first consumers. |
| Browse request/results/pagination | Browse feature scope | Feature reducer plus abortable Rust query future and generation fencing; full URL authority is an approved target, not current implementation |
| Practice round, guesses, mistakes and progress | Practice session scope | Feature reducer; A07 builds round data, core FixedProgress tracks completion |
| Drawer expansion | AppShell; current reload-reset behaviour | Keep local unless another component actually needs shared commands |
| Hover, temporary focus and individual animated values | Owning component/controller | Local state/refs; never broadcast every frame through app context |

The [component and state decision standard](../engineering/coding-standards/yew-component-state.md) owns the hook-selection rules. A local reducer needs no provider; a provider may expose a simple shared service without a reducer.

Do not create one application-wide reducer containing every result list, input
and animation tick. A provider belongs at the nearest shared ownership boundary.
Use props for leaf inputs such as a card label, selected state or click callback.
Components that need a shared service or feature state consume its hook directly;
intermediate layout components must not relay those values through several levels.

## Hanzi recognition feature ownership
The `recognize_hanzi` feature reducer owns input classification, Undo availability, request status, errors, candidate results, and the monotonic request generation. The page owns scoped async orchestration and workspace mounting; child components receive typed props. The browser crate owns canvas, pointer, upload and clipboard resources. Candidate parsing remains a pure feature module. Browser verification is pending.

## Statistics explorer ownership
The Statistics page owns one route-scoped `DashboardState` reducer for shared filters, paging, selection sets and active Grammar detail. The query hook owns asynchronous request lifecycle, including stale-response protections. History timeline entry expansion stays local to its own row. `history/{day,entry,table_row}.rs`, `grammar/{detail,items}.rs`, `explorer/row.rs` and shared `stats/pagination.rs` receive typed properties and report selection/navigation through callbacks. They do not create new contexts or independent copies of shared state.

The parent explorers remain responsible for search/filter toolbars, bulk selection and query orchestration; a further boundary review is outstanding. This source-only checkpoint does not establish browser or WASM acceptance.

## Statistics composition correction (source-only WIP)

`stats/mod.rs` owns route providers, preview activation and top-level selection review. Feature directories use `mod.rs` only for module declarations and exports; each page controller lives in `page.rs`. Settings catalogue search/category state is local, while persisted metric visibility and tile ordering stay in one route reducer. Settings children emit typed preset/metric/tile actions. Skills and Insights aggregation is pure and independently testable. History toolbar and Grammar view selector emit typed intent to their parent pages. Selection-review resolution is pure, and preview IDs still must not be transferred to Practice/Word Sets.

`state/mod.rs` retains atomic shared transitions and request phase invariants. `state/metrics.rs` and `state/filters.rs` only own types and local operations; they are not independent writable stores. History/Grammar/Vocabulary async pages retain query hooks and guarded bulk selection. No result of this source-only refactor should be treated as compiled or browser-accepted until the locked gates pass.

## shared Statistics record snapshots (source-only WIP)

Read-only demo snapshots and section projections now use typed `WordRecords`, `GrammarRecords` and `SessionRecords` newtypes backed by `Rc<[T]>`, with construction from owned vectors and cheap shared clones. Each type exposes read-only slice operations, while bounded asynchronous query pages continue to use their own `Vec<T>` plus pagination metadata. The collection API does not expose mutation or mutable references, and no new context or reducer has been added. Locked WASM and browser acceptance remain outstanding.

## Sentence generation subtab ownership (source-only WIP)

The Sentences route owns one `GenerationConfiguration` reducer for target vocabulary, grammar selection and typed complexity. The active `GenerationTab` is separate local navigation state. Configuration changes invalidate obsolete translation tickets; subtab navigation preserves configuration, catalogue queries and results. The `generation/` feature has a declaration-only module root, composition in `workspace.rs`, configuration in `state.rs`, and focused `vocabulary/`, `grammar/` and `review/` modules. The vocabulary search reducer owns revision-tagged result state and its catalogue owns the debounced query effect. The grammar catalogue owns search, selected-only filtering and derived page bounds; the workspace shares one verified catalogue snapshot between the grammar and review tabs. The existing AI service validates a bounded list of target words; Practice contracts are unchanged. Rust and browser verification remain outstanding.

## Icon Pairs

`zipeek-games` owns the configuration/session reducer and transient board feedback. The web adapter owns dictionary acquisition, playback tickets and history effects; each completed round has its own recording identity. Tiles consume presentation properties, not reducer handles. The round owns matched-word inspection identity; inspection cannot affect scoring or reveal unmatched vocabulary. The inspector is permanently allocated presentation, and manual audio uses the same application playback adapter as automatic Hanzi audio. The shared game recording hook suppresses intentional opt-outs and sends actual errors through the application notification provider.

## Practice setup and Spotlight ownership (source-only WIP)

The Practice setup reducer owns navigation, a session draft containing authoritative portable `PracticeMaterial`, and one exercise behaviour options value. Grammar material edits update the draft material independently of behaviour. A keyed asynchronous material inspection supplies one resolution result to Material, Summary and Start readiness; Yew components do not calculate an alternative collection minimum or eligible vocabulary count. Portable `ExerciseOptionEdit` actions apply to the current `PracticeExerciseOptions`, including field edits for Build Hanzi, Mosaics, authored exercises and Phrase Builder. Existing validation and serialized configuration are retained. Option-only views emit typed edits rather than replacing option snapshots; no secondary writable store is introduced.

The shared Spotlight controller owns dictionary request admission and history transitions. Discover's media controller separately owns preparation results and generation-tagged image failure transitions. The toolbar and media view receive presentation properties; reveal and recording visibility remain local interactions. A stale image decode callback cannot replace the current generation. Existing cache identity, selection policy and fallback behavior remain; no speculative preparation is added.

### Refinement remote provider controls (R840 WIP)

Native persisted provider settings are authoritative. Each mounted remote control retains only its pending save/acknowledgement state until the shared provider status snapshot confirms the new value. No additional application-wide store or network polling loop. Lookups and settings changes use the existing native commands and request scope; controls wrap on narrow screens and retain touch-sized targets.

### Refinement capability selection and results

The refinement page owns the editable next-run capability selection and the view-local queue/history/recorded-event filters. The native scheduler validates the selected set, owns round-robin admission and per-capability run failure streaks, and publishes the active capability and run results in the existing worker status. The database owns capability-scoped durable job counts and claim validation; the frontend does not infer eligibility or reconstruct a second scheduler. Draft selection is disabled during an active or pending command; unavailable capabilities cannot be selected. Filtering resets only local pagination. The existing task provider and report snapshots are reused; no additional poll, global writable state or native queue is introduced. See [editorial workflow](../dictionary-data/editorial-workflow.md).

The R843 difficulty capability uses the existing next-run configuration and queue snapshots. Native coverage is authoritative for current pending, reviewed, stale/unbound and missing assessments and sense-level visual metrics. The job details projection supplies metric scores, rationales, review state, methodology and fingerprint; shared description and disclosure controls render these without additional polling or writable global state.
