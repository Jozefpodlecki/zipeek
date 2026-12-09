# UI architecture and state ownership

## Ownership principles

The root application owns durable cross-route services and readiness boundaries. A feature owns its transient interaction state unless it must be shared across routes or persisted. Use pure domain transitions and focused reducers where multiple fields must change consistently. Do not introduce a global provider for each local control.

- Root state includes theme preference, dictionary/database readiness and shared session-level services where source code confirms them.
- Route and feature state includes browse queries, Word Set selection, wizard drafts, lesson navigation and exercise-local drafts.
- Persistence services own browser data writes; UI components should not independently derive mastery counters or duplicate final outcomes.
- Async requests, animation timers and event listeners are scoped to their owners, cancelled or invalidated on navigation, and protected from stale completions.

Read [state ownership](ui-state-ownership.md), [Browse state](ui-browse-state.md), [system architecture](architecture.md) and [shared Practice exercise foundation](../learning-practice/practice/shared-exercise-foundation.md) before changing providers.

Shared icon-control utility groups in `zipeek-ui::icon_control` are reused by the Practice recovery and confirmation controls. The private `zipeek-games::presentation` module owns the segmented outcome display with typed, domain-neutral states; Icon Pairs maps its own outcomes to those states. No dependency direction changes. These are focused reuse steps, not a completed shared component consolidation.

## Web source layout

The web crate is organized by domain. `app/` owns startup, routing, composition and the shell. The root library exposes only the `run` entry point. Module declarations and the binary entry point are unconditional; build this browser-only crate for `wasm32-unknown-unknown` and exclude it from native workspace checks. Feature roots include `dictionary/`, `practice/`, `courses/`, `games/`, `hanzi/`, `speech/`, `translation/`, `statistics/`, `simulator/`, `word_sets/`, `character_sets/`, `appearance/`, `settings/`, `profile/`, `home/` and `documents/`. `platform/` owns browser/desktop integration, database access, AI, image generation, storage and diagnostic tools. `shared/` owns reusable UI and notifications. State, persistence, hooks and presentation live with their domain rather than in crate-root technical layers. Keep local implementation modules private and expose only consumed interfaces. Do not recreate root-level `pages`, `components`, `services`, `reducers`, `hooks`, `models` or `contexts` aggregators.

The existing root environment still composes durable services. Consumers should use the narrowest available domain hook. Consumers now subscribe to typed capability contexts rather than the complete environment. Capability hooks now reside in their owning domains. Feature roots expose deliberate interfaces rather than their internal module namespaces. Domain relocation must preserve route URLs, storage contracts and browser behavior.

Startup separates entry capabilities from operational capabilities. `AppEnvironment` owns browser, storage admission, preferences, appearance, database service and consent repository dependencies; the single `DatabaseProvider` lives above `EntryBoundary`. Landing and onboarding use database readiness directly for decorative Hanzi without blocking panorama rendering. The operational branch mounts its ready-database boundary, constructs speech, AI, OPFS tools and Practice stores, then mounts operational notifications, Practice providers, pedagogy analysis and maintenance. The native shutdown lifecycle remains available before entry in desktop mode only; browser mode does not mount it. Optional service hooks retain their existing activation contract and have no dependency on onboarding state.

Practice setup uses `use_session_controller()` to acquire its launch controller. The Word Sets context encapsulates its reducer and callback fields and provides named selection and command operations. Browse exposes Word Set synchronization methods rather than its reducer to the Word Sets domain. Recognition dictionary matching is a WordQueryService operation. Market and Pinyin lesson workflows own coupled screen state in reducers. There are no unit-test modules in `zipeek-web`. Frontend verification belongs to `zipeek-e2e`, with browser probes in domain-grouped JavaScript fixtures. Pure algorithm tests belong in their owning non-web crates. Do not reconstruct WASM modules for native frontend tests.

## Practice composition

