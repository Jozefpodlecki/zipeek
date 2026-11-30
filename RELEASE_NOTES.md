## R711 WIP: Speech provider separation

- Split `SpeechService` into browser and local synthesis providers with aggregate local-first Mandarin fallback.
- Trusted desktop local synthesis can run without enabling microphone or local recognition.
- Renamed the local speech backend management hook to `use_local_speech_status`.
- Retained E2E silent mode, request cancellation and fallback notifications.
- Speech Settings keeps explicit microphone provider selection while pronunciation uses automatic provider selection.
- Rust/WASM build and browser tests are not run in this environment.

## R711 WIP: Practice session organization and Summary controls

- Extract local-session generation and async request guards into generation_hook.rs.
- Extract step-bound completion/retry and Endless finishing callbacks into actions.rs.
- Extract exercise content rendering into content.rs, page layout into layout.rs, and session progress computation into progress.rs.
- Keep session restoration, history finalization, reducer state, and session storage semantics intact.
- Restore icon-only Summary launch action with an accessible Start practice label and existing preparing feedback.
- Remove redundant selected-count and Edit text; keep exercise rows clickable with a disclosure icon.
- Replace the Save configuration Optional text with a disclosure chevron.
- Render Endless with an enlarged infinity symbol in both session-length selectors.
- Static source and ZIP-integrity verification only. Rust, WASM and browser tests not run in this environment.

## R711 WIP: Matching components and WASM compilation corrections

- Split local quiz Matching into matching/mod.rs, matching/board.rs, and matching/waveform.rs; retain the existing two-column selection, audio playback, pairing feedback and Continue behavior.
- Move waveform_bar to local_quiz_session/utils.rs alongside its existing unit test.
- Correct Yew 0.23 use_effect_with teardown by returning a closure that drops an optional endless-session interval.
- Make all Matching tile style branches return yew::Classes, preserving semantic theme feedback tokens.
- No dependency, database, or persisted-session changes. Source checks only; native Rust and WASM compilation unavailable in this environment.

## R711 WIP: Exercise-specific practice configurations (2026-11-30)

- Give every Practice exercise its own typed `ExerciseConfiguration` variant and configuration struct, including exercises with no adjustable settings.
- Separate Matching and Multiple Choice settings, and retain each exercise's existing format selection, round options and saved session behavior.
- Give Story Builder, Reading Comprehension and Conversation Practice distinct typed wrappers around their existing narrative settings.
- Replace shared Quiz, Narrative and Standard configuration variants; update session creation, validation, generation, launch, rendering and focused tests.
- Stored sessions using the former shared configuration shapes are not migrated. Existing user sessions in those formats will not decode as the new format.
- No dependency or database changes. Source checks only; native Rust and WASM compilation not available in the packaging environment.

## R711 WIP: Practice creature feedback and responsive artwork

- Preview Matching and Multiple Choice completion immediately, before Continue advances the persisted session.
- Keep fixed-session progressive illumination and use temporary Animato glow and small sparkle bursts in Endless mode.
- Intensify Endless celebration for completed-exercise combinations and milestones without extending the animation indefinitely.
- Widen horizontal creature artwork responsively on desktop using the existing high-resolution source instead of unnecessary resolution-specific duplicates.
- Respect reduced-motion preferences and retain the existing creature artwork for every appearance preset.

## R711 WIP: Practice session interaction and visual refinements

- Make the endless-session Finish action visible above the exercise, with confirmation after one completed round.
- Allow Matching pairs to start from either column, preserving existing pair assessment and optional Hanzi audio playback.
- Increase matched-tile visual differentiation, use a rectangular labeled Continue action, and make the practice surface slightly translucent.
- Center the progress creature and exercise as one compact cluster with less wasted vertical space.

## R711 WIP: Practice Summary launch UX (2026-11-30)

- Replaced redundant per-exercise summary tiles and repeated labels with compact editable exercise rows. Matching shows the selected question format, configured pair count and a reversed-column indicator only when enabled.
- Condensed the vocabulary summary and session-length selector. Removed the three implementation-detail labels from Summary.
- Collapsed optional profile saving behind a disclosure while retaining existing saving and feedback; updated the affected browser test to open the disclosure before entering a name.
- The Start practice action displays a preparing state, waits for session creation, then plays an Animato exit before navigation. Practice session entry uses the existing Animato entrance. Reduced-motion preferences bypass both animations.
- No new dependencies, database changes or saved data format changes. Source integrity and static checks completed; native Rust/WASM builds and browser acceptance tests were unavailable in the packaging environment.

## Type Hanzi input browser coverage (2026-11-30)

- Added focused browser journeys through the real Type exercise for Hanzi typing/correction, Tab focus, Enter grading, review/reset, browser composition and same-turn IME guards, paste-input events, retry evidence and reload. Guided copying remains recorded as assisted, partially correct Hanzi-typing evidence.
- All eight Chrome scenarios passed: four at `/` and four at `/zipeek/`. All eight MP4s are validated and checkpoints captured. Representative graded-answer and provisional-composition screenshots were inspected. The focused target compiles and the new Rust files pass Rustfmt; diff whitespace checks passed.
- Fixed one existing WASM E0716 error by removing a temporary borrow in the Characters course page. Both harness WASM builds passed. No dependency, installed database or personal-storage changes.
- Root evidence: `target/e2e/root-35924-1795996737988212700`. Pages evidence: `target/e2e/pages-20056-1795996791436352600`. Initial restricted driver-download/process-cleanup failures were resolved by running the approved tests with normal browser permissions. Existing unused-import/linker warnings remain.
- Microsoft Pinyin/mobile candidate windows and real system clipboard behavior were not exercised. Browser composition and paste-event simulation do not establish OS IME conversion, unhinted recall or full-application acceptance. The earlier missing Characters route-matrix case remains outside this batch.
- Complete source snapshot: `zipeek-source-0.1.0-20261130-000148.zip`. Source files are at the ZIP root and existing working-tree changes are preserved. Generated databases, browser evidence/build outputs and separately acquired inputs are excluded; follow the documented setup steps. This is a routine snapshot, not a numbered accepted release.

