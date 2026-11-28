## R706 WIP: Ten Yew component refactors (2026-11-28)

- Refactored Matching into a focused waveform renderer and guarded answer rotation for one-word rounds. Preserved theme colours and playback-position semantics.
- Centralized CharacterBuilder's selected-tile correctness invariant and added duplicate/incomplete-selection regression tests.
- Normalized microphone metering in SpeechSettings and tested amplitude bounds.
- Extracted the PracticeSetup initial-draft/preferences construction into one function.
- Centralized LocalPracticeSessionPage retry revision advancement and tested wrapping behavior.
- Consolidated BrowseSearchForm arrow-key wraparound with tests for empty result sets.
- Isolated GrammarExplorer suggestion visibility policy with loading and short-query tests.
- Removed duplicated TimeWeaverPage start/reset transitions through one session-start operation.
- Unified MarketSetup selected/unselected option styling, and extracted MarketBargainPage's bounded progress calculation with tests.
- Scope: ten named Yew components in nine Rust files; no new dependencies, data migrations, saved-data modifications, or asset modifications.
- Validation in this environment: source-level checks and ZIP verification only. Cargo, rustfmt, wasm32 compilation, Clippy and browser acceptance not available; this is an unverified WIP source candidate.

## R706 WIP: Matching Yew classes compilation repair (2026-11-28)

- Fixed three `classes!` uses in the matching exercise that passed whitespace-separated Tailwind classes as a single literal. Yew requires separate class arguments.
- Kept matched-tile behavior, waveform colouring and playback-driven progress unchanged.
- No dependencies, scoring, data formats or assets changed.
- Compiler failure was user-reported. Static inspection confirms the three invalid calls were corrected; Rust/WASM compilation and browser verification were not available in the packaging environment.

## R706 WIP: Practice layout and header screenshot polish (2026-11-28)

- Hide successful persistence confirmation on Practice results; leave pending/off/error and retry visible.
- Center the active Practice workspace vertically after its toolbar, allowing overflow to scroll.
- Give local quiz cards subtle theme-surface translucency without changing other exercise surfaces.
- Expand the unassessed header dragon across the desktop center slot.
- No persistence, scoring, dependencies or asset bytes were changed.
- Static checks only. Rust formatting, compilation and browser acceptance were not run. Confirm dragon shape at desktop and mobile widths, plus short-height layout.

## 2026-11-28 WIP: Matching tile and audio waveform presentation

- Matched tiles now settle to a muted neutral state instead of resembling active selections; answer and prompt positions remain fixed.
- Audio matching waveforms use the theme action colour and progress through the stored sample peaks as actual HTML audio playback advances. Replaying resets the fill; only the currently playing prompt advances.
- No dependencies, application data formats, scoring rules or third-party asset licences changed.
- Source review only in this environment; Rust toolchain, WASM compilation, browser interaction and audio service integration tests remain unverified.

## R706 WIP - Picture Vocabulary visual eligibility and multiline scenes (2026-11-28)

- The shared image-question generator now rejects raw dictionary idioms, abstract meanings, ambiguous verbs and internal states. Dictionary-backed inputs require nominal part-of-speech; the session and standalone entry points use the same candidate extractor.
- Visually confusable meanings and synonyms cannot appear together as correct answers and distractors. Invalid or insufficient visual pools fail before invoking either AI or the image service.
- The strict AI scene schema is now a bounded `scene_lines` array, with one spatially specific line per depicted concept. The image prompt keeps the scene's multiple lines and stays within the existing image server 500-character limit.
- Scene validation checks named concrete target coverage, negated targets and accidental distractor mentions. Invalid model output is classified by a typed error and content failures trigger at most three attempts with different deterministic vocabulary selections.
- The standalone Picture Vocabulary path now uses the same strict schema service as generated Practice sessions rather than an unconstrained completion stream.
- Browser DevTools logs eligibility counts and contract failure categories without exposing generated text by default. The opt-in JSON diagnostic switch remains available.
- Added model, protocol, server grammar, and dictionary eligibility regression tests. Rust/WASM and live GGUF/image quality verification remain pending.
- The image service does not yet perform independent image-content verification; text-contract validation alone cannot guarantee all depicted objects appear in rendered pixels, particularly when eight targets share one image.

## R706 - Debug Test Exercise integrated into Practice sessions (2026-11-28)

- Removed the standalone `/practice/test/:duration_ms` route, its independent Run button, and isolated selection logic.
- Registered `test-exercise` in the existing debug-only exercise definition catalog, scheduler, and resumable session registry.
- Test Exercise now uses the normal Practice Setup selection, Configure, Summary, Start, persisted session, and completion lifecycle.
- Its 500 to 60,000 ms duration is saved as typed `ExerciseConfiguration::TestExercise` and validated on restore.
- While active, the step renders the existing dictionary-backed waiting Character Hunt and advances through `ExerciseOutcome::Completed` without scoring.
- Test Exercise can coexist in a playlist with normal exercises. It is excluded from release builds.
- Tests cover shared-draft selection and scheduling.
- Windows Rust/WASM compilation and browser acceptance remain outstanding.

## R706 WIP - Practice Setup Test Exercise and waiting-hunt build fix

- Fixed invalid Yew markup in `loading_character_hunt/mod.rs`: the fallback paragraph now lives inside `html!`.
- Added a debug-only Test Exercise tile to the normal Practice Setup exercise chooser, with a Configure tab for simulated load duration (500 to 60000 ms).
- The configuration's Run test exercise action opens an isolated preview using the existing dictionary-backed waiting Character Hunt; the preview ends after the requested duration and never creates a saved or scored Practice session.
- Selection is kept out of the production `PracticeDraft` and is unavailable from release builds. Added reducer tests for debug selection and duration bounds.
- Kept all existing service implementations and unrelated sources unchanged.
- Source review and ZIP checks only; Rust and WASM compilation and browser tests were unavailable in this environment.

## 2026-11-28 R706 WIP: Managed native AI, image and speech services

- Aligned native AI, image and speech integration with the existing NativeDatabase pattern. Registered NativeAi, NativeImage and NativeSpeech in setup.rs and injected them into Tauri commands through State rather than implementing transport inside commands.
- Kept commands/ai.rs, commands/image.rs and commands/speech.rs as thin argument-forwarding adapters; all endpoint validation, HTTP exchange, response parsing, job polling and speech operation selection now live in services modules.
- Added typed native AI and speech errors. Preserved the existing string-valued Tauri IPC error contract for AI and speech while retaining the preexisting typed image error response. Retained strict endpoint restrictions, request limits and redacted AI rejection diagnostics.
- Replaced anonymous AI completion payload construction with a typed serializable ChatRequest. Added a typed speech operation selector with explicit request and response content types and bounded inputs.
- No dependencies, model files, database schemas, persisted data or frontend transport names changed. Regression tests were authored for serialization and speech operation contracts; Rust/Windows compilation and browser acceptance have not been run here.