A session host owns session identity, persistence, scheduling, navigation and aggregate progress. A shared exercise frame owns common presentation, accessibility, actions and feedback. Each exercise owns its domain interaction rules and emits typed attempts/outcomes to the host. Do not make an oversized component that switches on every exercise type. Skip and Replace does not count as an exercise verdict. See [Practice outcomes](../learning-practice/practice/practice-outcomes.md).

Practice history remains the owner of incremental capture, durable submission, finalization and discard reconciliation. Session persistence, recovery and host components import those operations explicitly at their module boundaries. Imported function and type names are used in workflow bodies, properties and markup; this changes neither persistence ownership nor async cancellation and storage-generation guards. Distinct draft and exercise translation directions use descriptive import aliases. The same import boundary applies to application startup, Courses, Statistics, Simulator, browser capabilities, service errors and repository hooks. Callback and helper bodies do not declare local imports; enum consumers name variants through their imported enum. Browser/native database errors and JavaScript/Rust errors retain distinct aliases. Serialization namespaces and qualified macros retain their existing contracts.

## Layout and motion

Use the current Tailwind/theme infrastructure and shared accessible control styles. The global header should not repeat page or exercise titles. The long dragon-shaped header visual reflects persisted pedagogical evidence, not completion or a floating percentage. Motion must preserve accessibility and honor reduced motion. Avoid implicit animation ownership shared between unrelated components; stop frame tasks on component unmount or content change.

### Development diagnostics and simulator workspace

Diagnostics uses the application workspace as its primary scrolling owner; it does not impose a fixed-height nested viewport. Configuration tabs select only configuration content. Execution and generated history open in a shared, responsive native modal drawer, with the raw runtime identity available through the same pattern. The drawer owns dismissal, focus and its own content scrolling. Closing it never changes the app-level simulation task. Destructive replacement requires an explicit confirmation using the shared confirmation dialog. The Simulator presentation uses an opaque themed surface, a gamepad header, five responsive scenario summary tiles, and a concise interruption warning. Its only action controls are the X (cancel) and gamepad (start) icons, with accessible names, tooltips, cancel-first focus and Escape handling. Other confirmation presentations retain their existing actions. Status and failure context are shown once; detailed run configuration and checkpoints use progressive disclosure. This source checkpoint retains generated history for the current run, not a persisted multi-run history catalogue.

The Simulator configuration has five tabs (Targets, Learning, Timing, Exercises and Games). The non-configurable Recording panel is removed; transport limits belong to the persistence contract. The icon-only report, preview and run/stop controls share the responsive toolbar. A slim tooltip-only progress strip is mounted only while execution is active; the Report action retains the terminal outcome in its title, including a warning icon for failure. The separate report retains six underlined horizontal sections, fixed title/status and Stop/Close controls and an independently scrolling content pane. The main bar shows the actual whole-percent weighted progress; the active secondary bar shows logical batch work with its operation label and completed/total units. It is absent without a current measurable batch and after termination. Fill animations use a 300 ms linear `scaleX` CSS transition with reduced-motion support; new runs/batches reset without animating backwards. Completion means acknowledged batch commits and cleanup, not an independent post-recording audit. Overview shows generated and committed parent records (Practice, games and study sets); normalized child rows are not counted in this summary. Learning, Exercises and Games unlock when generation data exists and execution ends. Outcome tables reuse aggregates prepared once in the report model, with volume, correctness, accuracy and sort controls; the synthetic Knowledge Points histogram displays actual counts on a per-subject scale. Performance presents timing, transport and responsiveness summaries with technical details mounted only on expansion. Diagnostics retains captured configuration, failures and a bounded collapsed trace; no duplicated recording audit or verification fields. No nested navigation or new UI dependencies.