## Supplied proverb import (2026-11-29)

- Added `proverbs(proverb_id, traditional, english_translation, source_id)` and integrated the pinned CSV with normal dictionary generation. Only the requested Chinese/English columns supply content; source title selects attribution.
- Imported 3,035 proverbs, omitted one empty placeholder, normalized whitespace and removed `Lit.` labels from 222 translations while preserving their text. The original CSV is unchanged. Distinct translations remain separate; uncertain OCR is not guessed away.
- Added deterministic deduplication/IDs, strict input validation, transactional insertion, provenance/notices, artifact copy/checksum/reopening coverage, manifest proverb counts and required installer notice handling. No dependencies changed.
- Passed 77 generator unit tests, 20 schema/preparation integration tests, six installer tests, focused new-file Rustfmt, diff whitespace and local Markdown links. Existing missing test imports and an unnecessary test Debug bound were corrected to enable these checks.
- Generated and verified `target/db-workflow/generated/proverbs-20261129-final/hanzi.duckdb`: 120,970 dictionary entries and 3,035 proverbs. Full generation, export comparison and read-only reopening passed; all nine artifact checksums match. The installed dictionary is unchanged. Browser/WASM/full-workspace acceptance and remaining generator integration targets were not run.
- Included in the current complete source snapshot identified above. Generated candidate databases remain separately available under `target/db-workflow/`.

## Tauri shutdown compiler fix (2026-11-29)

- Registered both shutdown commands through their defining module to resolve Tauri's generated command macros.
- Passed locked `zipeek-app` Cargo check, focused Rustfmt and focused diff whitespace validation. Runtime, WASM, browser and full workspace acceptance were not run.
- Included in the current complete source snapshot identified above.
- No dependency, IPC command name or data format changes.

## R711 WIP: WASM compile fixes after Characters acquisition mosaic

- Corrected missing `HskBand`, `AssessmentCapability`, and `word_sets` imports.
- Routed vocabulary loading through `WordQueryService` rather than `Dictionary` in session and generation callers.
- Bound Chinese input IME composition events with NodeRef-backed DOM listeners because Yew 0.23 does not expose the two composition event attributes as typed callbacks.
- Corrected Character Set acquisition error ownership and selected-set identity comparison.
- Fixed shadowed `example_pinyin` function, obsolete exercise action props, the practice readiness argument borrow, and private diagnostic component props.
- No new dependencies or database changes. Native WASM build and tests not executable in the packaging environment; rerun build to verify.

## R711 WIP - Character and radical acquisition mosaic

- Replaced placeholder Characters page with shared CourseWorkspace, 100 selectable mosaic regions and paginated full-dictionary character inventory.
- Grouped characters by primary Unihan radical, and assigned characters without radicals deterministically to a Unicode scalar group. All 214 Kangxi radical identities are exposed via groups.
- Added browser-local Character and Radical study-set storage with strict item validation and a lightweight reveal/review practice flow. These are distinct from Word Sets; existing specialized exercises are not yet set-aware.
- Added typed read-only character/radical queries and tests for region coverage and set identities.
- No schema, migration, dependency, or generated DuckDB changes. Rust/WASM tests not run in this environment.

## R711 WIP - Browser WASM compile fixes and Courses entry points (2026-11-29)

- Imported `BlobPropertyBag` in browser speech module and `JsCast` in live WebSocket transport.
- Added `BrowserDocument::active_element()` to preserve the recognition workspace focus abstraction.
- Added a Characters & Radicals course route and navigation tab linking to existing Radical Forge and Write Hanzi.
- Added a Grammar Classifiers entry point linking to the existing Classifier Market game.
- Did not implement data-backed radical or classifier lessons; those require verified queries and classifier association import.
- Static source checks and source ZIP integrity only. Cargo, WASM and browser tests unavailable in this environment.

## R711 WIP: exclude optional Unicode notice from dictionary web installation

- `db-install` excludes the generated candidate's additional `notices/LICENSE.txt` from the installed web bundle and rewrites the installed manifest accordingly.
- The generated candidate retains its notice file and its original checksum manifest; source verification is unchanged.
- Existing mandatory attribution and licence notices remain required and verified; unexpected non-optional artifact paths are still rejected.
- Removed the unused `std::fs::read_to_string` import from the CLI evidence module.
- Native Cargo/build and install tests were not run in this environment.

## R711 WIP: enrichment bulk helper import fix

- Fixed native compile error E0603 by importing shared `BULK_ROWS` and `bulk_sql` directly from `crate::bulk` in `import/enrichment.rs`.
- Kept `report_progress` in `import::storage`, where it belongs.
- Audited remaining generator imports for the old storage helper path.
- No schema, dependency, database artifact, or other functionality changes.
- Cargo compilation remains unverified in this environment.

## R711 WIP: modular Unicode importer and visibility fix

- Moved shared SQL batch helpers to the crate-level `bulk` module, fixing E0603 from accessing private `import::storage`.
- Split the Unicode importer into archive verification, source parsing, DuckDB writing, and focused tests.
- Preserved the existing pinned Unicode 17.0.0 source contracts, signed residual strokes, and direct ZIP reading.
- Kept schema, Rust dependencies, and generated database artifacts unchanged.
- Cargo and native database generation remain unverified in this environment.

## R711 WIP: Maintained dictionary documentation consolidated

- Consolidated maintained release-named schema and Unicode notes into the topic-owned `schema.md`, `sources.md`, and `regeneration.md`. Retired the redundant R259 pointer; historical audit remains archived.
- Removed outdated Dictionary Browse mockup and proposal images, their live concept reference, and stale entries from the Docs search index.
- Restricted `docs/project-management/current.md` to active work, blockers, and next verification rather than accumulated release narratives. No generator behavior, dependencies, or database files changed.
- Validation: packaged-file, content-reference, and Docs index consistency checks only; Rust toolchain and native/browser checks unavailable.

