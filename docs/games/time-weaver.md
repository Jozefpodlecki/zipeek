# Time Weaver

Time Weaver practises date construction, weekdays and recognition of Chinese date answers. Open Games > Time Weaver. Configure the number of questions before starting; answer each prompt using the presented tiles or answer choices.

## Settings and state

The current options model in `zipeek-web/src/games/catalogue/time_weaver/options.rs` accepts 10, 15 or 20 questions (default 15), Compact/Standard/Large tile sizes (default Large), Pinyin display (on by default) and audio on click (off by default). The versioned localStorage key is `zipeek.time_weaver.options.v1`. The validated JSON uses strict known fields; invalid or unavailable settings use defaults. Preference save failure is logged rather than treated as a successful durable write.

Page composition, feedback, completion, session, round length, Pinyin and tile presentation are grouped in the Time Weaver module. Portable question generation and correctness belong to Exercises. Distinguish the completed game's own results from assessed Practice vocabulary evidence.

## Acceptance

Inspect `time_weaver_options.rs` and `time_weaver_gameplay.rs` under E2E tests. Verify option persistence, question count, representative tile and choice prompts, correct and incorrect feedback, restart and speech behavior. Authored checks need current runtime evidence.