The run-owned responsiveness monitor samples foreground timer delays with a 100 ms interval and a 50 ms excess threshold. Visibility transitions reset the baseline. Named synchronous spans of at least 50 ms cover scenario setup, generation steps, finalization, report preparation, study-set encoding, event preparation/evidence serialization, database event decoding, row construction, recognition identity collection, payload grouping and finalization, Arrow IPC encoding and buffer copy, bounded prepared planning and recognition projection. The Performance report retains counters, maxima and the last 32 samples with monotonic elapsed time, stage, progress and the last started logical import batch (including study sets); failure exports include the measurements. Timer delay is not a browser Long Task measurement and may overlap instrumented work. Accepted progress events are not render counts. Worker round-trip timing is separate; exact worker transfer timing, browser Long Tasks and render attribution remain outstanding. No synthetic sleeps, changes to event generation or transaction boundaries are introduced.

Runtime identification distinguishes the native host, browser family and reported architecture. Client hints take precedence where available; user-agent tokens supply a conservative fallback. Legacy platform values and reported platform versions remain raw diagnostic evidence, not inferred Windows product releases. No credentials enter the report.

### Tailwind styling implementation (D31 / A35)

Welcome panels share one Yew component with semantic surface, border, action, shadow and blur tokens. Welcome and practice share a private adaptive ambient engine in `shared/ambient_hanzi/`. A Yew lifecycle owner mounts an empty decorative container. `FieldLifecycle` owns the resize observer, event listeners and controller; `Controller` coalesces resize notifications into a single cancellable animation frame and creates or replaces spans through typed browser APIs. One delegated animation-end listener handles completion. Scene state changes for a respawn are committed only after DOM replacement succeeds; failures invalidate the layout for recovery, and unsuccessful initial mounts do not reserve occupied slots. The scene samples unused vocabulary without replacement among active glyphs. If every available word is already active, a completing glyph retains its own word and changes placement where possible. Placement uses separate horizontal and vertical clearance to account for glyph dimensions and upward drift. Practice measures the main session panel and limits spawning to its side margins; welcome uses up to eight surrounding regions. No fixed anchors or per-glyph Yew components remain. CSS owns motion through one Tailwind animation utility with runtime CSS custom properties. Welcome remains static under reduced motion, while practice uses `hidden motion-safe:xl:block` to avoid conflicting media utilities. Live preference changes invalidate and rebuild the field; all resources are released on teardown. The main stylesheet imports focused animation and suggestion-transition rules, not feature-specific layout styles.


Configuration controls and stroke progress use component-owned Tailwind utilities, including shared static utility class groups in `zipeek-ui::config`, complete state variants, theme tokens, responsive grid layouts and reduced-motion behavior. Practice adapters preserve their typed callbacks and test markers. `main.css` retains replay keyframes and focused animation effects rather than component layout and control rules. Pass individual literal classes to Yew `classes!`; complete multi-class groups may be supplied as typed runtime class values. Tailwind explicitly scans both Rust source roots. R719 implements this correction at source level; compilation and visual acceptance are outstanding.

## Verification and source boundaries

Implementation should be checked against the actual Yew provider tree, the domain modules under `crates/zipeek-web/src/`, and the responsible domain crates before refactoring. Names in this document are conceptual boundaries, not claims that every shared component already exists. Validate both root and hosted routing, keyboard access, browser storage and in-flight work cancellation.

Older checkpoint observations, including source descriptions of Tailwind, Grammar and course adapters, are preserved in the archived UI architecture snapshot. They are not evidence of current compilation or acceptance.

## Statistics dashboard architecture

The approved Statistics 2.0 UI uses a feature reducer and scoped context only for genuinely shared dashboard state. Heavy read-only projections are separate from UI selection state; typed IDs, stable paging, explicit provenance and Rust-owned Chart.js lifecycle are planned in the [Statistics architecture specification](modules/statistics-dashboard.md). This remains a design target, not the implemented R564 state-management structure.

## Record feature ownership
The Record reference and replay panels read `currentTime / duration` from the active local browser audio element to render a progressing PCM waveform and offer accessible seeking; the reference text highlights progressively by character index. This highlight approximates timing and does not represent forced speech alignment. Playback progress is transient component state, not the reducer or persistent learning data.