## 2026-11-28 R706 WIP: Typed native image service and image API errors

- Moved Tauri image orchestration out of `commands/image.rs` into `zipeek-app/src/services/image/`, with separate HTTP client, generation workflow, typed image references and `ImageError` variants. The Tauri command now delegates and returns a validated persistent image ID instead of transferring full generated image bytes to the WebView.
- Moved the existing shared native HTTP implementation from the commands module into `services/native_http.rs`; AI, speech and image call sites share that existing transport without a new dependency.
- Introduced `zipeek-image-server::protocol` for typed image generation requests, health and job responses, and stable machine-readable image error codes. Server error responses retain their original `error` message and add `code`; the desktop client maps these codes into serializable typed errors for Tauri IPC.
- Browser image generation uses a serializable request struct instead of an inline JSON macro and maps server error codes to safe, actionable messages.
- Existing image generation remains 512 x 512, matching SDXL-supported request sizes. 300 x 300 is a display concern and was not enabled as a server inference size.
- Image job polling remains on the blocking worker used by the existing Tauri runtime. It does not block the WebView, but the 180-second polling worker should be reviewed if concurrent native image jobs become a requirement.
- Added regression tests for request/dimension validation, error-code serialization and mapping, Tauri error serialization, native request-path validation, image references and web request shape. These tests were authored but not run in the packaging environment.
- No dependency or persisted-session data changes. Windows native/WASM compilation, SDXL inference, desktop image refresh, and browser E2E acceptance remain outstanding.

## 2026-11-28 R706: Visible dictionary-backed waiting Character Hunt

- Fixed an empty Character Hunt panel during image-scene generation: the waiting-game reducer previously silently rejected selected vocabulary pools with fewer than two single-character words.
- Prefer the learner's selected vocabulary when it contains at least two usable characters; otherwise query the installed HSK 2.0 level-one dictionary pool for an independent waiting-game board. Do not hardcode Hanzi, pinyin or meanings and do not alter the scored exercise's vocabulary.
- Keep the loader visible while loading; display compact feedback if the dictionary cannot provide a board instead of silently omitting it. Emit browser console diagnostics for selected-pool size, fallback selection and dictionary failures.
- No dependency or persisted-data changes. Rust/WASM compilation and browser acceptance are outstanding.

## 2026-11-28 R706: AI scene HTTP error diagnosis correction

- Corrected the image-scene UI and browser DevTools classification: an HTTP 400/422 is not necessarily a JSON-schema rejection. The frontend now preserves the real request error, labels known schema failures explicitly, and distinguishes model mismatch from other invalid requests.
- The Tauri AI completion bridge now reads structured HTTP error responses and emits bounded, allowlisted diagnostic categories (`model_mismatch`, `schema_rejected`, `context_limit`, `invalid_messages`, `invalid_request`, `unknown_rejection`) rather than dropping response details or exposing raw provider text.
- Expanded server-side rejection logging with an unsupported-schema category, and corrected practice-session error copy to distinguish provider rejection from scene validation failure.
- Added regression tests for safe categorization and the rule that HTTP status alone never establishes a schema failure.
- Windows Rust/WASM compilation, GGUF inference, and browser acceptance remain pending. If the next failure reports `model_mismatch`, refresh the model selected in AI settings; if it reports `schema_rejected`, compare the configured provider with the local server's supported `image_scene` contract.

## 2026-11-28 - Word of the Day speech fallback correction

- Removed the permanent "Audio unavailable" status from the shared Listen button. The UI retains its existing accessible Listen action.
- Browser Mandarin playback now attempts a `zh-CN` speech synthesis utterance even when `getVoices()` has not returned a Chinese voice. An installed matching voice is selected when available.
- Browser speech error callbacks now notify after an actual playback failure, rather than reporting an empty voice inventory as a failure before attempting synthesis. Fallback success notification occurs only when the browser utterance starts.
- Preserve browser utterance and callback lifetimes for asynchronous speech events, release them on cancellation or the next request, and ignore events from superseded requests.
- The toast now describes a playback failure, not an unverified missing voice. No dependencies or storage formats changed.
- ZIP integrity/static review performed; Rust, WASM, and browser playback tests not run in this environment.

## R706 WIP: Browser DevTools AI scene diagnostics

Image scene failures now report validation categories, response shape, JSON syntax line/column, attempted generation number and response size directly in the browser console under `[ai.scene]`. Raw model output remains excluded by default. To inspect a *valid JSON object* returned on validation failure during a single debugging session, run `sessionStorage.setItem('zipeek.ai.scene.log_json', '1')` in the browser console before retrying. That opt-in can reveal selected vocabulary and should not be used when sharing logs. Disable it with `sessionStorage.removeItem('zipeek.ai.scene.log_json')`. Reasoning-prefixed, invalid JSON and oversized output are never printed verbatim. No dependency or persistence-format changes. Rust/WASM/browser tests not run in this environment.

## R706 WIP: waiting Character Hunt component and diagnostics (2026-11-28)

- Separate the Image Vocabulary waiting Character Hunt into an orchestration component, a typed reducer and board/tile components under `local_session/loading_character_hunt/`.
- Put dictionary loading, vocabulary request ownership, ready/error phases, round selection and feedback in `HuntState`. Remove the independent `loaded` state handle. Ignore responses associated with an earlier vocabulary selection.
- Continue using the session's dictionary-backed vocabulary, with no hardcoded character list, score, Skip or Refresh controls.
- Add structured AI scene diagnostics reporting response shape, JSON object key count, sentence field type, unexpected field presence and parser coordinates, without recording JSON values, private model reasoning or credentials.
- Add reducer tests for correct/incorrect choices, stale requests and insufficient vocabulary and diagnostics tests for secret-free JSON failure metadata.
- No dependency, persistence, or AI wire-format changes. Rust/WASM compile and browser acceptance not executed in this environment.

## R706 WIP: eighth ten Yew refactors and hook module layout (2026-11-28)

Changes relative to `zipeek-R706-WIP-seventh-ten-yew-lifecycle-20261128-140750.zip`:

- Replace `crates/zipeek-web/src/hooks.rs` with `crates/zipeek-web/src/hooks/mod.rs`, preserving hook names and module exports. No second root module entry was introduced.
- Fix Windows compiler E0614 in the Toast Provider expiry timer by using its already-owned `u64` identifier directly.
- Refactor ten previously untouched components: Learning Diagnostics (in-flight and unmount guards), Personal Data Deletion (prevent post-unmount UI mutations), Personal Learning History (guard overlapping erasures and teardown), Province Quest (ignore post-unmount map generation), Grammar Assessment (reset obsolete save errors on course switch/restart), Construction Assessment (key question state by region), Games Gallery (memoize static pagination), Speech Recognition Result (clear cached readings when transcript changes), Sentence Translator (latest-copy-result ownership), and Practice History Finalization (clear stale completion outcome when snapshot/retry changes).