R711 WIP: Unicode ZIP preparation migrated to Rust (2026-11-29)

- `zipeek-db-gen` now reads `Unihan_IRGSources.txt` directly from the pinned Unicode 17.0.0 ZIP using the `zip` crate already present in `Cargo.lock`. It verifies uncompressed size and SHA-256 before parsing.
- Removed the Python preparation script, extracted text input, and derived `MANIFEST.toml` entry. No manual preprocessing step is required for `cargo make db-check` or `cargo make db-generate`.
- Kept verified Unicode source and licence files bundled with the project and retained existing database schema/import logic.
- Updated the direct dependency list and lockfile package dependencies for existing pinned `zip` 9.4.1. No additional ZIP version introduced.
- Static checks only. Cargo, Rustfmt, DuckDB database generation, and browser verification not run because the toolchain is unavailable.

## R711 WIP - Unicode radical source integration (2026-11-29)

- Pinned Unicode 17.0.0 `CJKRadicals.txt`, `Unihan.zip`, extracted `Unihan_IRGSources.txt` and Unicode License V3 in the existing generator source manifest.
- Added generator import for radicals, alternate radical forms, character associations and total stroke counts, and a deterministic source preparation script.
- Removed the editorial `sense_curations` overlay table. Classifier tables remain unpopulated until source-specific parsing is implemented.
- Static source and Unicode-content checks only. Cargo, DuckDB generation and WASM tests were not run.

## R711 WIP - Classifier and Unicode radical schema preparation (2026-11-29)

- Extended the regenerable DuckDB schema with classifiers, attested word/sense classifier links, variant-preserving Unicode radical forms, radical-stroke metadata, and optional curated sense presentation.
- Documented exact version-pinned Unicode and candidate classifier inputs with licence/provenance checks. No external data was ingested; no database was regenerated.
- Manual CC-CEDICT editorial work remains in a separate agent session. Native DuckDB, Rust and WASM validation pending.

## R710 WIP: Hanzi Writing workspace architecture (2026-11-29, unverified)

- Consolidated Hanzi Writing action adapters into `practice/commands.rs`, with typed target selection and unchanged reducer dispatch behavior.
- Added `practice/view_state.rs` for pure, character-scoped status, feedback, progress and E2E counter derivation.
- Consolidated assistance configuration and epoch-timer hooks in `practice/lifecycle.rs`; moved canvas paint/resize effect into `practice/canvas_input.rs`.
- Reused one reducer reset helper for Select, Loading, Load, Undo and Clear while retaining epoch invalidation and original session transition semantics.
- Added unit tests for stale character presentation, active progress and cancellation of pending assistance/replay on loading.
- No dependencies, browser storage formats, routes, or user-facing controls changed intentionally. ZIP integrity and source-diff checks only; Cargo, Rustfmt, WASM and browser E2E not run.

## R710 WIP: build fixes and ten Yew presentation boundaries (2026-11-29)

- Corrected production imports for `ExerciseInstance` in `zipeek-ai-protocol::prompts::exercise_simulation` and `BTreeMap` in `zipeek-tts-stt::candle_streaming_stt::zipformer32`, resolving the two E0425 diagnostics in the user-supplied native build log. Compilation of this checkpoint remains unverified.
- Refactored ten Yew component areas: Tone Detective, Cloud Match, Market Bargain, Image Server Settings, Sentence Translator, Personal Backup, Crossword, Write Hanzi, Vocabulary Exercise, and Vocabulary Explorer.
- Extracted six typed/presentational subcomponents within those areas: `ToneDetectiveWelcome`, `CloudMatchNavigation`, `ImageServiceFeedback`, `BackupExportActions`, `WriteHanziRouteStatus`, and `VocabularySearchSuggestions`.
- Added or clarified `data-component`, `data-state`, and selected `data-action` markers for lifecycle and E2E assertions while preserving existing legacy selectors and callback ownership.
- No dependency changes, schema changes, or intentional gameplay, persistence, or assessment behavior changes.
- ZIP layout and modified-file contents are statically verifiable; native/WASM compilation, Clippy, Rustfmt and browser E2E are **not run** in this environment. Confirm corrected native build and full browser workflow before accepting.

## R710 WIP - Configurable Type exercise (2026-11-29)

- Consolidated `TypePinyin` into `TypeExercise` (`type`) with typed prompt and answer options for Pinyin, Hanzi, English gloss and dictionary-backed Chinese meaning.
- Reused `ChineseTextInput`, existing Practice checkbox controls and a new shared `PracticeChoice` radio control. Assessment is pure and keyed by answer representation; Yew remains responsible for retry/review and session progress.
- Updated the Practice setup reducer, registry, session options/validation, dictionary evidence ID, and E2E selectors. Existing `type-pinyin` sessions and saved profiles are intentionally not migrated under `AGENTS.md` policy.
- Added unit tests for configuration validity, glossary comparisons and prompt isolation, and selector-oriented E2E changes. Builds, Rustfmt, Clippy, and browser tests have not run in this environment.

## R710 WIP - Native-IME-safe shared Chinese input (2026-11-29, unverified)

- Added reusable typed `ChineseTextInput` (Hanzi/Pinyin modes, single-line/multiline, controlled text, optional Enter commit and composition notifications). Local reducer owns only the IME draft/composition state; no global context or provider added.
- Reused it in authored Hanzi fill-blank/dictation, Spot Mistake and Type Pinyin, preserving feature-owned scoring and retry behavior. Added stable widget selectors and native reducer tests.
- Retained native Windows/mobile IME candidate rendering; no built-in candidate engine or new dependencies. Enabled `web-sys/CompositionEvent` for typed callbacks.
- Rustfmt, native/WASM checks, Clippy and browser E2E not run in this environment. R709 accumulated compiler verification also remains outstanding.

## R709 WIP - Residual qualified-path cleanup (20261129-173736 UTC; unverified)

