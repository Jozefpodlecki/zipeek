# Practice exercise browser coverage

The owning registry is `crates/zipeek-exercises/src/definition/mod.rs` (DEFINITIONS and PRACTICE_PLAYLIST_ORDER), with definitions in `definition/catalogue.rs`. There are 22 release definitions and one debug-only Test Exercise. Registration, database catalogue admission, a visible setup option and an executable renderer are distinct. See [catalogue schema](../../dictionary-data/schema/exercise-catalogue.md) and [admission task](../../todo/10-practice-catalogue.md).

The table records authored source evidence, not test passes. Paths are relative to `crates/zipeek-e2e/tests/`. A journey for one configuration does not prove every variant, provider, source population, restoration or evidence pathway.

| Registry ID | Authored browser evidence | Additional acceptance focus |
| --- | --- | --- |
| matching | suites/practice/matching.rs; practice_session_matching_ui.rs | Three variants, first-attempt accounting, UUID history and concurrent launch |
| multiple-choice | suites/practice/mcq.rs, fixed_mcq.rs; practice_session_mcq_ui.rs | Three variants, answer leakage, audio replay, UUID completion |
| type | practice_answer_options.rs; type_pinyin_input.rs; type_hanzi_input.rs | Input/IME, assistance, correction and history |
| character-builder | practice_answer_options.rs | Position feedback, automatic grading/retry, refresh and completion |
| word-mosaics | suites/practice/word_mosaics.rs | Eight-pair journey, wrong pair, visible selection/deselection, hints, live feedback and reduced motion, UUID restoration |
| character-hunt | exercise_interactions.rs; suites/practice/setup.rs | Hint, complete rounds, restore and recorded evidence |
| listening-choice | exercise_interactions.rs; suites/practice/setup.rs | Insufficient Word Set, replay, answer and device failure |
| sentence-translation | translation_fixture.rs | Fixture generation, grading, bad responses, abandon, resume and finish; real provider and all directions |
| phrase-builder | exercise_type_journeys.rs provides setup inventory; no dedicated full journey located in this pass | Generated phrase, ordering, evaluation, restore and completion |
| story-builder | narrative_practice.rs (story_gaps_require_a_complete_answer) | Fixture failure, scored results and restoration |
| reading-comprehension | narrative_practice.rs (reading_answers_and_restores) | Incorrect and correct answers, evidence and completion |
| conversation-practice | narrative_practice.rs (conversation_reply_advances) | Generation failure, reply alternatives, session completion |
| dialogue-response | narrative_practice.rs (chat_two_replies, chat_three_replies) | Complete the Chat, incorrect/correct reply, alternate fixture and recovery |
| speaking | speaking_interactions.rs | Fixed/endless launch, compact selected-vocabulary prompt, fake microphone permission, ownership, retry and next-word completion; physical-device TTS/STT and unscored outcome acceptance outstanding |
| image-vocabulary | exercise_interactions.rs | Current selectable and fixture-reachable scenario; full image loading, approval, grading, regenerate and recovery still require explicit journey verification |
| fill-blank | exercise_type_journeys.rs; authored_session_completion.rs | Correct/incorrect, review and full session; history failure and retry |
| audio-dictation | exercise_type_journeys.rs; authored_session_completion.rs | Playback gating, grading and continuation; provider failure/retry |
| sentence-builder | exercise_type_journeys.rs; sentence_builder_state.rs; authored_session_completion.rs | Undo/clear, tile reorder, automatic/manual grading and completion; accessibility and alternative valid orders |
| sentence-transformation | exercise_type_journeys.rs; authored_session_completion.rs | Tile recovery, completion, grammar-specific alternatives and generated provider integration |
| spot-mistake | exercise_type_journeys.rs; authored_session_completion.rs | Detection and repair, practice-only evidence; alternative corrections |
| write-hanzi | writing_interactions.rs | Reference checks, guide, stroke ownership and resume; unscored completion |
| build-hanzi | narrative_practice.rs (build_hanzi_placement_and_reset) | Placement/reset; complete round, restore and appropriate evidence |

The debug-only test exercise is not a learner release feature. The old Handwriting Recall label is not a current registry ID; do not equate a future unaided recall proposal with the implemented Write Hanzi activity.

## Session-wide acceptance

- Test launch, correct/incorrect or unscored action, feedback, completion, and refresh/recovery for each admitted configuration. Validate unsupported material and rejected catalogue contracts.
- Separate fixed and endless hosts. Only Matching, Multiple Choice, Type, Character Builder, Word Mosaics and Character Hunt have the registry's fixed-and-endless capability.
- Verify session configuration snapshots, saved profiles, generation interruption, stale callbacks, optional history and assistance-aware evidence. Test duplicate session launches and cross-tab contention; an individual localStorage operation is not a cross-store transaction.
- Use deterministic AI and image fixtures for generated exercises. Exercise-specific settings snapshot completeness remains open: Type Pinyin hints and Character Builder retry/automatic grading do not establish a full per-type configuration inventory. A real model, physical microphone, browser IME candidate window and native shell require separate integration or manual evidence.
- Run both root and Pages scenarios where the suite provides them. Compare actual manifests, checkpoints and browser artifacts against [verification policy](../acceptance/testing.md).

See [Practice session storage](../../architecture/modules/practice-session-storage.md), [shared exercise foundation](../../learning-practice/practice/shared-exercise-foundation.md), and [requirements-to-test matrix](e2e-requirements-matrix.md) for cross-cutting contracts. Do not duplicate this exercise inventory in other articles.