No dependency, persistence, style, server, or exercise generation changes. Archive integrity is checked separately. Rustfmt, Rust compilation, WASM, Clippy and browser tests are not available here and remain pending. Run `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-web`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, and `cargo clippy --locked -p zipeek-web --all-targets -- -D warnings`. Browser-check diagnostics, deletion and route changes during async work, province quest navigation, changing grammar courses, text copy feedback and history finalization.

## R706 WIP: seventh Yew lifecycle and state refactor (2026-11-28)

Changes relative to `zipeek-R706-WIP-sixth-ten-yew-context-and-lifecycle-20261128-140427.zip`:

- Browse Meaning Panel and Browse Word Relations now tag loaded data with WordId and hide responses belonging to a previous word before effects run.
- Resumable Character Hunt tags candidate results with their source to avoid displaying a previous vocabulary pool while switching sources.
- Profile excluded-word suggestions now debounce typing for 220 ms and dispose of pending timers on query changes and unmount.
- Speech TTS and STT hooks share one capability/provider-selection implementation.
- Image readiness and statistics query retries use equality-aware state for unchanged values.
- Toast Provider uses a reducer for publish/dismiss/expire transitions so an old timer cannot dismiss a newer toast; adds a reducer regression test.
- Recorded Activity tags results with refresh attempts to avoid momentarily showing stale results after refresh.
- Reset Runner effect tracks confirmation and backend mode; Return to Settings is guarded against navigating while a reset is pending.

No dependencies, persisted representations, CSS classes, or GGUF/server behavior changed.

Verification: source and archive integrity checked. Rustfmt, Rust compilation, WASM, Clippy, and browser tests not run (Rust toolchain unavailable in this environment). Run `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-web`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, and `cargo clippy --locked -p zipeek-web --all-targets -- -D warnings`. Browser-check Browse word switching, Character Hunt source switching, excluded-word typing, toast succession, activity refresh and reset flow.

## R706 WIP: Sixth ten Yew context and lifecycle refactors (2026-11-28)

This source-only checkpoint follows `zipeek-R706-WIP-themes-and-context-hooks-20261128-135100.zip`.

Ten previously untouched components: OnboardingForm, HuntSummary, HuntProgress, HuntTile, VocabularyExplorer, HistoryExplorer, GrammarExplorer, StatsContent/StatsSection, SearchBar/Layout, and SentencePracticePage. Required Appearance and Hunt contexts use established hooks; Statistics query/data access uses new local hooks and avoids duplicate source-context reads; translation uses a required quiz-session hook; SearchBar cancels its pending debounce timer when the callback changes or on unmount, and optional search context no longer causes a delayed panic. Supporting changes are limited to the Statistics context and quiz-session provider modules. No dependencies, persistence changes, design changes, or changes to the GGUF service.

Verification: source-level checks and complete archive integrity only. Rust formatting, Cargo build/tests, WASM, Clippy, and browser tests are not run in this environment. Required commands: `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-web`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, `cargo clippy --locked -p zipeek-web --all-targets -- -D warnings`.

## R706 WIP | Browse controller and context hook | 2026-11-28

Source archive: `zipeek-R706-WIP-browse-controller-and-hook-20261128-135322.zip`.

Refactored Browse feature's raw `UseReducerHandle<BrowseState>` context into a `BrowseController(UseReducerHandle<BrowseState>)` tuple struct, with a typed `#[hook] use_browse()` accessor. Search submit, page navigation, filter clear, filter input, and reference navigation now use controller operations. `BrowseAction::SubmitSearch(SearchMode)` constructs a request inside the reducer from current state, avoiding stale snapshots and removing the unused Word Sets argument and the cross-component `search_form::submit_search` function. Reference navigation is now atomic, and query conversion helpers live with Browse state rather than filter presentation.

Added pure reducer tests for current-filter submission, page reset and retry, and atomic reference navigation. No new dependencies, persistence changes, or visual redesign. Source archive checks are complete; Rust/WASM/browser compilation and runtime checks were unavailable and remain pending.

Recommended checks: `cargo fmt --all -- --check`; `cargo test --locked -p zipeek-web`; `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`; `cargo clippy --locked -p zipeek-web --all-targets -- -D warnings`. Test debounced query changes, filter chips, previous/next/retry, reference links, and Word Set mutation while browsing.

## R706 WIP | Fifth batch of Yew lifecycle fixes and Speech Settings compilation | 2026-11-28

Unverified source checkpoint. Correct the E0382 moved `listening` state handle in Speech Settings by cloning it for the TTS callback. Target ten further previously untouched components: Cloud Match (reset superseded rounds when pool inputs change); Time Weaver (clear drag/audio state on restart); Practice Profiles (clear outdated notices/errors/delete confirmation on edits/loads); Docs loader (equality-aware load states); Personal Backup (invalidate pending restore operations on unmount); Statistics (ensure explicit retries refetch even when cached); Pinyin Lesson (equality-aware interaction state); App Shell (equality-aware recording/drawer state); Listening Choice (cancel obsolete speech on vocabulary, question and unmount transitions); Recording Controller (invalidate pending word loads on unmount).

No dependency, routing, persistence-format or inference changes. Rust, WASM and browser checks were not run in this environment. Verify `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-web`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, `cargo clippy --locked -p zipeek-web --all-targets -- -D warnings`, and the affected browser flows. Existing R706 GGUF and other component acceptance remains open.

## R706 WIP | Fourth batch of ten Yew lifecycle and state refactors | 2026-11-28

Source archive: `zipeek-R706-WIP-fourth-ten-yew-state-lifecycle-20261128-032906.zip`. Unverified source candidate.

Refactored the following ten Yew sources without new dependencies or persisted-format changes:

1. `pages/home/sentences.rs`: replace coupled busy/result handles with a typed generation phase; invalidate requests when the selected word, pinyin, or meaning changes, and on teardown.
2. `pages/system/debug/native_storage.rs`: ensure refresh uses the latest request and ignore completion/reveal errors after teardown.
3. `components/browse/word_set_panel/mod.rs`: discard rename and delete-confirmation state when the selected Word Set changes.
4. `pages/explore/word_sets.rs`: reset the search filter when the selected Word Set membership changes.
5. `components/hanzi_stroke_reference.rs`: bound stroke navigation to the loaded reference and test zero/overflow bounds.
6. `pages/learning/games/mini_games/market_page.rs`: cancel stale speech on game lifecycle changes and clear obsolete setup/audio errors.
7. `pages/learning/games/tone_detective.rs`: cancel previous speech on a new game, next round, or exit; reset stale errors.
8. `pages/system/stats/explorer/page.rs`: use one statistics source context lookup with explicit cloned query ownership.
9. `pages/system/debug/opfs.rs`: use wrapping-safe request generations and prevent refresh while a listing is pending.
10. `pages/learning/games/mini_games/vocabulary.rs`: retain loaded vocabulary behind `Rc` to avoid deep-cloning Word vectors on every render and use equality-aware async state updates.

