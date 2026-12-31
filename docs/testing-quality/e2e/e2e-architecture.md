# E2E architecture and evidence contract

## Source ownership

Android uses the [Appium device harness](android-e2e.md) and the existing development APK. Shared navigation/search helpers use a focused DOM operation boundary; native contexts and lifecycle stay in the Android harness. Browser and desktop clients retain Thirtyfour.

Keep frontend behavioral tests in this crate. Put substantial WebDriver script bodies in domain-specific files under `fixtures/browser_probes/`; Rust may use named `include_str!` constants and short parameterized expressions, but must not duplicate long JavaScript bodies. The JavaScript fixture is the authoritative probe source. Organize permanent test targets, scenarios, fixture directories and test identifiers by functional domain and behavioral responsibility, not release numbers or temporary milestones. Prefer existing domain suites before adding another target. Release identifiers belong in release records and release-specific tooling.

## Goals

- One independent Chrome WebDriver session per scenario. The servers and deterministic AI fixture may be shared per suite, not the browser state.
- Capture and preserve a video and named screenshots for every scenario, including application initialization failures.
- Write all runs beneath the repository root `target/e2e`, not `crates/target/e2e`.
- Collect evidence before browser shutdown. Failure details must not be replaced by recorder or cleanup errors.
- Continue executing subsequent scenarios after an individual failure, then report aggregate suite failure.
- Keep existing `HarnessError`, `HarnessResult`, `Harness`, `ScenarioContext`, and Thirtyfour 0.38.1 with `cdp-events`.


## AI test dependency injection

The E2E harness owns an isolated loopback AI fixture HTTP server and selects deterministic success, failure, malformed, delayed, and streaming scenarios through its private `/__e2e/reset` control endpoint. Browser tests point the existing AI provider settings at the fixture URL. Server-contract tests can instead construct `AiServer` with `zipeek-e2e::fixture_backend::FixtureBackend`, which implements the production `zipeek-ai-core::GenerationBackend` trait entirely within the E2E crate. `zipeek-ai-server` no longer provides a public test backend or a Cargo feature for fixtures.

Do not inject `window.ai_service` into production pages. That would add another global runtime dependency, bypass the real transport and CORS boundary, and risk leaking a test-only hook into a hosted build. For fast UI-only tests, add narrow test adapters at the existing application capability boundary, not an untyped browser global. Keep E2E scenario control on loopback and never expose fixture controls on the real AI server.

## Sentence translation realtime coverage

The current wire format is binary Postcard. Realtime fixtures emit reasoning separately from answer content, and browser assertions verify binary messages and validated final answers. Tile helpers read visible words and stable occurrence IDs; deterministic tests supply their own fixture answer and never require `data-solution-order` or other hidden answer metadata. The opt-in live-model test submits visible tiles and verifies assessment transport and persistence without claiming a correct linguistic solution.

The HTTP translation suite uses the same current bilingual/pinyin response shape and saved `assessed` outcomes. It covers five HSK6 questions with an explicitly chosen direction, the three-question Endless preparation window, navigation/resumption, malformed generation, abandoned evaluation and responsive setup. Database readiness polling takes one DOM snapshot per poll so replacing a loading marker cannot invalidate a retained WebElement; ambiguous markers, initialization failures and the 45-second deadline still fail setup.

Set `ZIPEEK_E2E_OFFLINE=1` to use Thirtyfour's cached matching drivers without upstream version discovery. The normal managed-driver behavior remains the default. Chrome must be allowed to create its temporary profile and child processes; a sandbox tab crash is an infrastructure failure, not an exercise assertion.