The `/record` route is composed within `crates/zipeek-web/src/speech/record/`. `mod.rs` mounts the feature controller and typed child views. `state.rs` owns target and workflow transitions, with a `RecordingId` identifying the current captured utterance. `audio.rs` owns the transient microphone WAV and its PCM-derived waveform. `controller.rs` owns local TTS/STT callbacks, cancellation, stale-request invalidation and the audio resource lifecycle. Target selection, reference, microphone, waveform and transcription panels render from typed properties and emit callbacks; they do not independently own speech requests or WAV buffers. The recorded payload is never in a Yew render-state value, and no audio persists beyond the route lifecycle. This is an authored, not yet WASM/browser-verified source boundary.

## Practice host and quiz exercise ownership

`pages/practice/local_session/` hosts a complete saved Practice session. It owns restoration, scheduling and generation readiness, outcome persistence, transitions, aggregate creature progress, history handling, leaving/resuming and final results. Its `registry/quiz.rs` adapter mounts the quiz for the current step and translates its assessment callback into the host's typed outcome contract.

`pages/practice/local_quiz_session/` owns one Matching or Multiple Choice activity within that host. It has no independent session scheduler or persistence service. The similar names describe different lifetimes and do not require merging their reducers or moving session storage into the quiz. Existing imports go through `local_quiz_session/mod.rs`, which re-exports LocalQuizSession, LocalQuizSessionProps and LocalQuizMode.

| Module | Responsibility |
| --- | --- |
| `session.rs` | Quiz component, interaction owner, pair callbacks, feedback timeout, assessment dispatch and shared exercise surface |
| `state.rs` | Quiz mode/format contract, coupled selections/matches/mistakes reducer and reducer tests |
| `round.rs` | Dictionary or supplied-word preparation, seeded round creation and stale-loading invalidation |
| `audio.rs` | Scoped audio preparation, progress/failure/retry state, cancellation and owned audio disposal |
| `assessment.rs` | Completion gating and existing MCQ/Matching assessment construction |
| `matching.rs`, `multiple_choice.rs` | Typed exercise view components with existing selectors, layout and controls |
| `tile.rs` | Matching tile appearance and accessible state presentation |

The views receive typed props and callbacks; there is no additional global or session context. The registry remains the boundary between exercise-local work and durable session progression. This extraction preserves the established seeded generation, final verdict/mistake semantics, audio lifecycle and public integration surface.

## Practice vocabulary preparation and exchange

The saved-session host prepares Matching, Multiple Choice, Type, Character Builder and Word Mosaics before mounting the incoming exercise. `session_ui/preparation.rs` owns typed Unneeded, Preparing and Ready states. A preparation request includes the step, configuration and vocabulary; only its matching completed result can be rendered. Effect cleanup invalidates superseded asynchronous completions. Errors are completed preparation results and use the existing exercise error presentation rather than leaving the previous exercise permanently busy.

The host provides the prepared round or vocabulary pool through a scoped context inside the retained exercise subtree. Standalone exercises retain their local preparation path. Both paths use the same dictionary selection and seeded quiz preparation function; preparation adds no random draws and the mounted session exercise does not repeat the query or round creation. Exercise keys continue to identify the actual step.

ExerciseTransition retains the outgoing subtree while preparation is pending. Once ready, the existing Animato exchange replaces it at the exchange point. The transition measures the outgoing frame and carries its height as an inherited minimum for the session exercise surface. This prevents a shorter incoming card from shrinking and recentering the workspace, including the difference between an answered review and an unanswered question. The reservation comes from rendered geometry, not an estimated exercise height. Larger content can grow and document scrolling remains available. The shared database-ready entrance also uses the existing fade entrance, so its full-page wrapper cannot create translated overflow during session resumption. Opacity-only exchange and prevent-scroll focus retain their existing owners. Reduced motion performs the same ready-data exchange immediately.