- Reviewed the 236 matches from the previous final-audit inventory and shortened 153 unambiguous implementation references in 84 Rust files.
- Imported ordinary application functions, enum types, test utilities, browser types and standard-library symbols at module or test-module scope. Aliased overlapping GeoAssets and AI-protocol functions.
- Left 83 previous-inventory matches unchanged where an existing name, scope, macro, or intentional namespace makes a direct import inappropriate. These are not all violations.
- No dependency or intentional behavior changes. Source inspection and archive integrity are the only verification available here; Cargo, Rustfmt, native/WASM compilation, Clippy and browser E2E were not run.

## R709 WIP - Explicit import final audit (20261129-173258 UTC, unverified)

- Shortened 223 qualified expressions in 87 Rust source files without dependency changes.
- Used explicit aliases for `std::error::Error`, `std::io::Error`, `std::io::Result`, and other ambiguous symbols.
- Kept namespace-oriented API calls, macro definitions, visibility expressions and conflicting or scoped paths qualified.
- Static source/ZIP verification only. Rustfmt, native/WASM compilation, Clippy and browser E2E checks remain outstanding.

## R709 WIP - Application-level explicit imports (20261129-171850 UTC; unverified)

- Normalized 132 qualified references across 78 Rust files, covering course-progress and practice-setup functions, Hanzi Writing UI helpers, browser interop types, DB-generation utilities, E2E page objects, and other application boundaries.
- Used module-level imports for non-ambiguous implementation references. Deliberately retained `serde_json` namespace calls, error/result type qualifications, module visibility paths, and test-only references when importing at production scope would be inappropriate.
- Did not modify dependencies or intentionally alter game logic, persisted formats, or browser behaviors.
- Import normalization is source-reviewed only. Run `cargo fmt --all --check`, native workspace checks, targeted WASM checks, and browser E2E tests before calling this checkpoint verified.
- Full archive: `zipeek-R709-WIP-explicit-import-application-boundaries-20261129-171850.zip`.

## R709 WIP: application and standard-library explicit-import continuation (20261129-171223 UTC)

- Continued from `zipeek-R708-WIP-explicit-import-stdlib-continuation-20261129-170205.zip`; R708 remains a build-unverified WIP rather than an accepted release.
- Shortened 128 qualified implementation expressions across 60 distinct Rust files. Imported individual functions, enums, types and constants at module scope, including test-local imports where needed.
- Normalized remaining call sites involving `zipeek_exercises`, `zipeek_ai_protocol`, course-pedagogy helpers, database prepared queries, filesystem/path APIs, and browser interop utilities.
- Retained fully qualified paths for namespace-oriented serialization and logging, error-trait/type disambiguation, visibility restrictions, and locations with potential symbol collisions. No dependency or intentional behavior changes.
- Static source/diff, import-scope and ZIP integrity checks only. Rustfmt, Cargo native/WASM compilation, Clippy and browser E2E were not run in this environment. Verify before accepting R709.

## R707 WIP: Word Spotlight header and Browse focus selectors (2026-11-29)

- Extracted Word Spotlight Hanzi, traditional variant, pinyin and copy/listen controls into the typed `WordSpotlightHeader` component. The parent still owns clipboard effects, mounted-state guards and word loading.
- Preserved the `data-copy-hanzi` hook and added `data-component="word-spotlight-header"` and `data-action="copy-spotlight-hanzi"` for E2E tests.
- Added observable `idle`/`suggesting` state and clear-filter action selectors to Browse Search, and expanded pure keyboard wraparound tests for empty and single-option lists.
- No dependency changes or intentional behavioral changes. Source packaging and static checks only; Cargo, WASM and E2E verification remain pending.
- This is an R707 WIP checkpoint, not an accepted major release.

## R707 WIP: Browse autocomplete and Hanzi controls (2026-11-29)

- Extracted the Browse Search suggestion list as a typed Yew component. The parent retains filtering, keyboard highlight, selection dispatch and state ownership.
- Added stable browse filter search, selection and removal action selectors while retaining the existing combobox and listbox hooks.
- Reformatted Hanzi Writing controls into readable multiline Yew markup. Existing accessibility labels, actions and disabled conditions remain unchanged.
- Validation is static only: ZIP integrity and focused source assertions. Cargo, Rustfmt, Clippy, WASM and browser E2E checks were not run in this environment.
- This is an R707 WIP checkpoint, not an accepted major release.

## R707 WIP: Hanzi Writing and Word Spotlight presentation refactor (2026-11-29)

Archive: `zipeek-R707-WIP-hanzi-writing-word-spotlight-refactor-20261129-155628.zip`. This is a WIP checkpoint, not an accepted major release.

- Extracted the Hanzi Writing training status into a typed presentation component without moving stroke progress, persistence, canvas handling or workflow transitions. Added explicit page, training-status and writing-controls E2E component/state selectors while preserving the existing `data-hanzi-*` attributes.
- Extracted Word Spotlight loading and error presentation into a typed component, added `loading` / `error` / `ready` root states and a stable random-refresh action selector.
- Reformatted Word Spotlight meaning navigation for readability, added component and action selectors, and preserved the previous meaning selectors and disabled-button semantics.
- No dependency changes, migrations or deliberate gameplay changes.
- Validation: static source assertions, archive integrity and overlay byte checks. Rustfmt, Cargo, WASM, Clippy and browser E2E checks not run because Rust tooling is unavailable here.

- R706 WIP (unverified): Extracted thin standalone AudioWorklet processor, replaced reflective audio-node/MessagePort control with typed web-sys, and added Rust-owned capture graph teardown.
- R706 WIP: Replaced exercise-specific continuation boolean properties and DOM attributes with a typed exercise identifier and a shared `data-exercise-kind` selector; updated E2E selectors. Unverified.
## R706 WIP - Diagnostic simulator and recording preference boundary (unverified)