Validation in packaging environment: source diff review, archive integrity, and required root paths only. Cargo, Rustfmt, WASM compilation, Clippy, browser E2E and runtime tests were not available and have not run. Previously supplied Windows results relate to earlier checkpoints, not these changes. No new dependencies, GGUF sampling changes, or AI schema changes.

Suggested acceptance: `cargo fmt --all -- --check`; `cargo test --locked -p zipeek-web`; `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`; `cargo clippy --locked -p zipeek-web --all-targets -- -D warnings`; browser checks of each changed flow.

## R706 WIP: third batch of 10 Yew state and lifecycle improvements (2026-11-28)

Archive: `zipeek-R706-WIP-third-ten-yew-state-lifecycle-20261128-032200.zip`. Full source checkpoint. Rust, WASM and browser verification are pending.

The following components were changed. This is a source-only, unverified candidate; Rust, WASM, and browser E2E checks were not run in this environment.

- Generated Translation: invalidate in-flight grading and reset selection/evaluation when the sentence or seed changes.
- Grammar AI Example: invalidate AI responses when any grammar lesson input changes, including unmount.
- Dialogue Quest: invalidate pending generation when the source changes or the component unmounts.
- Sentence Relay: invalidate pending generation when the source changes or the component unmounts.
- Hanzi Recognition: ignore workspace events following workspace teardown.
- SQL Terminal: prevent concurrent submissions for the same running query tab and disable its run control.
- Browse Search Form: normalize the filter text once per render instead of once per choice.
- Word Spotlight: avoid asynchronous clipboard notifications after the component unmounts.
- Crossword: suppress stale async load/start callbacks after unmount.
- Hanzi Writing: avoid reloading a fixed, explicitly selected character when an unrelated internal target index changes.

Validation still required: `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-web`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, and browser interaction tests for each changed feature.

## R706 WIP Yew component lifecycle and state refactor, second batch (2026-11-28)

Source handoff: `zipeek-R706-WIP-next-ten-yew-lifecycle-refactors-20261128-031405.zip` (unverified source candidate).

- Applied focused state and async-lifecycle changes to ten additional Yew components: Icon Pairs, Character Builder, Speech Settings, Local Quiz Session, Local Practice Session, Speaking Recorder, Practice Vocabulary Source, Practice Setup, Persistence Simulator and Image Vocabulary.
- Guarded HSK loading against stale game completions; reset Character Builder interaction state and pending delayed advancement on exercise identity changes; blocked late browser recognition callbacks after cancellation or provider change.
- Restarted Local Quiz incorrect-pair feedback timeouts on each failed attempt, even when the same pair is repeated. Invalidated local-session generation results on restoration retry. Consolidated Speaking Recorder transcription into one typed state rather than a boolean and an optional result.
- Added effect cleanup for vocabulary category suggestions, refresh of saved Word Sets after session revision events, suppression of persistence verification updates after unmount, and immediate invalidation of superseded image-generation requests.
- Added targeted regression tests for the Character Builder answer reducer reset and repeated wrong matching attempts. No dependencies, persisted formats, server transports or interface redesigns changed.
- This is a source-only WIP. Rustfmt, Rust compilation, WASM, Clippy and browser E2E were unavailable and have not been run; Windows acceptance remains required.

## R706 WIP Yew component state and lifecycle refactor (2026-11-28)

- Refactored ten Yew components with targeted state-ownership and lifecycle fixes. Spot Mistake and Authored Exercise now use typed reducers with guarded submit, composition, reset, and playback transitions. Image Server Settings now has a single typed request phase instead of independent loading booleans and invalidates stale requests, including releasing discarded preview object URLs.
- Session Reminder dismissal is now tied to the displayed saved session or invalid-record warning rather than reset on every route/storage refresh. Waveform playback progress uses equality-aware quantized updates instead of comparing against an effect-captured state handle. Resumable Listening Choice cancels playback when autoplay is disabled, and Listening Choice clears its active question when the selected vocabulary IDs change.
- Live speech event callbacks ignore late events after completion, failure or disconnect, and cancellation clears the previous transcript and waveform. Write Hanzi resets its completion gate on changed word/seed/retry inputs. Onboarding clears stale save errors on field changes.
- Added reducer and pure-helper regression tests for answer submission invariants, waveform quantization and session identity. No new dependencies, routes, storage formats, or CSS redesign. Native Rust compilation, wasm build and browser E2E execution were not available in this environment and remain unverified.

## R706 WIP AI transport correctness (2026-11-28)

- SSE rejects otherwise successful empty and whitespace-only generations rather than sending a misleading `finish_reason=stop`.
- WebSocket drops queued deltas on cancellation, distinguishes user cancellation from internal backpressure failures, and reports overload as a failure rather than cancellation.
- Added SSE completion tests and socket-level WebSocket cancellation, restart, backpressure and disconnect regression tests, including an HTTP-level empty-SSE case.
- Preserved the llama.cpp sampler, existing JSON schemas, HTTP routes and current realtime message format.
- This source checkpoint has not been compiled or run in this environment; native and browser validation remain pending.

## R706 WIP realtime and SSE lifecycle hardening (2026-11-28)

- Reject duplicate completion and content-after-completion in the SSE path, matching the buffered HTTP and WebSocket lifecycle invariants.
- Reject WebSocket generation that ends with only whitespace instead of reporting a successful completion.
- Limit WebSocket text deltas to 2 KiB so worst-case escaped JSON remains within the 16 KiB realtime frame budget.
- Keep test server lifecycle owned by the WebSocket integration tests instead of detaching the listener task.
- Add deterministic SSE sequence and socket-level empty-generation regression tests.
- Source-only checkpoint; Rust formatting, compilation, strict linting, and GGUF verification not run in the authoring environment.

## R706 WIP: Reading draft cardinality and AI WebSocket transport (2026-11-28)

Source checkpoint: `zipeek-R706-WIP-reading-contract-and-ai-websocket-20261128-024356.zip` (unverified native candidate).

The real GGUF Reading Comprehension test returned three distractors although `ReadingDraft` deserializes exactly two. Added typed `JsonShape::fixed_array` with `minItems`/`maxItems`, applied it to Reading and Conversation draft distractors, enforced those bounds in both server schema validation and GBNF generation, and added regression tests reproducing the returned three-distractor payload. The model is now constrained to two distractors at decoding time; semantic answer quality is still checked by existing validators.