Sentence translation also has a dedicated `translation_realtime` integration target. Each scenario starts the production `zipeek-ai-server::AiServer` on an ephemeral loopback port with a test-owned translation backend, configures the saved `local-gguf` model, and uses real browser WebSockets. A test-only constructor observer records socket URLs and supports disconnect injection without replacing socket behavior. Backend observations verify typed requests and cooperative cancellation. Both root and `/zipeek/` suites cover generation/evaluation, both directions, malformed generation, evaluation failure/retry, explicit cancellation, navigation and disconnect/retry. These deterministic assessments are transport fixtures, not language-quality evidence. Run `cargo test --release -p zipeek-e2e --test translation_realtime -- --test-threads=1 --nocapture`; retain actual execution results in task history. GGUF and Tauri WebView acceptance remain separate.

### Windows native test build

On the inspected Windows machine, Candle CUDA and llama.cpp needed matching static C runtime flags for the combined E2E executable. The verification run used command-scoped variables below, without changing manifests or dependency pins:

```powershell
$env:LLAMA_STATIC_CRT = '1'
$env:CFLAGS = '/MT'
$env:CXXFLAGS = '/MT'
$env:CMAKE_MSVC_RUNTIME_LIBRARY = 'MultiThreaded'
$env:CMAKE_C_FLAGS = '/MT'
$env:CMAKE_CXX_FLAGS = '/MT'
$env:CMAKE_C_FLAGS_RELEASE = '/O2 /DNDEBUG /MT'
$env:CMAKE_CXX_FLAGS_RELEASE = '/O2 /DNDEBUG /MT'
$env:ZIPEEK_E2E_OFFLINE = '1'
cargo test --release -p zipeek-e2e --lib --test translation_realtime --test translation_fixture -- --test-threads=1 --nocapture
```

Offline mode requires a cached matching driver. Chrome needs permission to create its temporary profile and child processes. If an older llama.cpp cache used a different C runtime, `cargo clean --release -p llama-cpp-sys-2` clears only its generated release build before rebuilding. This is a verified local build configuration, not a new project-wide runtime policy.

## Runtime flow

1. Start the test suite's HTTP and fixture servers and create `target/e2e/<suite>-<pid>-<timestamp>`.
2. For each scenario, start a fresh Chrome session and a unique artifact directory.
3. Connect a CDP event stream and start screencasting **before** initializing browser state, navigating to the application, or awaiting dictionary readiness.
4. Reset the fresh browser and initialize diagnostic instrumentation. Wait for one of the explicit database states. `failed` becomes a named initialization failure; absence of a terminal state is bounded by a 45-second deadline.
5. Capture a ready checkpoint, execute the scenario, then capture the final page and diagnostics, regardless of result. Scenario panics are reported without skipping teardown.
6. Stop screencast, drain frames, encode MP4 with FFmpeg when installed, then close that scenario's browser.
7. Write `scenario.json` with phase, result and evidence presence. Browser cleanup and strict recording errors receive their own failure phases. Run all remaining scenarios despite failures.
8. Write `suite.json` and `summary.txt` at the run root; fail the overall test target if any scenario failed. If server startup fails, still write a suite failure manifest.

CDP frame events must be acknowledged regardless of whether individual frames can be stored. The capture limits are for safety; the recorder must clearly signal incomplete capture if a limit is hit. Variable-duration frame timing is preferred. The recording is diagnostic evidence, not a guaranteed full-frame-rate video.

## Evidence layout

Each run is stored under the repository root `target/e2e` and has a `suite.json`, `summary.txt` and human-readable `review.md`. Each scenario has `scenario.json`, `agent-feedback.md`, a timeline of named checkpoints, and conditional browser, failure and video artifacts.

Chrome CDP JPEG frames stream directly to FFmpeg, rather than being retained as numbered image files. The recorder writes `video/recording.mp4` and `video/status.json`; FFprobe reports validation where available. See [video and feedback evidence](e2e-video-recording.md) for the exact current environment controls, file layout and limitations.

The scenario manifest explicitly distinguishes execution, assertions and recording. An otherwise successful test may still have incomplete video evidence. Strict evidence mode fails a passing scenario if the recorder or video validation fails; it never hides a prior application failure.