## Practice session capability ownership

`AppEnvironment` constructs a single `PracticeSessionStore` from the application's `localStorage` and session notifications. `use_practice_session_store` retrieves that capability for Yew consumers. SessionController coordinates launch validation, preparation, speech preflight and persistence through SessionLaunchRequest and SessionLaunchError. The Yew callback handles UI state and navigation. Completed-history finalization accepts an explicit store argument. `use_practice_session_inventory` owns the Yew subscription to in-app session notifications and browser `storage` events. It memoizes inventory reads by store identity and notification revision, and disposes both listeners when unmounted. The practice session store remains a persistence boundary, not a Yew provider or a global singleton.

## Desktop maintenance ownership

`MaintenanceProvider` is mounted inside `HashRouter`, below the initialized application providers and above `AppShell`. Its required context supplies shared typed update/model snapshots, actions and version dismissal to the shell notice and Settings. Native maintenance remains intentionally unavailable in browser mode. One disposed polling interval observes native operations; generation tickets reject polls from before a newer action. Reducer state preserves action failures across successful polls and retains installation ownership after IPC acknowledgement until the native terminal state.

The notice and installation screen use a body portal so ancestor animation transforms cannot move fixed controls outside the viewport. The provider replaces route content with a focused installation status screen while native preparation/installation runs. Installation actions are restricted to Settings after checking saved practice. Native state owns verified installer bytes, transfer locks, model validation and cleanup; Yew does not own OS process or installer authority. See [desktop updates and model downloads](modules/desktop-updates-and-model-downloads.md) for the current workflow and acceptance limits.

## Hanzi Writing workspace ownership

Hanzi Writing owns one `WritingState` reducer for session progress, ink, assistance and replay epochs. `WritingCommands` adapts user actions to reducer dispatch without owning state. `WritingViewState` is a pure character-scoped projection, not another persisted or reactive state authority. `use_writing_assistance` coordinates the configured assistance and timed epoch completions; `use_writing_canvas` owns the canvas resize/paint effect while pointer handlers dispatch the same reducer actions. The workspace composes these pieces with existing presentational components. No provider or context is required for this feature-local state.

## Application notifications and query exports
The root `NotificationProvider` owns a reducer-backed bounded queue (24 total, four visible) with typed identities, operation correlation, severity and lifetime policies. Each card owns its animation and expiry timer, with cleanup on unmount. The speech event subscription remains independent from the UI notification service. The saved-practice widget stays in its existing separate position.

`zipeek-db::query_export` owns SQL export DTOs, serialization and payload bounds. `zipeek-services::file_export` is the typed desktop IPC adapter. The web `FileExportService` owns browser download initiation and dispatch to the native adapter. Native `ExportRegistry` bounds reveal permissions to files written during the current process. Native exports run on a blocking worker, never overwrite a file and return the actual path only after writing and syncing. The browser cannot verify the user's filesystem destination.

## Query export and cell interaction

The SQL terminal is a viewport-bounded workspace with an independently scrolling, collapsible table explorer, sticky result headers and a persistent pagination footer. Table previews query the full sorted table using SQL LIMIT/OFFSET with 10 rows by default and selectable 10, 25, 50 or 100 rows. Manual SQL results paginate the returned bounded preview without changing the existing query safety limit or export semantics. The explorer spans the workspace height on desktop. Data and Structure modes hide the SQL editor and results without unmounting their controller; SQL mode places the bounded, vertically resizable editor above its results. Query tabs, drafts and results survive these mode changes. Ctrl+Enter or the execute action submits selected SQL when a selection exists, otherwise the complete draft; result exports use the exact submitted statement. Structure mode reads actual DuckDB columns, row count, constraints, indexes and DDL, not inferred relationships. A single export menu exposes the existing CSV and JSON actions. Page size, sorting and page changes are inspector reducer transitions; obsolete preview responses cannot replace the current request.