Implemented `/v1/realtime` using the existing typed request/response frame protocol, enabling the Axum `ws` feature. A connection allows one active text generation at a time, with start/cancel/ping and request-correlated started/delta/completed/cancelled/failed/pong events. Shared generation semaphore and existing origin middleware apply to WebSocket upgrades. Added bounded outgoing event delivery, per-chunk and aggregate output limits, duplicate-completion detection, cancellation on disconnect, and an idle timeout. Existing HTTP/SSE completion routes and the native llama.cpp sampler are unchanged. This initial realtime endpoint supports one-shot text generation over a persistent connection, not microphone/audio transport or a Yew client migration.

Added actual TCP/WebSocket integration tests for the upgrade, ping, completion, busy session, cancellation, and rejected browser origins, alongside schema/grammar checks. The previous Reading Comprehension failure and this new transport have not yet passed Windows compilation or live GGUF tests in this environment. Axum's WebSocket feature uses dependencies already present in the supplied root lockfile; verify this with `--locked` on Windows. ZIP verification is independent of compilation and model execution.


## R706 WIP: Conversation Practice and realtime protocol groundwork (2026-11-28)

- Added typed `ConversationDraft`, `ConversationTurnDraft` and `ConversationPlan` in `zipeek-ai-protocol`. The model generates dialogue content, correct responses and distractors; Rust assigns final choice positions and answer indices.
- Changed Yew's Conversation Practice generation and the live GGUF contract test to use the same plan and `conversation_draft` schema. Persisted `ConversationPractice` content remains unchanged.
- Introduced typed realtime request/response frames with bounded input validation as preparation for an eventual WebSocket endpoint. No WebSocket endpoint is exposed, and the existing HTTP/SSE API remains in use.
- No dependency/feature changes were made. This checkpoint is not runtime-verified; run locked Cargo tests, WASM check, and the live narrative GGUF test on Windows.

# R706 WIP | Deterministic Story Builder assembly | 2026-11-28

Source handoff: `zipeek-R706-WIP-deterministic-story-builder-20261128-022801.zip` (unverified candidate).

Story Builder now requests ONLY a typed `StorySentences` JSON response containing complete Mandarin sentences. A shared `zipeek-ai-protocol::prompts::story_builder::StoryPlan` selects three distinct, non-overlapping gap answers and two distractors from the learner's available vocabulary, sends the same system/user messages from both Yew and the real-GGUF integration test, and deterministically replaces exactly one assigned word occurrence in each of the first three sentences with `____`. Gap IDs, sentence indices and the final five-word bank are assembled in Rust. Unambiguous occurrence, output length, punctuation, placeholder absence, and the existing strict `StoryBuilder::validate` are checked before accepting a generated exercise. Fewer than five usable vocabulary entries now results in an explicit preparation error; no vocabulary is invented.

A separate `story_sentences` structured-output format was added to the AI protocol schema registry, AI core generation format, and server response-format matching. The final persisted `StoryBuilder` representation is unchanged; the existing `story_builder` format remains available for unrelated callers. The model's sentence-generation format differs from the stored exercise representation. No new dependency, transport, GGUF sampler or WebSocket changes. Reading Comprehension, Conversation Practice, Matching and all other AI routes are unchanged. The narrative validator now distinguishes invalid sentence punctuation from an incorrect count.

Deterministic tests cover typed response deserialization, constructed gaps and word bank, repeated and absent answer words, unexpected placeholders, incorrect sentence count, insufficient/overlapping vocabulary, and shared messages. Windows live GGUF Story Builder testing remains necessary: prompts improve compliance, but cannot guarantee fluent or semantically valid model output.

Verification performed: static source inspection and ZIP integrity only. Cargo, Rustfmt, Clippy, WASM, browser tests and live GGUF execution are unavailable in the packaging environment. Run `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-ai-protocol -p zipeek-exercises -p zipeek-ai-server`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, and the self-spawning GGUF test with `ZIPEEK_AI_TEST_CASE=narrative` and `ZIPEEK_AI_MODEL_PATH` configured. Reverify the other structured exercise formats if shared registry changes cause regressions.

## Prior checkpoint history

# R706 WIP | AI completion lifecycle consistency | 2026-11-28

Source handoff: `zipeek-R706-WIP-ai-completion-lifecycle-20261128-022056.zip` (unverified candidate).

The user reported the preceding protocol-schema-ownership checkpoint builds on Windows. This checkpoint refactors the non-streaming chat-completion handler to use `BufferedCompletion`, separating backend event accumulation from HTTP orchestration. It fixes a discrepancy where a backend could return successfully with nonempty content but no `GenerationEvent::Complete`, and the HTTP response would incorrectly claim `finish_reason: "stop"`. Non-streaming responses now reject missing/duplicate completion events, late content, empty outputs and responses exceeding 4 MiB; oversized or invalid event sequences cancel inference. Existing response shape and SSE handling are unchanged. Added unit tests and an HTTP regression test using a backend that omits completion. No new dependencies.

Verification performed: source changes and archive structure/CRC inspection only. Cargo, rustfmt, Clippy, native GGUF and browser tests were unavailable in the packaging environment. Suggested checks: `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-ai-server`, `cargo clippy --locked -p zipeek-ai-server --all-targets -- -D warnings`. Outstanding Story Builder semantic acceptance is unchanged.

## R706 WIP: approved protocol dependency and schema ownership (2026-11-28)

- Moved `zipeek-ai-protocol = { path = "../zipeek-ai-protocol" }` into the AI server's production dependencies with explicit user approval. No crate dependency cycle was found.
- Replaced server-side JSON schema reconstruction with direct calls to the protocol's authoritative schema functions. Preserved server-side named format mapping and recursive JSON validation.
- Added focused schema and validator checks. No change to grammar sampling, streaming, external API or exercise validators.
- Archive integrity verified. Rust compilation, strict linting and live GGUF execution not available in this environment; Windows verification is pending. Existing Story Builder semantic failure remains unresolved.

## R706 WIP: Bounded AI streaming and cancellation (2026-11-28)

- Replace unbounded SSE event buffering with a 32-event bounded channel, limit individual emitted chunks to 64 KiB, and retain the existing 4 MiB total output cap.
- A synchronous model event callback uses nonblocking enqueue. On an overloaded or disconnected consumer, generation is cancelled; when the connection remains open, an explicit error event precedes `[DONE]`.
- Emit the successful SSE `finish_reason` only after the backend has returned successfully and emitted `Complete`, preventing a false successful terminal event before an error.
- Propagate cancellation to non-streaming generation if its HTTP request future is dropped, and cancel promptly when its response-size limit is exceeded.
- Add deterministic tests for queue saturation, disconnect, oversized chunks, terminal success/error ordering, and cancellation guard disposal.
- No new dependencies, model grammar changes, sampler changes or public HTTP route changes. The refactor is not compiled or live-tested in this environment; native Rust and real GGUF checks remain pending.

