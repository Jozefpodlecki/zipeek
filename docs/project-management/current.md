## R710 WIP - Configurable Type exercise (2026-11-29, unverified)

- Active task: replace separate Pinyin/Hanzi/meaning typing mechanics with one configured `type` exercise using `ChineseTextInput` and shared custom Practice choice controls.
- New typed prompt/answer configuration, pure assessment, session validation, and config E2E selectors; removes `type-pinyin` under the zero-backward-compatibility policy.
- Old saved sessions and profiles using `type-pinyin` must be recreated; no migration or legacy alias is provided.
- Pending locked native and WASM checks, Rustfmt, Clippy, unit tests, and browser IME/E2E validation. `ChineseMeaning` accepts the dictionary Chinese headword, not free semantic paraphrases.

## R710 WIP - Shared Chinese text input (2026-11-29, unverified)

- Active task: reusable native-IME-safe Yew input for Hanzi answers and Pinyin reading, with local reducer and typed callbacks.
- Integrated authored fill-blank/dictation, Spot Mistake, and Type Pinyin; exercise assessment and scoring remain owned by their feature reducers.
- Pending Rustfmt, locked native and WASM checks, Clippy, Chrome E2E IME/composition verification and review of existing R709 compilation status.

## R709 WIP - Residual path cleanup (20261129-173736 UTC; unverified)

- Shortened 153 qualified references in 84 Rust files; 83 previous-inventory matches remain for deliberate review.
- Rustfmt, Cargo native/WASM compilation and browser tests remain pending.

## R709 WIP - Final explicit-import audit (20261129-173258 UTC; unverified)

- 223 qualified references shortened across 87 Rust files.
- Compiler, WASM, formatting and browser checks remain outstanding; run before promoting R709.

## R709 WIP - Application import boundaries (20261129-171850 UTC; unverified)

- Active task: normalize unambiguous qualified application paths with explicit imports, preserving existing runtime behavior.
- This checkpoint updates 78 Rust files; compiler, WASM and browser checks have not run here.
- Blocker: run `cargo fmt --all --check`, `cargo check --workspace --all-targets --locked`, and `cargo check -p zipeek-web --target wasm32-unknown-unknown --locked` locally, then investigate any diagnostics.

## R706 WIP — live speech responsibility split (2026-11-29; unverified)

- Replaced the monolithic browser `local_speech/live.rs` with `live/mod.rs`, `connection.rs`, `capture.rs`, `transport.rs`, `packetizer.rs` and `protocol.rs`. Existing public `LiveConnection` and `LiveEvent` paths remain exported through `local_speech::live`.
- Preserved the embedded 44-line `live_capture_processor.js` AudioWorklet shell and existing typed `web-sys` audio graph, PCM16 framing and recognition callbacks. This is a responsibility-based source extraction, not a new protocol or state machine.
- Audited ten concrete future refactor regions in `zipeek-web`, recorded in `docs/engineering/zipeek-web-refactor-candidates-20261129.md`. None of the ten are changed in this handoff.
- **Not compiled, formatted, linted, unit-tested or browser-tested** at user request. Verify WASM plus speech capture/finish and cancellation behavior on the local machine.

## R706 WIP — Typed live microphone AudioWorklet adapter (2026-11-29; unverified)

- Moved the browser-required `AudioWorkletProcessor` registration and sample buffering into a dedicated, minimal `live_capture_processor.js` module, compiled into the WASM crate via `include_str!`. No external fetch or Pages path is introduced.
- Replaced reflective AudioWorklet construction, audio-node wiring and message-port handlers with existing `web-sys` typed APIs. Expanded only `web-sys` feature flags; no dependency version changes.
- Gave microphone tracks, AudioContext, nodes, message port and temporary worklet URL a single Rust owner. Partial asynchronous worklet initialization and transport errors use destructor cleanup.
- Preserved fixed 2048-sample worklet frames, the Rust 16 kHz PCM16 packetizer, streaming protocol, and `LiveEvent` public contract.
- **Not compiled or browser-tested:** run a WASM compile and manually verify microphone start, speech ready, finish, final transcript, permission denial, abort during initialization, and drop/unmount cleanup. `getUserMedia()` promises that outlive cancellation still require special browser-level lifecycle verification.

R706 WIP: Exercise continuation now carries one typed exercise kind instead of a growing boolean selector matrix. E2E selectors migrated to data-practice-continue and data-exercise-kind. Changes are not compiler/browser verified.

R706 WIP: database diagnostic simulator module split, monotonic elapsed timing and service-owned recording preference UI migration. Source handoff remains unverified pending local native/WASM build.

## R706 handoff: owned theme transitions and SQL Terminal layout