- Split database diagnostics into a module with a dedicated persistence-simulator component and reducer state.
- Replaced simulator wall-clock elapsed calculations with `PerformanceClock::now_ms()` and ignored completion callbacks after an effect is cleaned up.
- Added recording preference read/write operations to `PreferencesService` and migrated recording settings, AppShell and onboarding to the injected capability. Lower-level session persistence still retains its existing storage contract.
- No schema, saved settings keys or dependencies changed. Cargo, Rustfmt, Clippy and browser tests were not run for this handoff.

## R706 WIP: Owned speech lifecycle and preferences

R706 WIP: SpeechService now owns browser synthesis, request/cooldown state, utterance callbacks and monotonic retry scheduling. Speech requests return typed SpeechError; Mandarin playback uses SpeechService::speak_mandarin(). Matching autoplay read/write operations live on PreferencesService. No new dependencies or storage format changes. Build and browser checks not run.

R706 WIP (2026-11-29): Introduced a shared cancellable StageAnimator for app-stage, database-ready, and practice exercise transitions. Animato now advances using requestAnimationFrame, reduced-motion checks use typed match_media, and CSS custom properties isolate styling. Behavior and browser build remain unverified.

R706 WIP (2026-11-29): Added typed AppearanceSettings to PreferencesService and an AppearanceManager for initial DOM attribute and background application. Character Settings now reads validated font and size from the same snapshot. Existing persisted JSON keys remain unchanged; compilation and browser behavior unverified.

R706 WIP (2026-11-29): Refactored image-server settings to a reducer and moved image endpoint preference methods into PreferencesService. The HSK preference selector now uses named standard options and extracted buttons, with readable multiline Yew markup. This handoff has not been compiled or tested.

R706 WIP (2026-11-29): Refactored Profile tabs into one typed tab-button component, added data-tab and accessible tab/panel navigation semantics, and reformatted modified Yew markup with attributes on separate lines.

R706 WIP: Theme palette preview colours now live in scoped CSS. A shared PalettePreview component renders compact Settings swatches and detailed Themes previews using data-palette. Removed Preset::colors and inline colour styles; all six presets and persisted selection keys remain unchanged. Cargo, Rustfmt, Clippy and browser verification not run at user request.

R706 WIP: Practice profiles use an injected store; OPFS operations use an owned browser adapter with structured not-found detection; infrastructure hooks consolidated. Unverified.

R706 WIP: PreferencesService now owns a single owned PreferencesStore (rather than holding Storage and rebuilding the store per operation); migrated direct routed UI consumers to the shared preference capability. Build not run.

### R706 WIP — Performance clock capability

- Encapsulated the browser `Performance` handle in `PerformanceClock` and exposed `use_performance_clock()` for component-owned monotonic timing.
- Migrated CharacterBuilder click suppression and pointer-drop handling, application-stage entrances, and practice transition tweens to the typed clock capability without changing their durations.
- Preserved `AppEnvironment` as the sole owner of browser clock acquisition and retained the existing unavailable-API error behavior.
- Source is unverified pending the user's local build.

## R706 WIP: required router navigator (2026-11-29)

- Added `use_required_navigator()` to express the BrowserRouter provider invariant in routed Yew components.
- Migrated Word Set Panel, Settings, and Practice Setup to this hook, eliminating silent navigator-absence branches while retaining optional user selections and route-query error logs.
- No changes intended to navigation destinations, query encoding, dependencies, or storage formats.
- At the user's request, Cargo, Rustfmt, Clippy, tests, and browser verification were not run for this handoff.

## R706 WIP: typed Yew composition and module imports (2026-11-29)

- Replaced positional `navigation::view(...)` markup in Settings with `SettingsNavigation` and named, typed Yew props (`active_tab`, `on_select`, `is_desktop`), retaining existing section validation, routing, and DOM hooks.
- Replaced `super::...` and `crate::...` component paths embedded in Practice, Pinyin Courses, and Not Found `html!` trees with explicit imports.
- Imported `AssessmentEvent` explicitly in the pedagogy knowledge model rather than using a parent-qualified type in the public state structure.
- Kept purely functional, non-component helpers and existing UI behavior unchanged. Cargo, formatting, linting and UI tests were not run, as requested for WIP handoffs.

## R706 WIP: browser capabilities, query hook, and typed recognition theme observer (2026-11-29)

- Added `WordSetsStore` to own browser-local saved Word Set persistence operations; the reducer and provider use the capability instead of passing `web_sys::Storage` into their state transitions.
- Added `PreferencesService` to `AppEnvironment`; practice setup initializes from typed HSK preferences rather than accepting browser storage as a reducer input.
- Added `use_query_params()` to centralize repeated Yew router HashMap query parsing in practice, games, translation, browsing and settings pages. Pages requiring a typed route query retain their existing parsing.
- Replaced Recognition Workspace inline JavaScript MutationObserver bridge with typed `web_sys::MutationObserver`, `MutationObserverInit`, and `MediaQueryList` event subscriptions. Reused `BrowserDocument::root()` and disconnected the observer and media query listener at workspace teardown.
- Reused `BrowserDocument` root in theme transition triggers. Enabled the existing web-sys dependency's browser API features without changing dependency versions or persisted storage formats.
- No Cargo build, formatting, linting, WASM check, or browser interaction tests were run for this batch at user request. Native build success from the previous user's log does not validate these changes.

## R706 WIP: ready-learning-query refactor (2026-11-29)

- Moved mini-game vocabulary, Icon Pairs, Crossword, and Write Hanzi word retrieval behind injected `WordQueryService`, adding `crossword_for_filters`, `write_hanzi_search`, and `by_id` capabilities.
- Removed duplicate readiness handling in these page flows and normalized direct references to the statistics test source.
- No new dependencies or persisted-data changes.
- Cargo, formatting, linting, tests, and archive validation were not run at the user's request; this is unverified source pending the local build.

## R706 WIP: Ready-only word query consumers (2026-11-29)