## R706 WIP: Story Builder prompt contract alignment (2026-11-28)

- The live GGUF narrative test reported syntactically valid JSON with reused Story Builder answers and multiple placeholders per sentence. `StoryBuilder::validate` correctly rejected it.
- Share one exact Story Builder instruction builder in `zipeek-ai-protocol` between the browser generator and server integration test.
- Request exactly three distinct gaps in sentence indices 0, 1, and 2, one placeholder per selected sentence, none in the other sentences, and a five-word bank with unique entries.
- Add a validator regression reproducing the malformed story returned by the live model.
- This is a prompt-contract refinement and does not provide cross-field uniqueness guarantees from the GBNF grammar. Live model verification remains pending.

## R706 WIP | Restore build and valid generated GBNF identifiers | 2026-11-28

This checkpoint fixes two regressions reported by Windows testing. The previous schema ownership cleanup imported `zipeek_ai_protocol` from server production code even though the crate is only a dev-dependency. Without changing approved dependency boundaries, server-local schema construction is restored, and the existing parity tests continue to compare all seven server schemas with protocol definitions. Full elimination of duplication would require explicit approval to change crate dependencies.

Live Matching and Story Builder tests exposed invalid llama.cpp grammar identifiers (`schema_0` and similar). The GBNF generator now emits `schema-0` and other dashed names. All seven formats have new deterministic identifier assertions, and the existing live GGUF tests remain the acceptance gate for actual native grammar parsing and generation. No sampler, HTTP, context, or Yew behavior has been changed.

Windows evidence on the previous typed-contract checkpoint: Matching and Story Builder each returned HTTP 502 after llama.cpp failed to parse a grammar at the underscore. The newer ownership-cleanup checkpoint failed to compile because the production dependency was absent. Source-only validation and ZIP integrity were performed here; Rust compilation and live GGUF execution are not available in this environment. Run `cargo test --locked -p zipeek-ai-server -p zipeek-ai-protocol`, then `ZIPEEK_AI_TEST_CASE=matching` and `narrative` real-GGUF tests.

## R706 WIP | AI contract schema ownership cleanup | 2026-11-28

This checkpoint follows `zipeek-R706-WIP-typed-ai-exercise-contracts-20261128-014943.zip`. `zipeek-ai-server::contract_schema` now consumes the authoritative schema values from `zipeek-ai-protocol` rather than maintaining separate JSON builders for seven formats. Name-to-format validation remains in the server transport boundary. The server's structured-output accumulator now captures a schema once per request, avoiding repeated schema reconstruction during token assembly. Targeted server unit tests cover all named mappings, strict nested Matching data, integer validation, and the existing fragmented JSON completion behavior. No new dependencies, changes to the llama.cpp grammar compiler, sampler sequence, API wire schema, output budgets or Yew exercise behavior.

Verification in the packaging environment: source inspection and ZIP integrity only. Rust formatting, compilation, Clippy, WASM, deterministic tests and real GGUF acceptance were not run here. The user's live narrative/Matching results for the prior checkpoint are pending. Run `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-ai-server -p zipeek-ai-protocol`, and the existing live `image_scene_contract` test when appropriate.

## R706 WIP | Typed AI exercise contracts and reusable llama.cpp JSON grammars | 2026-11-28

Source archive: `zipeek-R706-WIP-typed-ai-exercise-contracts-20261128-014943.zip` (unverified candidate).

The shared AI protocol now exposes serializable `SentencePair` and JSON-schema descriptors built from typed Rust structures, while preserving the existing typed `Evaluation`, narrative exercise models, and matching response models. Story Builder, Reading Comprehension, Conversation Practice, and Matching now request strict structured JSON through the production Yew AI service. The local server maps named strict schemas to provider-neutral generation formats and compiles the supported schema subset into llama.cpp GBNF at request time; semantic validation remains in the owning protocol and exercise crates. The server's schema mappings are checked against protocol schemas in tests, without changing Cargo dependencies. Streaming, the successfully verified image-scene and translation sampler sequence, and the existing external-provider fallback remain unchanged.

User-reported Windows GGUF verification of the preceding translation structured-JSON checkpoint: 1 live test passed in 58.83 seconds. This success applies to the preceding checkpoint, not this candidate. Current candidate validation: static source review and ZIP integrity only. Not run in this environment: Rust formatting, compilation, Clippy, WASM, deterministic tests, or live GGUF exercises. The nested narrative grammar and the longer scene token budgets require Windows GGUF acceptance. The schema grammar enforces structural types but does not guarantee narrative counts, correct answers, language fluency, or semantic accuracy; existing validators remain responsible.

Recommended Windows verification: `cargo fmt --all -- --check`, `cargo test --locked -p zipeek-ai-protocol -p zipeek-ai-server`, `cargo clippy --locked -p zipeek-ai-server --all-targets -- -D warnings`, `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown`, and `ZIPEEK_AI_TEST_CASE=narrative` / `matching` live tests with `ZIPEEK_AI_MODEL_PATH` set.

## R706 WIP - Translation structured-output generation (unverified)

The live GGUF translation test exhausted its 512-token output budget and returned HTTP 502. Sentence generation and translation evaluation now request strict, named JSON schemas from the web service. The GGUF server maps those two formats to llama.cpp grammar samplers, and stops when a complete object has been produced. The production semantic validators remain unchanged. Unsupported external providers can use the existing plain-text fallback; the local server does not silently fall back. The integration test uses the same schema objects as the web application and 256 output tokens. The change preserves the previously verified image-scene sampler path. This checkpoint was not compiled or executed in this environment; Windows GGUF acceptance remains required.

## R706 WIP | Sentence Translation prompt refinement | 2026-11-28

Updated the sentence generation system prompt to `sentence-generation-v7-concise-json`, using a short output-first JSON instruction and a simpler Mandarin sentence objective. Kept the bilingual `chinese` / `english` response contract, authoritative direction, vocabulary trust boundary, and answer-tile constraints. Added prompt-contract tests. No dependency, model sampler, output-token-budget, or translation evaluation changes.

User-reported live GGUF translation test on the preceding checkpoint failed with HTTP 502 after reaching its output token limit (roughly 91 seconds). This prompt change is a candidate mitigation only, not a verified fix. The prior Picture Vocabulary live test passed; it does not establish translation acceptance. This checkpoint was not compiled or GGUF-tested in the packaging environment.

Verification commands: `cargo test --locked -p zipeek-ai-protocol`; `ZIPEEK_AI_TEST_CASE=translation cargo test --locked -p zipeek-ai-server --test image_scene_contract -- --ignored --nocapture` (set `ZIPEEK_AI_MODEL_PATH` first). On Windows PowerShell, set the environment variable separately.