## Test tiers

| Tier | Dependency | When to run |
| --- | --- | --- |
| Rust unit and contract tests | None | Every code change |
| Browser fixture smoke | Local app, Chrome, bundled dictionary and deterministic AI fixture | Every release and CI |
| Full browser journey suite | Local app and deterministic fixture | Before acceptance |
| Live-model AI acceptance | Explicit local LM Studio endpoint and loaded model | Opt-in; report model/version |
| Fault injection | Local fixture with delayed/failing responses | CI and recovery changes |
| Visual evidence review | Video, checkpoint images and scenario metadata | After every failed run |

## Route and module regression coverage

The root route matrix executes registered routes in separate Core, Practice, and
other-feature Chrome scenarios, plus a redirect/404 scenario. The same matrix
also tests the GitHub Pages base path. The individual scenarios have separate
browser profiles and evidence, so a failure in Practice routes does not suppress
checks for Settings, Games, or the other groups. The pure Rust matrix tests
verify that every declared core route and the generic plugin wildcard are covered and that each route fixture is assigned to exactly one root scenario group. The plugin cases assert canonical and alias mode rendering, document title, drawer active state, compact padding, reload and back/forward history. The special-route scenario covers an unknown nested plugin path. Existing stroke database scenarios cover the writing query deep links.

The Pages suite registers all 21 existing scenarios directly with the harness.
`Harness::run` accumulates failures while isolating each browser session;
`Harness::finish` reports the aggregate outcome. Do not wrap calls in a
fail-fast result chain. Page-object helpers live in the E2E library
`src/page_objects/`, not under individual integration targets. The former Node source-contract checks have been retired. Verify explicit Rust
module references and shared page-object ownership by source inspection and
Cargo compilation; browser scenarios require separate execution.

## Stable DOM selector contract

Domain and workflow roots should expose an existing stable `data-*` marker. Add a
specific marker to a control only when an E2E journey must locate or assert it;
do not instrument decorative wrappers. Prefer stable domain IDs over user-visible
labels, CSS classes, or translated text. Keep domain values separate from action
names and observable state. Native accessibility roles, labels, `disabled`, and
`aria-pressed` remain the authoritative interaction/accessibility semantics.

- Expanded Grammar: `data-grammar-course-id`, `data-grammar-pattern-index`,
  `data-grammar-practice-phase` (`recall`/`recognition`), `data-grammar-reveal`,
  `data-grammar-choice` (index within the current authored question),
  `data-grammar-choice-state`, `data-grammar-practice-feedback` and
  `data-grammar-previous`/`data-grammar-continue`.
- Sentence Transformation: `data-item-id`, `data-transformation-method`,
  `data-transformation-status`, `data-transformation-bank-tile` (source-bank
  index), `data-transformation-selected-tile`, `data-transformation-tile-position`,
  `data-transformation-undo`/`data-transformation-reset`, and
  `data-transformation-feedback`. These indices are question-local, not stable
  syllabus identities.
- Transformation setup: `data-transformation-pattern-search`,
  `data-transformation-pattern-status` (`valid`/`unsupported`),
  `data-transformation-pattern-all`, `data-transformation-answer-mode`,
  and `data-transformation-answer-option`.
- Cloud Match: `data-cloud-match-setup`, `data-cloud-match-eligibility`,
  `data-cloud-match-start` and `data-cloud-match-start-state` with readiness
  values `loading`, `error`, `insufficient`, or `ready`.

These attributes are a public *test selector* contract, not an application state
transport. Do not read domain decisions back from DOM attributes, expose answers
through them, or use an E2E hook to imply a learning result is verified.

## Practice exercise viewport and service selectors