Expanded the existing `WordQueryService` with typed word-by-ID and Character Hunt filter queries. Cloud Match, Character Hunt (including resumable practice) and saved Word Sets now depend on the capability provided by `DatabaseBoundary`, instead of fetching the dictionary handle and repeating readiness guards. Also replaced remaining triple-parent statistics fixture paths in three unit-test modules with explicit imports. No dependencies or persisted data formats changed. This handoff was packaged without Cargo, formatting, lint, test or browser validation at the user's request.

- R706 WIP: browser speech event handlers now use typed `web-sys` callbacks for WebSocket, MediaRecorder and audio playback; connection establishment has cancellation-safe event cleanup. Replaced selected triple-parent imports in practice and statistics modules. Not yet compiled or browser-tested.
## R706 WIP: Monotonic browser timing and CharacterBank tile composition (2026-11-29)

- Enabled the existing `web-sys` `Performance` feature for `zipeek-web` and acquired its typed browser clock once in `AppEnvironment`.
- Replaced CharacterBuilder drag/click suppression deadlines based on wall-clock `js_sys::Date::now()` with a named `ClickSuppression` type driven by `Performance.now()`. Reset suppression on exercise reset.
- Switched app-stage and practice-exercise Animato transition deltas to the same injected monotonic clock.
- Extracted each CharacterBank tile's pointer, click and HTML drag handlers into `CharacterBankTile`, leaving the bank component to prepare child props and render children.
- No storage or application protocol changes. `Performance` is an additional feature of an already-present dependency; no dependency versions changed.
- Build, formatting, Clippy, tests and browser checks were not run. Local WASM/Tauri compilation and drag, transitions and reduced-motion interaction checks remain outstanding.

## R706 WIP: dictionary capability and listening practice composition

- Fixed duplicate `fs` import in the CLI and unused archive time imports reported by the user build.
- Added `WordQueryService`, created under the database-ready boundary, with a focused Yew hook.
- Migrated Listening Choice, vocabulary exercises, and Picture Vocabulary to the injected word-query capability.
- Split Listening Choice into a typed reducer, question component, and answer-choice component.
- Kept `js_sys::Date::now()` drag-suppression timings unchanged; elapsed-time interactions should use a monotonic clock rather than calendar timestamps during a dedicated drag-lifecycle refactor.
- Rust/WASM compilation and runtime tests have not been executed in this environment.

## R706 WIP — App stage and theme transitions (2026-11-29)

- Added reusable Animato stage transitions for landing/onboarding and the database-ready handoff.
- Added a first-dashboard entrance when onboarding is completed; no transition on ordinary startup for existing users.
- Added scoped CSS color interpolation for explicit theme and appearance-preset changes, with reduced-motion handling.
- Changes are uncompiled and require browser acceptance for keyboard focus, route changes and theme behavior.

## R706 WIP - Explicit imports and AI service cleanup (2026-11-29)

- Normalized additional explicit imports in selected AI, CLI, E2E and data-generator modules while preserving intentional qualification.
- Removed redundant JSON serialization/deserialization of native AI message arrays in the completion adapter.
- Isolated scene provider-error classification into a named pure helper without changing its categories.
- No dependency, schema, endpoint, persistence or UI contract changes intended.
- As requested, formatting, compilation, tests, linting and archive-validation checks were not performed. Run local Cargo build and provide `build.log` for compiler-driven follow-up.

## R706 WIP - Targeted explicit imports (2026-11-29)

- Normalized 54 repeated, unambiguous type/constant paths into explicit module-level imports across 50 Rust files, with approximately 140 references shortened.
- Left ambiguous identifiers, enum variants, qualified namespaces, existing imports, and ordinary one-off references unchanged.
- No intended application behavior, dependencies, database formats, or project asset changes.
- Validation performed: static replacement/collision screening and full ZIP CRC/inventory verification. Rust formatting, compilation, WASM verification, and Clippy were not run in this environment.

## R706 WIP - Typed speech notifications, CharacterBuilder slots, and monitoring scheduler (2026-11-28)

- Replaced speech status `window.dispatch_event` calls and raw toast DOM listeners with a typed `SpeechNotification` subscription owned by `AppNotifications`. Speech services receive the channel through `AppEnvironment`; toast subscriptions are released on hook cleanup.
- Extracted individual interactive `CharacterSlot` component from `SelectedCharacters`. The parent prepares slot values and owns reducer dispatch, click suppression, and tile-placement validation. Slot buttons retain keyboard, touch, HTML drag/drop and accessibility attributes.
- Encapsulated service-monitor polling ticks and backoff counters in `ProbeSchedule` without changing the existing probe schedule or cancellation behavior.
- Added a unit test checking typed speech notification delivery and unsubscription.
- Verification: static source inspection and ZIP integrity only. Cargo formatting, WASM compilation, unit tests, and browser interaction testing were not available in this environment.

## R706 explicit imports continuation (2026-11-28)

Converted additional repeated, unambiguous fully qualified type and constant paths to module-level imports across 10 Rust files. Qualified standard-library operations, ambiguous names, and low-value one-off paths were retained. ZIP source checks passed; Rust formatting, compilation, tests, and Clippy were not run in this environment.

## R706 WIP explicit imports follow-up (2026-11-28)

Continued the qualified-path cleanup using explicit module-level imports in targeted Rust modules. The change is intentionally restricted to unambiguous symbols, including web hooks, E2E script constants, and service/domain identifiers. No runtime behavior, public contracts, dependencies, or storage formats were intentionally changed. ZIP structure and unchanged-entry integrity checked; Cargo formatting, compilation, and Clippy remain unverified in this environment.

## R706 WIP: Practice Session Store ownership and inventory subscriptions (2026-11-28)