## R706 WIP | Local AI default context 8192 | 2026-11-28

Source archive: `zipeek-R706-WIP-ai-context-default-8192-20261128-011015.zip`. WIP source checkpoint; production default change not compiled or runtime verified in packaging environment.

Changed the default `ZIPEEK_AI_CONTEXT` value from 4096 to 8192 tokens in `zipeek-ai-server` local llama.cpp configuration. Explicit values in the existing accepted range of 512 to 131072 continue to override this default. The existing real-GGUF image-scene test explicitly configures 1024 tokens and is unchanged, avoiding additional test resource usage.

Updated the local AI server architecture documentation and project management records. The user reported a successful Windows GGUF scene integration test on the immediately preceding HTTP module-boundaries archive, 1 passed in 23.89 seconds, covering streaming and non-streaming. That run does not validate this new default, because the test overrides it.

Verification performed here: source-content assertions, unchanged live-test override assertion, archive-entry preservation and ZIP CRC integrity. Not run: Cargo formatting, unit tests, Clippy or native GGUF test due to unavailable Rust toolchain.

Suggested checks: `cargo fmt --all -- --check`; `cargo test --locked -p zipeek-ai-server`; `cargo clippy --locked -p zipeek-ai-server --all-targets -- -D warnings`. To exercise the real default, start the model server with `ZIPEEK_AI_CONTEXT` unset and a valid `ZIPEEK_AI_MODEL_PATH`, then perform a real completion request.

## R706 WIP | Extended local AI exercise contract tests | 2026-11-28

This unverified WIP checkpoint adds fixture HTTP transport and opt-in, self-starting GGUF integration tests for Sentence Translation in both directions, grading, Matching, Story Builder, Reading Comprehension, Conversation Practice, and the unsupported Sentence Analysis structured request. Existing image-scene streaming/non-streaming checks are retained. One GGUF server is reused for the selected live cases, which can be limited by `ZIPEEK_AI_TEST_CASE`. Matching's existing parser and validator were moved without rule changes to `zipeek-ai-protocol::matching`, and the web service now imports them, so the live test exercises the same validator. No AI backend inference behavior or dependencies were changed.

The server still only supports `image_scene` structured-response grammar. Plain JSON-generating exercises may fail their real-model contracts; such failures are meaningful compatibility evidence, not test-harness success. `sentence_analysis` is deliberately asserted as unsupported, pending a separate implementation decision.

Verified during packaging: targeted source and archive structural checks. Not run here: Cargo formatting, Rust compilation, unit/integration tests, Clippy, WASM compilation, and live GGUF inference (Rust toolchain and model unavailable). The previously reported Windows scene pass applies to an earlier checkpoint and is not a test result for this archive.

Archive identity: `zipeek-R706-WIP-ai-exercise-contract-coverage-20261128-011927.zip`.

## R706 WIP: typed Reading Comprehension generation (2026-11-28)

- Moved Reading Comprehension model output into a strict `ReadingDraft` contract owned by `zipeek-ai-protocol`. The model supplies the passage, question, correct answer, two distractors and explanation, not positional answer metadata.
- Added `ReadingPlan` to construct `ReadingComprehension` with deterministic answer rotation from the request seed, preserving the persisted exercise shape and its existing validator.
- Unified Yew generation and real-GGUF contract tests around the same `ReadingPlan::messages` and `ReadingPlan::build` functions.
- Mapped the existing `reading_comprehension` generation format to the strict draft schema in the server. No dependency or llama.cpp sampler changes.
- Added protocol unit tests for strict decoding, invalid passage lengths, duplicate choices, and deterministic answer positioning.
- Verification: static inspection and source-archive integrity only; Rust format, compilation, WASM and live GGUF tests remain unverified. Existing Story Builder GGUF acceptance was not established in this checkpoint.

## R706 WIP Themes and context hooks, 2026-11-28

- Extracted Themes page density picker, palette grid and preview into dedicated modules while preserving data selectors and visual presentation.
- Introduced required-provider `use_appearance()` hook and migrated six existing appearance consumers and the Themes page.
- Introduced `use_hunt_session()` for three Character Hunt components.
- Kept the current Appearance context and game state APIs unchanged.
- Source archive integrity checked; Rust, WASM and browser testing not executed in this environment.

## R706 WIP: interactive generation waiting hunt and AI scene diagnostics (2026-11-28)

- Replaced the nonfunctional image-generation waiting mockup with a compact, interactive Character Hunt component. Each prompt shows only pinyin and English meaning; correct tile selections advance to a new target and incorrect selections show inline feedback. Removed Skip, Refresh, score, and redundant explanatory copy. The waiting mini-game does not alter or score the parent practice session and disappears when generation completes.
- Removed the silent text-completion fallback when `image_scene` strict JSON-schema requests receive HTTP 400/422. The UI now reports that the provider rejected the structured contract instead of passing unconstrained reasoning to the scene parser.
- Added bounded, content-free browser console messages for image-scene transport, strict-schema use, output shape, validation category, and retry attempt. Added local AI server stderr diagnostics for request mode, structured format, token budget, grammar activation, completion reason, elapsed time, and output byte count. No prompts, model output, vocabulary, or API keys are logged by these diagnostics.
- Preserved the one-time retry for malformed scene output, with separate per-attempt validation categories. Added reducer tests for interactive waiting-game transitions and target mapping.
- Root cause evidence: the earlier `unfinished reasoning` error means the frontend received a `<think>` prefix without final JSON. The strict grammar used by the local server would not permit that prefix when the structured request is accepted. A previously silent schema rejection and unconstrained fallback was a plausible cause, but endpoint logs from the failed request were not available to prove it. The new diagnostics distinguish schema rejection, grammar-constrained local inference, provider output shape, and output-limit failures.
- Validation performed: source review, archive path and checksum comparisons, ZIP CRC and case-insensitive collision checks. Rustfmt, Rust/WASM compilation, local-GGUF inference, and browser E2E not run in this environment.

## R706 WIP: dictionary-backed waiting hunt and typed image-scene messages (2026-11-28)

- Removed the twelve hardcoded Hanzi, pinyin and English meanings from the waiting Character Hunt. Candidates now come from the existing practice session vocabulary query and authoritative dictionary words, limited to distinct single-character entries with both pinyin and an English meaning. The game hides if fewer than two eligible entries are available.
- Kept waiting-game interactions independent of practice scoring and canceled obsolete dictionary result updates when selection changes or the waiting component unmounts.
- Replaced ad hoc scene chat message JSON construction with `SceneMessage` and `SceneRole` serialization. The AI service converts typed messages to JSON at the transport boundary and retains the existing wire shape. Added a protocol serialization regression test.
- No dependencies or persisted state formats changed. ZIP integrity and archive path collision checks performed; Rust compilation, WASM and browser validation not available in this environment.