Practice setup uses `[data-practice-exercise-scroll]` as the one desktop vertical scroll owner when choosing or configuring exercise types. The wizard footer and Choose/Configure tabs remain above the list, outside its scrolling region. The enclosing `[data-component="main-content"]` does not scroll on desktop. Browser acceptance must assert that the list has overflow, can reach the last tile, and that the main scroll position remains zero. On mobile, keep natural page scrolling.

Exercise tiles expose `data-external-services` (`none`, `ai`, or `ai,image-generation`) and named `[data-exercise-service]` labels. These describe required external generation services, not their readiness or permission to send private data. The sentence-translation tile requires AI; picture vocabulary requires both AI and image generation. Do not mistake local browser speech/microphone features for external generation services.

## Coverage priorities

P0: initial database loading, explicit error state, retry, stale readiness, server exit and evidence of failures before scenario execution.

P0: deterministic Sentence Translation generated question, tile selection, check, navigation, reload, retry, invalid generation and absence of model configuration. Run the fixture path without access to external model accounts.

P0: session restoration and completion for Matching, Multiple Choice, Listening Choice and Character Hunt; input/keyboard equivalence and no false mastery publication.

P1: authenticated or private storage journeys with isolated browser profiles; OPFS failure and recovery; dictionary checksum/adapter error reporting.

P1: reduced motion, responsive widths, focus, semantics, keyboard navigation, and screen-reader labels across the Practice setup and game views.

P2: optional real AI model responses, image loading/approval and cross-platform Chrome/FFmpeg behavior.

## Acceptance gates

- The first failing database-initialization scenario produces `scenario.json`, `failure.txt`, screenshot when possible, and video or an explicit recording failure record.
- The following scenario still runs with a fresh profile and its own evidence directory.
- A deterministic AI fixture journey appears as a registered browser test, not merely an unused function. Run it with `cargo test -p zipeek-e2e --test smoke deterministic_ai_practice -- --nocapture --test-threads=1`.
- An ordinary multi-scenario run produces separate recordings for each scenario, plus a suite-level summary.
- Artifact locations resolve under the repository root `target/e2e` on Windows and Linux.
- The default upload bundle includes MP4 when available and falls back to raw JPEG frames when encoding was unavailable. Raw AI requests remain opt-in; manually inspect screenshots, videos and text before sharing.
- `cargo check -p zipeek-e2e --tests` and actual Chrome/FFmpeg runs pass before labeling the release verified.

## Limitations

The source-level improvements do not establish a successful Chrome/CDP/FFmpeg execution until the local environment runs them. The current frame recorder may reach its size/frame limits in long scenarios; incomplete video should be explicitly reported and the final failure screenshot retained. A CDP stream can omit unchanged frames, so frame timing is not equivalent to screen capture at fixed FPS.

## Scenario quality and review

- Treat E2E tests as production code. Use small domain-focused scenarios with observable acceptance assertions, intentional setup and independent browser state. Avoid giant catch-all tests or repeated raw selector chains.
- Reuse existing typed harness APIs, stable semantic selectors or minimal `data-testid` hooks. Do not expose private answer keys or serialized internal round state in the DOM solely for tests.
- Prefer explicit bounded waits on observable conditions to arbitrary sleeps; ensure independent fixtures and cleanup. Isolate any necessary injected JavaScript behind short typed helpers and validate dynamic script inputs.
- Verify success, failure, keyboard, focus, navigation and responsive cases when relevant. Keep screenshots, videos and diagnostics, but do not equate their creation with visual review.
- Report exact suites, environment, artifacts, failures, skipped checks and pre-existing failures. Do not weaken meaningful assertions to obtain a passing result.

## exercise-type and Pinyin course scenarios

`cargo make e2e-exercise-types-and-courses` runs the focused exercise and
course suites. `exercise_type_journeys.rs` checks that the registered
Practice exercise definitions are selectable in Advanced mode and have an
accessible, individually selectable configuration tab. It also verifies the
exact ten-exercise Quick subset and runs isolated authored interactions for
Fill in the Blank, Audio Dictation, Sentence Builder, Sentence Transformation,
and Spot the Mistake. These journeys assert input gates, answer feedback and
selection recovery; they do not constitute verified mastery evidence or
full writing-stroke/microphone acceptance. Other established exercise targets
continue to cover Matching, Multiple Choice, Character Hunt, Type Pinyin,
Character Builder, Word Mosaics, Speaking, Picture Vocabulary, and translation.