The SQL terminal shares cell selection, copy, context actions and explicit inspection across result grids. Desktop exports stream native query chunks independently of preview pagination; browser exports are bounded. SQL exports re-execute the statement and respect explicit LIMIT. Timestamped filenames and file receipts are handled by the shared export service.

### Required notifications and model maintenance

`use_notification_service()` checks the required root `NotificationProvider` invariant. Consumers use the service directly rather than treating its context as optional. The service is an opaque callback wrapper. Desktop model maintenance composes `ModelSlotView`, `ResolvedModel` and `ModelPack` under `platform/desktop/maintenance/models/`. The parent retains shared busy and pending state; the child components own focused presentation and callbacks.

## Dictionary session catalogue ownership

DatabaseBoundary memoizes WordQueryService by the identity of the opened Database session. Cloned database handles preserve that identity; a fresh open creates a new identity even when its metadata and native service compare equal. The dictionary query service owns the existing FilterCatalogue through a shared local initialization future. Browse owns only loading/ready/failure presentation and a retry action. Navigation therefore reuses pending and completed catalogue work without introducing global state or a second catalogue representation. A response remains associated with its original query service and cannot update a replacement session.

## Workspace route motion

Ordinary route changes animate the incoming workspace through the existing Animato stage animator. Persistent shell elements remain stationary; navigation does not wait for outgoing animation.

## Workspace entrance motion

Workspace route entrance uses opacity-only motion to avoid translated layout overflow. Practice setup and Courses participate; game-specific motion remains separate. Route focus avoids unintended scrolling. The mobile drawer has independent scrolling and closes on navigation, outside click or Escape. Browser verification remains outstanding.

## Game feature crate

`zipeek-games` owns game-specific Yew components, icon catalogue, setup and game engines. The application supplies the themed shell, routing and dictionary, speech and history capabilities through typed adapters. No reverse dependency on `zipeek-web`. See [Icon Pairs](../games/icon-pairs.md).

## Shared presentation inventory

Existing `zipeek-ui` owns configuration sections/fields/option groups, status notices and stroke progress. `zipeek-web/src/shared/ui` owns confirmation dialogs, drawers, input, loader, scroller and feedback (empty/error/inline error and technical details). The shared browser `ConfigRangeField` owns the Simulator and recognition-policy slider track, thumb, exact-value control and typed callback; browser-native spinner chrome is hidden using Tailwind variants, while native input semantics retain keyboard accessibility. Simulator retains its existing adapter, icon mapping and diagnostic selectors. Extend these owners before adding generic controls; game components cannot depend on the web crate. Candidate extraction of icon controls and segmented outcomes requires a separate adoption and accessibility check. No shared UI API changes in this checkpoint.

### Theme cursor tokens

`styles/cursor_tokens.css` belongs to the Appearance preset contract (`data-theme-preset`), not the category/topic resolver in `zipeek-themes`. It uses local embedded fixed-size SVG artwork and native cursor fallbacks. Tailwind `cursor-theme-default`, `cursor-theme-pointer`, `cursor-theme-grab`, `cursor-theme-grabbing` `cursor-theme-writing`, `cursor-theme-disabled`, `cursor-theme-wait` and `cursor-theme-progress` utilities preserve explicit interaction variants; preset previews reuse the same artwork token. Theme changes require no additional context, persisted preference, event listener or worker. Native cursor support and hotspot alignment require browser acceptance.

## Courses viewport ownership

The `/courses` route mounts the Courses world owner directly. Its existing sidebar entry, icon, order, shell and window chrome remain intact. Courses removes content padding and owns the full remaining viewport at every breakpoint. It has no track tabs, heading or intermediate landing page. Feature selection and acquisition callbacks update local workspace state without changing routes. The current foundation waits for the separately supplied SVG and does not render a temporary map or contextual panel. See [Courses world](../learning-practice/courses/unified-world.md).