SQL Terminal page composition has moved to the existing module folder's `mod.rs`; the Rust import path is unchanged. Theme and Appearance providers now own a `ThemeTransitionTimer` holding the root element and cancellable timeout. Repeated transitions cancel the prior timer; dropping the owner removes its DOM attribute. No dependency or persistence changes. Build, formatting, linting and browser verification remain outstanding at user request.

R706 WIP: StageAnimator now owns cancellable requestAnimationFrame-driven Animato motion for app stage, database entrance and practice exercise transitions. Stage components retain content switching, while typed Window.match_media handles reduced motion. CSS custom properties isolate animated opacity and offset from other inline styles. Native/WASM build and browser verification not run at user request.

R706 WIP: PreferencesService now returns validated AppearanceSettings (preset, density, Hanzi font, character size), and AppearanceManager owns applying those settings to the browser document. Bootstrap no longer constructs raw DOM attribute tuples; Character Settings reads the same typed snapshot. The font key remains in the existing preferences JSON. Compilation and browser verification not run at user request.

R706 WIP: PalettePreview now uses Tailwind v4 utility classes for all preview layout, borders, spacing, and CSS-variable colours. palette_preview.css retains only the six scoped data-palette colour-token sets. The compact and detailed preview contracts remain unchanged. Rust/WASM and browser validation not run at user request.

R706 WIP: Image Server Settings now uses a typed reducer for URL, request status, feedback, and preview state; stale async results and blob URL cleanup remain guarded. PreferencesService owns image-server URL read, validated save, and reset. HSK Preferences Selector now uses named standard options, dedicated buttons, a local visible-system filter, and multiline Yew attributes. Cargo/format/tests not run at user request.

R706 decision (2026-11-29): **Defer reorganizing root-level `zipeek-web/src` Rust modules.** Group by responsibility only when related architectural work justifies it; keep the current source layout for now. See `docs/project-management/tasks.md` under deferred module organization. No source move is approved.

R706 WIP: Profile settings now uses a typed ProfileTabButton, shared selection callback, semantic data-tab labels, keyboard arrow/Home/End navigation with focus movement, roving tabindex, and linked tab/panel ARIA IDs. Profile Yew attributes are formatted on separate lines. Build and browser tests not run at user request.

R706 WIP: Theme palette preview colours now live in scoped CSS. A shared PalettePreview component renders compact Settings swatches and detailed Themes previews using data-palette. Removed Preset::colors and inline colour styles; all six presets and persisted selection keys remain unchanged. Cargo, Rustfmt, Clippy and browser verification not run at user request.

R706 WIP: PracticeProfilesStore now owns browser storage for practice profiles and is injected through the application environment. The practice profile hook reads and writes through this capability. PersonalDataService owns an OpfsStore with Navigator confined to the OPFS adapter, and missing files are classified using DomException rather than formatted error text. Small required navigator, performance clock and practice profile store hooks are grouped in hooks/mod.rs. Builds and browser checks not run at user request.

R706 WIP: PreferencesService now owns a single owned PreferencesStore (rather than holding Storage and rebuilding the store per operation); migrated direct routed UI consumers to the shared preference capability. Build not run.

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

- R706: practice, Browse, exclusions, and speech recording dictionary reads use ready-only word queries; SQL Terminal and database diagnostics use a separate injected read-only debug query service. OPFS inspection interop is being consolidated. Pending Windows/WASM compilation.

R706 WIP: SpeechService now owns browser synthesis, request/cooldown state, utterance callbacks and monotonic retry scheduling. Speech requests return typed SpeechError; Mandarin playback uses SpeechService::speak_mandarin(). Matching autoplay read/write operations live on PreferencesService. No new dependencies or storage format changes. Build and browser checks not run.

R706 WIP: `AppEnvironment` now constructs and owns one `AppearanceManager`. Startup setup and `AppearanceProvider` share it rather than creating their own instances. `ThemeProvider` passes the manager to the nested appearance provider. Existing theme timers remain component-owned; no persistence format or dependency changes. Native/WASM build and browser checks not run at the user's request.

- R706 pedagogy: split recognition into model/evidence/projection modules; move vocabulary regions and grammar course/check content to JSON authored assets, with checked-in generated Rust tables preserving static APIs and offline behavior. Regenerate using `python scripts/generate_pedagogy_curriculum.py`. Characters/Radicals course tracks remain a separate feature task; no new dependencies. Compilation/browser verification pending.

- R706 practice setup: Saved-profile form state is now a reducer; Summary is composed of four typed Yew components with responsibility-specific properties rather than positional `render(props)` helpers. Context was intentionally not introduced for direct parent-child state. Native/WASM verification pending.