`course_interactions.rs` validates the six Pinyin lesson identities, links,
sequential completion and persisted overview state. Grammar courses retain
their assessment, guided-tile, incorrect-answer and review assertions.
The Chrome suites remain pending execution until the supported toolchain and
browser fixtures are available.

## deterministic game completion and authored feedback

`cargo make e2e-ai-games-and-exercise-completion` runs the fixture-backed
`ai_game_journeys.rs` and expanded `exercise_type_journeys.rs` suites. The
shared Rust fixture recognizes the actual Sentence Relay and Dialogue Quest
completion prompts and returns four stable, validated game rounds. The browser
journeys test wrong-answer feedback, corrected answers, all four completions,
restart, and a visible server failure. AI requests remain bound to the local
loopback fixture and contain no real learner records.

Authored Practice checks now include traditional-character cloze answers,
incorrect-answer feedback and continuation, a full silent-TTS dictation
playback/check/continue flow, tile reconstruction and review for Sentence
Builder and Sentence Transformation, and detection-versus-repair feedback
for Spot the Mistake. These tests do not grant mastery or claim coverage of
Hanzi stroke tracing, physical microphones, or real AI inference.

All these tests are source-authored pending an actual locked Rust build and
Chrome execution; fixture unit checks do not replace browser acceptance.

## authored Practice session completion

`cargo make e2e-authored-session-completion` runs five isolated end-to-end journeys through the saved UUID Practice session lifecycle for Fill in the Blank, Audio Dictation, Sentence Builder, Sentence Transformation and Spot the Mistake. The test checks the actual number of scheduled rounds, accepted answers for four formats, intentional rejected dictation input and the playback prerequisite on each round. It then validates the final local-session completion count, skipped count, completion percentage and learning-history notice. After the history operation removes the temporary session, reloading its URL must show `[data-component="practice-session-unavailable"]` with a `not-found` error state and provide navigation back to Practice setup. It must not resurrect finished steps. This differs deliberately from standalone legacy MCQ summary/restart behavior.

These journeys do not provide evidence for Mandarin microphone transcription accuracy, handwriting gesture matching or browser audio audibility. The existing speaking and writing suites cover those boundaries to the extent that test fixtures permit. Rust compilation and Chrome runs are required before these scenarios count as passing.

## Dictionary preflight and deep-link readiness
The E2E startup checks the installed `static/hanzi.manifest.json` and verifies that its single compressed DuckDB file exists with the declared positive byte size, before launching Trunk. Once Trunk completes, it checks the corresponding output file in `dist`. This is a fast presence/size gate, not a replacement for the separately maintained SHA-256 asset-integrity audit or browser dictionary initialization. Generated dictionary binaries remain excluded from source handoffs.

Registered deep links wait for their route-specific marker; unregistered deep links retain the app-shell readiness fallback. Full-screen sessions and lessons need not render a global app shell. The Time Weaver entry route initially presents its setup screen, while gameplay tests separately assert the game marker.


## Shared WebDriver driver and selector contract

Import `zipeek_e2e::page_objects::WebDriverActions` at the call site to use `driver.click(css).await?` or `driver.element(css).await?`. These convenience methods preserve ordinary Thirtyfour `WebDriverResult` errors and `single()` element lookup. Shared selectors are in `zipeek_e2e::page_objects::selectors::{practice,image_review}`. The recorder-button contract includes required dispatch metadata; Image Review uses stable `data-image-review` markers on container, status, error and approval elements. Confirm these source contracts against the current Rust source before modifying driver APIs. Historical R310 validation totals (842 source contracts, 729 passes, 113 previously failing, and four focused passes) are **not current test results**; see historical review.

