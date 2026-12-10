# Configurable Type exercise

## Scope and ownership

The vocabulary `type` exercise is one typed mechanic with separately configured question cue and response representation. It replaces `type-pinyin`; it does not replace dictation, fill-blank, Spot Mistake or stroke-based Hanzi writing because those have distinct tasks and evaluators.

`TypeExerciseOptions` is the serializable current-format configuration. `TypePromptKind` determines what is shown and `TypedAnswerKind` determines what the learner writes and which deterministic scorer is invoked. The two may not expose the answer in the prompt. Changing the answer automatically chooses a valid prompt where needed, and saved sessions reject unsupported combinations.

`zipeek-exercises::typed_vocabulary` owns `TypeExerciseOptions`, cue/answer kinds, eligibility, deterministic scoring and assessment-capability selection. The common `AnswerPolicy` belongs to `zipeek-exercises::answer_policy`. Application composes those types into its saved Practice configuration without altering the wire format. The web `TypeExercise` retains the existing `AnswerState` reducer (retry, attempts, review) and calls the domain functions directly. `PinyinInput` owns Pinyin-specific editing and candidate navigation; `ChineseTextInput` retains the Hanzi and Latin input/IME contracts. Neither owns scoring. The practice session retains progression and evidence ownership. No extra provider or global context is needed.

Practice Setup reuses the existing `PracticeCheckbox` and a focused shared `PracticeChoice` for radio-option presentation. The choice component passes a typed callback; it does not parse arbitrary DOM selector values into domain actions. `data-practice-choice`, `data-type-answer-options`, `data-type-prompt-options` and `data-component="practice-type-settings"` are stable E2E contracts.

## Answer policies

- Pinyin: compare normalized tone-marked or tone-numbered readings already recorded on `Word`. Number keys 1–5 apply the selected tone to a valid typed syllable and commit it with a separating space. The bounded candidate list sits below the input in normal layout flow, without covering the cue or submit action. It shows only readings, never numbered shortcuts. Candidates come from the shared syllable inventory, not the answer. Incorrect Pinyin retries preserve the editable reading; other answer kinds retain their existing reset policy.
- Hanzi: accept exact simplified or traditional headwords present on `Word`, not transliterated Pinyin.
- English gloss: accept case-insensitive, whitespace-normalized listed dictionary gloss alternatives separated by `|` or `;`. This is deterministic dictionary matching, not open-ended semantic interpretation.
- Chinese meaning: accept the dictionary Chinese headword for the selected cue. The current `Word` model has no separate Chinese-definition or synonym collection; this mode is *not* free-form semantic grading. A later synonym-aware evaluator requires a separate approved data/assessment design.

Assessment evidence uses `PinyinReading`, `HanziTyping`, `EnglishGlossRecall` or `ChineseMeaningRecall` according to the configured answer. These remain observational practice outcomes and are not silently treated as stroke-construction or established knowledge mastery. Hints and retries retain the existing assistance and verdict semantics.

## Answer review

After terminal assessment, the shared vocabulary review displays the exact selected Word headword, Pinyin, available English gloss and part-of-speech badges, with existing pronunciation playback. Retry does not expose this review. The verdict is communicated by a semantic icon with an accessible label. Submit and Continue share the right-aligned action row. Assessment and progression are unchanged.

## Current-format data and verification

Development policy in `AGENTS.md` prohibits compatibility readers, migrations and legacy aliases. Old `type-pinyin` profiles and stored sessions must be recreated. Do not present incompatible old serialized sessions as recoverable. The new exercise ID is `type` in the domain registry, practice draft, session configuration, UI routes, history and evidence.

Run Rustfmt, locked native/WASM Cargo checks and unit tests on the changed crates; run E2E for switching all four answer kinds, valid prompt filtering, retry/reload, native Chinese IME Enter candidate selection, correct/incorrect answer evidence, and single/multi-exercise session progression. Test `/` and `/zipeek/` deployments before release acceptance.

The dedicated Pinyin browser scenario is `cargo test -p zipeek-e2e --test type_pinyin_input -- --test-threads=1 --nocapture`. It covers candidate ordering, numeric conversion, click selection, no grading during composition of an ordinary reading, preserved retry text and guided correct submission at both deployment bases. Native core formatting tests compare rendered syllables with the existing normalizer. These tests are authored but not executed in the current WIP environment.