- Construct `PracticeSessionStore` once in `AppEnvironment` with its local storage and application session notification channel. A focused `use_practice_session_store` hook retrieves the injected capability; non-Yew launch and history functions receive it explicitly.
- Replace repeated constructor calls in Practice Setup, local Practice session lifecycle, and the recovery reminder. Add `use_practice_session_inventory` to subscribe to in-app session changes and cross-tab browser storage changes, release listeners on unmount, and memoize inventory decoding between notifications.
- Derive the reminder's recoverable/warning presentation from the shared inventory result rather than maintaining a separate reducer snapshot. Session creation, revision checks, storage keys, and persistence behavior are unchanged.
- Added a focused reminder inventory test. Existing notification subscription tests remain. Rust formatting, locked WASM compilation, E2E and browser recovery checks were unavailable in this environment. This is an unverified source candidate.

# R706 WIP: Remaining Yew state and lifecycle composition (2026-11-28)

- IconPairs setup now uses one reducer for vocabulary source, HSK standard, and level, so standard changes reset level atomically. Existing board generation and stale-load guards are preserved.
- SessionReminder uses a typed recovery-inventory reducer to keep recovered sessions, corruption warnings, and invalid record counts consistent.
- LocalPracticeSessionPage uses one retry reducer for history and session restoration revisions.
- CloudMatch timer, feedback expiration, and visibility listeners are owned by a dedicated Yew lifecycle hook; gameplay remains in the existing CloudSession reducer.
- DatabaseDiagnostics stores storage statistics and version tags as one metadata snapshot, avoiding partially updated pairs.
- WritingWorkspace uses a named WritingTarget and a single character lookup instead of an anonymous tuple and repeated parsing.
- Added focused state transition tests for IconPairs, SessionReminder, and retry revision ownership.
- No dependency, schema, seed algorithm, or intended visual design changes. Source validation and archive integrity only; Rust formatting, wasm32 compilation and browser tests were not available here.

# R706 WIP: First-batch Yew component composition (2026-11-28)

- Extracted Practice Setup local speech readiness into an isolated hook preserving the existing retry and stale-request behavior.
- Extracted SpeechSettings stateful speech test lifecycle into a controller; view presentation remains in the existing component.
- Extracted Record reference-audio and reading preparation into a dedicated hook, preserving the shared recording-audio resource owner and cancellation guards.
- Extracted the CharacterBuilder tile bank into a presentational component with typed action callbacks, and replaced anonymous drag state with a named type and movement test.
- No dependency, schema, navigation or visual design changes intended. The other six Yew audit targets are unchanged.
- Verification: source-level consistency checks and ZIP integrity only. Rust formatting, compilation, unit tests and browser interaction tests were not run. This is an unverified WIP source candidate.

## R706 WIP: personal storage session completion and Yew audit

- Centralized personal DuckDB session completion in `finish_session`, including explicit close on failed operations and warning logs when both operation and cleanup fail.
- Updated learning history, recognition history and persistence simulator to use the shared completion path.
- Added tests for operation-versus-close error precedence.
- Recorded ten source-reviewed Yew state/composition candidates in `docs/architecture/yew-state-composition-audit.md`. No Yew components have been changed in this handoff.
- Verification: source inspection and ZIP integrity only; Rust formatting, compilation, WASM/browser database tests and component UI tests were not run.

# R706 WIP: Typed recognition history and persistence simulation

- `PersonalRecognitionHistory` and `PersonalPersistenceSimulator` now own an injected browser `Document` and use instance methods.
- Reused `HistoryLock::run` for exclusive OPFS access, retaining typed Rust results and `DbError` without JavaScript serialization round-trips.
- Migrated database diagnostics callers to construct the simulator explicitly.
- Preserved existing recognition evidence validation, transaction/rollback, persisted checkpoint verification, SQL, and OPFS database path.
- No dependency or persisted-data format changes.

## Verification

Static source and archive integrity checks only. Rust formatting, locked tests, wasm32 build, browser OPFS and cross-tab Web Locks contention not run in this environment.

Recommended commands: `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-db`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`. Browser acceptance must include duplicate recognition attempts, conflict detection, simulator checkpoint cycles/reload and lock contention.

# R706 WIP: Browser learning-history architecture refactor

- `PersonalLearningHistory` now owns its browser `Document` and a typed history lock.
- `HistoryLock::run` owns Web Locks/Promise interop and retains typed Rust results without serializing them through `JsValue`; failures preserve `DbError`.
- Introduced validated `HistoryRows` newtype, with explicit conversion back to the existing frontend contract.
- Centralized DuckDB session initialization and table/row access helpers.
- Extracted formatted SQL statements into `personal_history/queries.rs`, preserving table names, prepared statements and limits.
- Borrowed DuckDB connections rather than cloning underlying JavaScript handles.
- Added narrow Rust tests for row validation and newtype iteration.
- Existing recognition history and persistence simulator still use the shared raw Web Locks interface; those separate services were not migrated.

## Verification

Static source and archive integrity checks only. Rust compiler, rustfmt, WASM tests, browser Web Locks and DuckDB operations not run in this environment.

Recommended local checks: `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-db`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`. Verify commit, duplicate commit, reload, count, summary, rows, erase and cross-tab lock contention in browser.

## R706 WIP: shared browser personal-storage infrastructure (2026-11-28)

- Unified DuckDB/Arrow bootstrap, OPFS database location, and verified reopen connection through a browser-only `PersonalDatabase` adapter.
- Reused a typed transaction runner for recognition evidence and persistence simulation, retaining rollback failure detail and explicit checkpoint/readback.
- Centralized recognition and simulator SQL in domain-specific `queries.rs` modules.
- Retained Web Locks serialization, typed personal-data services, current SQL semantics, and existing local data layout.
- Static source and ZIP checks completed; Rust/WASM compilation, browser persistence, transaction rollback, and cross-tab tests remain unverified in this environment.

## R706 WIP: explicit imports cleanup (2026-11-28)

Reviewed fully qualified Rust type paths across the workspace and replaced unambiguous in-body paths with explicit `use` imports in 69 files. Intentionally retained qualified paths where names conflict, the path documents a namespace boundary, or substitutions could alter method or trait resolution. This is a source-level cleanup only; Cargo/rustfmt and tests were unavailable in the packaging environment.