## Native speech server integration

The native speech crate exports `server::SpeechServer`. An E2E caller binds `tokio::net::TcpListener` to `127.0.0.1:0`, then passes the owned listener and `Speech` configuration to `SpeechServer::start`. The server returns the assigned address and base URL. Use `shutdown().await` on successful completion; `Drop` aborts its task if a test unwinds or exits early. Graceful shutdown has a five-second bound and reports timeout as an error. The server rejects non-loopback listeners.

`crates/zipeek-e2e/tests/speech_server_lifecycle.rs` verifies live HTTP health/capabilities and listener release without Chrome or downloaded weights. This is an in-process lifecycle contract test, not an executable launch test or evidence of neural inference. The separate real-binary speech HTTP suite remains the process-boundary check. The API does not change the browser fixture's default speech mode.


## scenario and feature boundaries

Shared ScenarioCase and run_cases register repeatable root and Pages journeys. Narrative and vocabulary fixtures support story, reading, conversation and saved Word Set practice. Browser-only E2E disables local inference features on AI and image servers; native speech lifecycle tests require native-service-contracts. Use cargo make e2e-browser or cargo make e2e-native-contracts. These paths await local execution. Browse tests retain current dedicated entry routes and ten-entry pagination.

## Practice exchange frame regression

`cargo test -p zipeek-e2e --test practice_exchange_layout --locked -- --nocapture` uses the existing Thirtyfour suite on root and `/zipeek/` hosting. Chrome startup may require unsandboxed execution; `ZIPEEK_E2E_OFFLINE=1` uses a cached matching driver. Harness startup waits for dictionary readiness before asserting the operational speech fixture.

The MCQ and guided Type journeys complete vocabulary exercises and sample requestAnimationFrame throughout ordinary and delayed exchanges. A test-only worker wrapper holds a real vocabulary query for 30 sampled frames. JSON traces retain scrollHeight, clientHeight, scrollY, workspace and exercise rectangles, loading visibility, Animato phase/opacity/transform, and browser animation lifecycles. Assertions check every sampled frame for collapse, vertical movement and temporary document overflow, and check that delayed preparation retains the outgoing exercise. MCQ also exercises reduced motion and a short viewport with legitimate scrolling. Both journeys reload their session and compare the visible prompt or hint to confirm deterministic resumption. Entry and resumption traces check loading visibility and document overflow. A pending-query navigation case releases the held worker response after leaving Practice and verifies that the superseded completion cannot replace the setup route. Ancestor stage transforms are recorded alongside the exercise motion. Saved traces and actual execution results are required evidence; authored assertions alone are not browser acceptance.

## Saved-session Matching and Character Hunt regression checks

`tests/matching_geometry.rs` launches Matching through the current saved-session setup, with pinyin both enabled and disabled. Root and Pages builds exercise 1400, 768 and 390 CSS-pixel widths, then oversized Hanzi and a long wrapped meaning. The browser probe validates eight finite vertices, a nondegenerate bend on each edge, nonempty rendered text, equal row heights, content-edge containment and absence of horizontal overflow. It waits for stable measurements and loaded fonts within a bounded deadline rather than sleeping for an assumed animation duration. Rust decodes a typed settled/failure report; missing or malformed results cannot become a passing boolean. Each scenario owns fresh browser state and screenshot/video evidence.

`tests/exercise_interactions.rs` verifies Character Hunt meanings before discovery, concealed written answers, contiguous ordered hints, retention through partial selection and disclosure of exactly one found word with its meaning and audio affordance. Listening's empty-material case uses current Practice setup and verifies blocked session start instead of visiting the removed standalone Listening route. These are browser behavior checks, not tests of inferred learner misconceptions or calibrated acoustic assessment.

