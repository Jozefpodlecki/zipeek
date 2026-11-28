# Yew state and component composition audit (R706)

This audit originally identified ten candidates. The first four now have initial composition and lifecycle extractions in the current source candidate; the remaining recommendations and further reducer consolidation are not complete. Rust and browser acceptance remain outstanding.

| Priority | Component and file | Source observation | Recommended refactor |
| --- | --- | --- | --- |
| P0 | PracticeSetup, `crates/zipeek-web/src/pages/practice/setup/page.rs` | Flow reducer plus session revision, blocked feedback, speech status and speech revision, with asynchronous speech probing | Isolate readiness probing in a hook and express setup transitions through a single typed setup controller; separate form and eligibility display components |
| P0 | CharacterBuilder, `crates/zipeek-web/src/pages/practice/vocabulary_exercises/character_builder.rs` | Picked tiles, dragged tile, answer reducer, auto-error, leaving and deferred-advance timeout coexist | Unify selection/drag/review transitions in one reducer; move delayed advance into a lifecycle-safe effect and extract tile/answer presentation |
| P0 | SpeechSettings, `crates/zipeek-web/src/pages/system/settings/speech.rs` | Separate TTS, STT, capability, recording, microphone and playing states; an 80 ms interval | Extract recording test and playback test controllers; represent asynchronous operation phases as typed enums and centralize interval disposal |
| P0 | RecordController, `crates/zipeek-web/src/pages/record/controller.rs` | Reducer mixed with two waveforms, glyphs, retry epoch, multiple spawned tasks and timers | Split recording session controller from reference audio/analysis controller, gate stale async outcomes by operation IDs and centralize timeouts |
| P1 | DatabaseDiagnostics, `crates/zipeek-web/src/pages/system/debug/database_diagnostics.rs` | Probe results, storage stats, environment checks and a 5 second poll live in a large debug page | Compose dedicated probe, inventory and persistence panels with independent request lifecycles and a shared diagnostics capability |
| P1 | SessionReminder, `crates/zipeek-web/src/components/shell/app_shell/session_reminder.rs` | Dismissal, stored session, two warnings, invalid-count and reload epoch are independent hooks | Create a restoration-state reducer and extract a resumable-session card with explicit dismiss/retry transitions |
| P1 | LocalPracticeSessionPage, `crates/zipeek-web/src/pages/practice/local_session/page.rs` | Session restore and history retry counters, completion preview and asynchronous restoration | Move restoration/persistence effects into a session coordinator and keep page focused on route-level composition |
| P1 | WritingWorkspace, `crates/zipeek-web/src/pages/learning/hanzi_writing/practice/workspace.rs` | Canvas node, writing reducer and retry epoch coexist with async work | Extract canvas pointer/event bridge, introduce typed generation guards and keep immutable writing progression in reducer |
| P2 | CloudMatch, `crates/zipeek-web/src/pages/learning/games/cloud_match/mod.rs` | Pool load state plus delayed timeout and periodic interval | Split loading, board gameplay and clock management into focused hooks with deliberate timer cleanup |
| P2 | IconPairs, `crates/zipeek-web/src/pages/learning/games/icon_pairs/mod.rs` | Source, standard, level, board, pool and seed are separate hooks, with async pool loading | Introduce a setup reducer separating draft options from active round; extract board component and ignore stale pool responses |

## Recommended implementation slices

First, refactor PracticeSetup and CharacterBuilder with reducer-level tests, then SpeechSettings and RecordController with async lifecycle tests. Next address LocalPracticeSessionPage and SessionReminder together so restoration state remains coherent. Finish with diagnostics and game-specific composition. Preserve existing accessibility, keyboard behavior and deterministic game generation; do not redesign views under a state refactor.

## First implementation slice: component composition (2026-11-28)

- PracticeSetup now delegates local speech service readiness, retry and stale-response invalidation to `practice/setup/speech_readiness.rs`, alongside its existing AI and image readiness hooks.
- CharacterBuilder now renders its available tile bank through a focused `CharacterBank` component with typed callback props; pointer-drag input uses a named `PointerDrag` state and unit test rather than an anonymous four-value tuple. The selection/review states have not yet been unified into one reducer.
- SpeechSettings uses `speech_controller.rs` for provider selection, test lifecycle, microphone polling, request invalidation and cleanup, keeping `speech.rs` focused on UI. The operation flags are not yet one reducer.
- RecordController now delegates reference-audio loading, dictionary readings, waveform, retry and stale-result cancellation to `record/reference.rs`, using the same `AudioResources` owner. Its recording state remains in the existing domain reducer.

All four are component architecture changes rather than new UI features. Browser behavior and Rust/WASM compilation have not been verified in this environment. The remaining six component candidates are not implemented by this handoff.

## R706 continuation: implemented in the second composition batch

- SessionReminder: one typed inventory reducer for loaded session, corruption warning and count; dismissal/action errors remain separate UI state.
- LocalPracticeSessionPage: retry revisions are managed by a reducer with separate history/restore actions; existing generation epoch protection remains.
- DatabaseDiagnostics: statistics and storage tags update in one state snapshot; probing and persistence simulation retain independent lifecycles.
- WritingWorkspace (`pages/learning/write_hanzi/workspace.rs`): extracted named target preparation; Hanzi writing canvas and progression remain owned by their existing components.
- CloudMatch: visibility, feedback timeout and one-second tick lifecycle moved to a hook; CloudSession continues to own game transitions.
- IconPairs: HSK source/standard/level are reducer-managed; board and asynchronous load state remain separate, with existing generation token guard.

Further opportunities include dedicated diagnostics panels and extracted IconPairs board presentation. The current changes intentionally avoid redesign or modifying exercise outcomes. Verify all six in a browser before marking the refactor accepted.