## 2026-11-28 R706 WIP: startup boundary, durable image reference and horizontal practice dragon

- Moved the database loading/error boundary above the router and app shell. While the dictionary initializes, the application navigation, header and practice reminder are not mounted.
- Desktop image generation now returns a verified image-server identifier and persists a stable loopback image URL instead of a document-scoped blob URL. Generated images are stored by the image service under `ZIPEEK_IMAGE_DATA_DIR` or `%LOCALAPPDATA%/Zipeek/images` on Windows. Images require the local image service to be available for display.
- Added an explicit Regenerate image action when a saved image fails to load. It requeues the current unscored picture question, clears its prior generated result and does not record an answer. Older document-scoped blob URLs cannot be restored after a refresh; the learner must regenerate the affected image.
- Regenerated the Lavender dragon asset as a transparent horizontal creature and updated its practice progress orientation to match. The other theme assets are unchanged.
- Added focused state tests for image regeneration. Rust/WASM compilation and actual Windows browser/sidecar acceptance remain outstanding.

## R706 WIP: Configurable Picture Vocabulary grids and composed session UI (2026-11-28)

- Added typed `ImageVocabularyOptions { grid_size, correct_count }` with 2x2, 3x3 and 4x4 validated square grids, up to eight depicted words, and the remaining choices as distractors. Practice Setup exposes grid and correct-answer controls; both values persist in the normal session configuration.
- Shared the picture-question selection model between the standalone exercise and generated Practice sessions. Single choice replaces the previous answer; multiple choice supports selecting and deselecting up to the required count. The session records an assessed outcome rather than an unscored completion.
- Refactored the generated picture view into a reducer-driven coordinator, reusable `ImageAnswerGrid`, `ImagePanel`, and typed seeded `ImagePlacement`. Images alternate left/right per exercise seed on desktop and remain image-first on narrow layouts. Removed redundant instruction text and routine generation-details disclosure. Image regeneration remains available on failure or mismatch.
- Persisted grid dimensions with the generated instance and tightened validation for option cardinality, answer limits, unique IDs, and stored images. Obsolete saved image instances from the earlier single-answer representation are not migrated; the invalid-instance UI now offers regeneration.
- Added source regression tests for 2x2/3x3/4x4 deterministic generation, choice replacement, selection limits, malformed stored grids, settings transitions, and stable image placement.
- No new dependencies. Archive integrity and unchanged entry preservation verified. Cargo, Rust/WASM and browser integration were unavailable here and have not been run. Manual acceptance still needed for dictionary pools with 16 eligible visual words and AI scenes with many depicted objects.

## Modular quiz, compact Practice UI and results source snapshot (2026-11-28)

- Archive: `zipeek-source-0.1.0-20261128-180917.zip`, generated by the native source packer with project files at ZIP root. Supersedes `zipeek-source-0.1.0-20261128-180008.zip`. Includes existing staged R706 work and prior UI/summary improvements; not a numbered accepted major release.
- Replaced the large local_quiz_session.rs with focused orchestration, state, round loading, audio, assessment, Matching, Multiple Choice and tile modules. Existing public component/props/mode exports are preserved through mod.rs. No dependency, scheduling, scoring, schema or stored-data change.
- Ownership is explicit: local_session runs the saved Practice session; its quiz registry mounts local_quiz_session for one exercise. Their different lifetimes are retained without merging state or persistence.
- Retains compact animal/workspace spacing, nearby Back, icon-only Play Continue, aligned Matching rows, readable matched tiles without check icons, compact session results and cumulative reported mistakes.
- Passed for this refactor: 12 native production-source contract tests; locked WASM check; focused rustfmt; whitespace diff check; Matching Chrome root/Pages through all five rounds and desktop/mobile summary checks; Multiple Choice Chrome feedback. MCQ and mobile-summary screenshots inspected.
- Audio preparation/retry dependencies, stale guards, cancellation and disposal match the prior effect by normalized source comparison. Live audio, Tauri and broader theme/mixed-session/history-recovery acceptance remain open. Existing workspace formatting/Clippy and stale CLI dragon-orientation validation blockers remain outside scope.
- The complete source snapshot excludes generated dependencies/builds/models/databases under the native pack contract. Restore with an explicit archive path and follow README setup/asset/database preparation on a fresh checkout. Native unpack retains prepared assets. Archive CRC, full source inventory and primary-file contents are verified separately from application acceptance.

## R706 WIP - Native sidecar recovery and architecture audit (2026-11-28)

- Native Services reuses healthy already-listening endpoints without spawning duplicate AI, image or speech backends.
- Windows-managed sidecars persist non-secret process identity and can be adopted following unexpected Tauri termination if PID, creation time, executable, and original owner-instance checks succeed.
- Recovered sidecars report a separate `reconnected` phase and expose Stop; external processes are not terminated.
- Updated the managed-services architecture, tracked acceptance tasks and recorded a source-grounded architectural improvement inventory.
- Acceptance outstanding: Rust formatting, native/Windows and WASM checks, crashed-app recovery, multi-instance safety, endpoint identity hardening and Windows UI checks. No new dependencies.

## R706 WIP - Typed browser speech and lifecycle refactor (2026-11-28)

- Replaced reflection-based standard browser construction with typed `web-sys` recording, playback, WAV `Blob`, AudioContext, HTTP and WebSocket APIs, retaining dynamic calls only at the Tauri bridge and custom AudioWorklet edge.
- Introduced opaque speech generations, explicit operation kinds, separate capture and playback state, a custom speech error enum, scoped object URLs, and audio decoding context ownership/cleanup.
- Preserved the existing Yew-facing speech API and local speech service/permission contracts. No new crates, dependency versions or persisted-data formats.
- Added pure-state and error-message tests, updated engineering architecture notes, and documented the Windows/hosted acceptance matrix.
- Status: source candidate only. Rust formatting, locked tests, WASM build, Clippy and real browser validation were not available in the packaging environment.

## R706 WIP - Application service factory and native infrastructure extraction (2026-11-28)

- Created the approved `zipeek-services` crate and updated workspace membership, the frontend path dependency and the workspace lockfile. No new third-party dependency versions.
- Moved Tauri IPC invocation, typed command contracts, error decoding and lifecycle event subscription into `zipeek-services`.
- Added `ServiceFactory`, `AppServices`, `RuntimeKind` and domain capability wrappers for process control, database, AI, image and shutdown.
- Replaced Yew platform-specific imports and changed the app environment flag from `is_tauri` to `is_desktop`; browser adapters remain independent.
- Kept the existing Tauri command names, browser selection, native process recovery and database storage behavior.
- Validation: static boundary and ZIP inventory checks only. Rust/WASM compilation, Clippy, runtime events and Windows acceptance were not available in the packaging environment.
