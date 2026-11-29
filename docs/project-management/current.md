## Active R706 handoff: injected monotonic performance clock (2026-11-29)

`AppEnvironment` now owns an opaque `PerformanceClock` rather than exposing `web_sys::Performance` to component code. The `use_performance_clock()` hook provides the monotonic clock to CharacterBuilder, pointer drag, and the existing Animato stage/practice transitions. The 350 ms suppression and animation durations are unchanged; the browser capability is acquired once during bootstrap. Existing required provider hooks remain explicit. An audit of optional `use_context` call sites found both required and legitimately optional contexts; no blanket panic conversion was applied.

At the user's request, Cargo, Rustfmt, Clippy and browser checks were not run. The updated WASM component tree and timing paths need a local build and interactive confirmation.

## Active R706 handoff: required router navigation hook (2026-11-29)

Added `use_required_navigator()` as the explicit router-provider invariant for routed components. Practice Setup, Settings, and Word Set Panel now use the same hook. Word Set selection remains optional, and route-query serialization errors are still logged. No routes, dependencies, persistence, or UI behavior were intentionally changed.

At the user's request, no Cargo, formatting, Clippy, tests, or browser checks were run. Next: compile this handoff and verify Word Set practice launch, Settings tab deep links, and Practice Setup navigation in the browser.

## Active R706 handoff: typed settings navigation and explicit Yew imports

Settings navigation is now a function component with typed props rather than a positional `navigation::view(...)` helper; explicit imports replace unnecessary deeply qualified component markup in Practice, Pinyin Courses, and Not Found. The pedagogy model also names its `AssessmentEvent` dependency explicitly. No state, route, storage, or DOM contracts were intentionally changed.

This is an unverified WIP; no Cargo, formatting, linting, or browser checks were run at the user's request. Next: local build and WASM UI verification, then evaluate remaining multi-argument rendering helpers case by case.

## Active R706 handoff: typed browser persistence and recognition observers

This WIP replaces raw browser storage injection in the Word Sets reducer/provider and initial Practice Setup state with domain capabilities owned by `AppEnvironment`. The shared `use_query_params()` hook removes repeated router parsing in selected pages. Recognition theme watching now uses typed `MutationObserver` and `MediaQueryList` APIs with explicit teardown, and the observer uses the root cached in `BrowserDocument`.

No Cargo, formatting, linting, archive validation, or browser tests were run for this batch by request. Next: local native and WASM builds; test saved Word Sets, setup HSK defaults, route query navigation, and recognition theme repaint (including system scheme changes and unmount cleanup). Other browser storage consumers and typed AI settings remain follow-up work.

## Current implementation handoff (R706 WIP)

The ready-only `WordQueryService` now supplies mini-game vocabulary, Icon Pairs, Crossword, and Write Hanzi, in addition to previously migrated practice and saved-set consumers. These pages no longer call `dictionary.database()` for their vocabulary queries. The service exposes only purpose-specific word query APIs, and page-level error display remains unchanged. Deep relative statistics-test references were also normalized.

This batch has not been compiled, formatted, linted, or tested at the user's request. The next step is a local `cargo build 2> build.log` and WASM build, followed by diagnostic fixes. Other database consumers, browse queries, personal storage, and typed AI configuration are separate pending work.

## Active: R706 ready-only word query capability, game and Word Set consumers (2026-11-29)

Cloud Match, Character Hunt (standalone and resumable), and the saved Word Sets page now load vocabulary through the existing database-ready `WordQueryService` rather than retrieving `Dictionary` and repeatedly checking database readiness. The service now owns typed word-by-ID and Character Hunt filter queries, alongside its existing practice and HSK methods. Three statistics fixture tests now use explicit module imports instead of triple-parent paths. No dependencies, data formats or schema changes. Source-only WIP; Cargo, Rustfmt, Clippy, WASM and browser tests were not run at the user's request. Next: run a locked build and verify selected Word Set, HSK and filtered game sources in the browser.

## Active: R706 typed browser speech event lifecycle and deep-import cleanup (2026-11-29)

Local speech WebSocket, MediaRecorder and playback handlers now use typed `web-sys` event binding methods rather than reflective `on*` property assignment. Live connection setup uses a single completion promise with a cancellation-safe handler owner; dropping the connection attempt removes temporary listeners and closes an incomplete socket. Live message handling uses `MessageEvent::data()`. Practice registry, statistics and learning settings now avoid selected triple-parent module paths. Source-only WIP: formatting, Cargo build, WASM build and tests were deliberately not run. Next: build on Windows, check the WASM target and perform browser speech acceptance.

## Active: R706 monotonic browser interaction timing and CharacterBank composition (2026-11-29)

Typed `Performance` is acquired during application initialization. CharacterBuilder click suppression and Animato transition frame deltas use monotonic browser time. CharacterBank now renders a dedicated tile component instead of building event handlers in its render loop. This is an unverified source candidate: format, Rust/WASM compilation, tests, desktop and browser interaction acceptance were not run at the user's request. Next: locally compile the archive and review drag/touch suppression, component interaction, stage transitions, reduced motion and error diagnostics.

- R706 ready-query continuation: migrated Word Spotlight, Browse meanings and relations, vocabulary courses, Hanzi recognition, Character Hunt fallback, sentence verification and translation practice vocabulary into injected WordQueryService; no new dependencies or database changes. Native compilation and WASM checks not run for this handoff.

- R706 WIP: Centralized browser cross-tab storage events with typed domain notifications (preferences/navigation/recording, saved Word Sets and practice sessions); switched drawer navigation updates to in-process notifications, and extracted an owned global browser error monitor. Unverified pending local build.