- R706 ready-query continuation: migrated Word Spotlight, Browse meanings and relations, vocabulary courses, Hanzi recognition, Character Hunt fallback, sentence verification and translation practice vocabulary into injected WordQueryService; no new dependencies or database changes. Native compilation and WASM checks not run for this handoff.

- Explicit import follow-up: simplified deep module traversals in statistics explorer, grammar, history, simulator, practice page and registry, courses, and E2E server harness.

- R706 WIP: Centralized browser cross-tab storage events with typed domain notifications (preferences/navigation/recording, saved Word Sets and practice sessions); switched drawer navigation updates to in-process notifications, and extracted an owned global browser error monitor. Unverified pending local build.

R706 WIP: PalettePreview presentation styles migrated from custom CSS selectors to Tailwind v4 utility classes. palette_preview.css now defines only the six scoped theme preview variable sets. No dependency or persisted theme changes. Build and browser checks not run.

- R706 WIP: Migrated remaining ready-only dictionary consumers to typed word and debug query services, and extracted SQL Terminal state into a module.
- R706 WIP: OPFS root inspection now reuses the owned personal-data OPFS adapter, avoiding duplicated reflection in the debug UI.

R706 WIP: SQL Terminal source now resides at pages/system/debug/sql_terminal/mod.rs with its existing state and results submodules. Theme-transition lifecycle is encapsulated by ThemeTransitionTimer, which owns the document root and resettable timeout and cleans up on drop. Theme and Appearance providers use its begin() method. Formatting, Cargo, lint and browser tests were not run at user request.

R706 WIP: Constructed `AppearanceManager` once in `AppEnvironment` and injected it into the theme/appearance provider tree. Removed repeated `AppearanceManager::new()` calls from startup and provider effects. Existing appearance settings, persisted storage, and transition-timer ownership remain unchanged. Compilation and browser checks not run.

- R706 pedagogy: split recognition into model/evidence/projection modules; move vocabulary regions and grammar course/check content to JSON authored assets, with checked-in generated Rust tables preserving static APIs and offline behavior. Regenerate using `python scripts/generate_pedagogy_curriculum.py`. Characters/Radicals course tracks remain a separate feature task; no new dependencies. Compilation/browser verification pending.

- R706 WIP: Refactored Practice Setup saved-profile editing into a reducer and split Summary into typed Launch, Review, Mode, and Profile components without introducing a global context.

R707 WIP: Crossword Pinyin shortcuts now use a shared keyboard guard, typed shortcut parsing, and a synchronized query reference to avoid stale keypress captures. Matching Hanzi tiles are a typed PinyinMatches component with stable E2E selectors. Native/WASM and browser checks remain pending for this checkpoint.

## R708 WIP: Practice Setup readiness and recovery (2026-11-29)

- Extracted a typed PracticeSessionProgress component for completed, endless and bounded recovery progress without moving session lifecycle or persistence ownership.
- Added stable lifecycle and recovery-action selectors while retaining the existing recovery component root.
- Centralized start-gate text precedence in a pure speech-readiness helper with focused unit tests.
- No dependencies or data schemas changed. This is a WIP; native compilation, formatting, WASM compilation and browser E2E have not been run for these changes.

### R708 WIP - Explicit qualified path normalization

- Replaced repeated application, standard library, and browser API qualifiers with module-level explicit imports across the workspace, including the requested sentence transformation, structured schema, assessment capability, error type, collection, date, and asynchronous call paths.
- Preserved `serde_json` namespace-oriented APIs and the existing explicit `selected_hsk` re-export.
- `zipeek_db::wasm::DbError` is imported as `WasmDbError` where a local `DbError` already exists; the structured-schema `matching` function uses `matching_schema` to avoid a same-name namespace collision.
- This is a source-only WIP checkpoint; compilation, formatting, and browser E2E verification are required.


## R708 WIP: explicit imports for Yew and course workflows

This checkpoint shortens repeated qualified paths for course progress, environment access, word-set lookup, browser form elements, callback ownership, timeout creation and URI encoding. It does not change dependencies or intended UI behavior. Rustfmt, native tests, WASM build and browser E2E are not verified for this checkpoint.


## R708 WIP: extended explicit-import cleanup (2026-11-29)

- Shortened 271 fully qualified expression occurrences across 98 Rust files, concentrating on process identifiers, temporary directories, standard collections and paths, web-sys DOM types and small standard-library functions.
- Imports are placed in the owning module or in `mod tests` when required exclusively by tests. Target-specific imports remain conditionally compiled.
- Kept qualified namespace-oriented API calls, including the approved serde_json exceptions; added no dependencies and intentionally changed no behavior.
- Static duplicate-import inspection and archive consistency checks only. Cargo, Rustfmt, Clippy, WASM and browser E2E were not run in this packaging environment.

## R708 WIP: standard-library explicit-import continuation (20261129-170205 UTC)

- Normalized unambiguous filesystem, environment, time, path, I/O error-kind and collection imports in 71 Rust files.
- Avoided import-name collisions and preserved remaining qualified references where the short name was already owned by a different symbol.
- No dependency changes or intentional behavior changes. Rustfmt, native/WASM compilation and browser E2E remain unverified in this delivery environment.

## R709 WIP targeted import coverage (20261129-172831 UTC)

- Shortened 177 implementation-path occurrences across 73 Rust files, retaining intentional qualified error and I/O namespaces.
- Corrected nested module and test-scoped imports and retained the prior source/asset layout.
- No dependencies or behavior changes intended. Rustfmt, native/WASM compilation, Clippy, and browser E2E remain unverified.

## R711 WIP - Lexical knowledge schema foundation

Added schema-only tables for source provenance, radicals/forms, character component relationships, character stroke references, expressions and examples; documented input-contract and licensing decisions. No new input sources, generated DuckDB artifacts, or runtime consumers are changed. Schema execution and browser verification have not run.