Execute targeted coverage with `cargo test --release -p zipeek-e2e --test matching_geometry --test exercise_interactions -- --test-threads=1 --nocapture`. Run website navigation separately with `--test route_matrix`, and inspect `--test visual_workflows` for Courses, Browse and Practice presentation. Run independent targets even if another suite fails, retaining all failures. Existing older Matching interaction/summary fixtures still reference retired standalone routes and need a separate saved-session port; the new geometry suite does not establish those interaction contracts.

The route matrix waits for each route marker to be displayed, retaining visibility assertions while allowing page-entry transitions to settle. Browse list readiness selects a displayed headword from the result collection rather than requiring a single result. The non-HSK deep-link scenario changes Chinese search queries on the mounted page, then verifies back/forward and reload. Failure diagnostics report visible alerts; hidden startup templates are excluded.

## Studio structured-query acceptance

`studio_search` runs at root and `/zipeek/`. It exercises keyboard/pointer field completion, disabled-history and invalid-query errors, ordinary-search recovery, and a real fixed Practice session with a deliberately incorrect typed word. After completion it queries the committed word, reloads, verifies exercise-filter isolation and selects the word for writing. Trailing-space edits and a quick query edit/undo must not strand results in loading state. Round interaction waits for the host transition region to be `ready`; visible controls can still be inert during exchange. Native repository tests cover recorded partially correct per-word mistakes, simulator exclusion, time/exercise filters and bounded keyset continuation; portable parser tests cover validation, Unicode/Pinyin and completion composition. These checks do not establish classified pedagogical diagnostics or replace the remaining legacy Matching interaction-suite port.

The static E2E server serves SVG as `image/svg+xml`, matching browser image requirements. Its root and Pages MIME checks distinguish fixture delivery failures from product asset failures.

Studio editor coverage also checks an initially closed popup, focus without opening, explicit field discovery including contains, keyboard completion, dismissal, mid-query completion preserving later filters, quoted phrase search, bounded wrapping at 390px, and full-height contained navigation at 1400px and 390px. Existing saved-mistake/reload/exercise-isolation checks remain. The new geometry probes read actual DOM rectangles; source-only assertions are not runtime acceptance.


## Pronunciation pipeline acceptance

`pronunciation_assessment`, enabled by the existing `native-service-contracts` E2E feature, runs root and `/zipeek/` journeys on the production-trusted loopback development origin at port 1420. That port must be free; the harness never stops a user's server. A named twelve-word set satisfies the actual ten-word admission rule and supplies single-character targets. Shared Word Set creation waits for enabled controls and verifies persistence through UI reload, rather than reading a retired localStorage store.

The fixture supplies a deterministic nonmusical signal through WebAudio; real MediaRecorder capture, track release, canonical decoding, Postcard transport and native comparison DSP run. A loopback proxy forwards opaque binary payloads to a real TLS SpeechServer with intentionally absent model paths and memory-only caching. Capability, recorded-reference and transcript fixtures are controlled. This proves neither real ASR inference nor phonetic/tone accuracy, human-microphone usability or calibration.

The journey covers comparison, mismatched recognized words without comparison, service and malformed-response failures, successful retry, silence abstention, explicit ungraded continuation, target-change report disposal and cancellation of a pending request on navigation. Even with automatic continuation enabled and zero delay, provisional feedback cannot auto-pass or create an assessed learning grade.

Studio coverage additionally checks sort completion/validation, explicit refresh and the existing cross-tab learning notification without a rebroadcast loop. A MutationObserver verifies that unchanged result nodes remain connected through refresh. The real 30-second background timer retires an aged saved learner mistake; reload confirms durable deletion and notification-driven removal. Native repository regressions separately check oldest-first batch/cadence behavior, dependent-row deletion, progress recomputation and rollback without schedule advancement. Larger cursor-boundary UI acceptance and packaged native cleanup/lifecycle acceptance remain distinct gates.
