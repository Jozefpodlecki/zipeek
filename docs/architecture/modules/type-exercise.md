# Configurable Type exercise

## Scope and ownership

The vocabulary `type` exercise is one typed mechanic with separately configured question cue and response representation. It replaces `type-pinyin`; it does not replace dictation, fill-blank, Spot Mistake or stroke-based Hanzi writing because those have distinct tasks and evaluators.

`TypeExerciseOptions` is the serializable current-format configuration. `TypePromptKind` determines what is shown and `TypedAnswerKind` determines what the learner writes and which deterministic scorer is invoked. The two may not expose the answer in the prompt. Changing the answer automatically chooses a valid prompt where needed, and saved sessions reject unsupported combinations.

`TypeExercise` owns the existing `AnswerState` reducer (retry, attempts, review) and calls the pure `type_assessment` functions. `ChineseTextInput` owns only input/IME composition, not scoring, and supports `Hanzi`, `Pinyin` and `Latin` language modes. The practice session retains progression and evidence ownership. No extra provider or global context is needed.

Practice Setup reuses the existing `PracticeCheckbox` and a focused shared `PracticeChoice` for radio-option presentation. The choice component passes a typed callback; it does not parse arbitrary DOM selector values into domain actions. `data-practice-choice`, `data-type-answer-options`, `data-type-prompt-options` and `data-component="practice-type-settings"` are stable E2E contracts.

## Answer policies

- Pinyin: compare normalized tone-marked or tone-numbered readings already recorded on `Word`.
- Hanzi: accept exact simplified or traditional headwords present on `Word`, not transliterated Pinyin.
- English gloss: accept case-insensitive, whitespace-normalized listed dictionary gloss alternatives separated by `|` or `;`. This is deterministic dictionary matching, not open-ended semantic interpretation.
- Chinese meaning: accept the dictionary Chinese headword for the selected cue. The current `Word` model has no separate Chinese-definition or synonym collection; this mode is *not* free-form semantic grading. A later synonym-aware evaluator requires a separate approved data/assessment design.

Assessment evidence uses `PinyinReading`, `HanziTyping`, `EnglishGlossRecall` or `ChineseMeaningRecall` according to the configured answer. These remain observational practice outcomes and are not silently treated as stroke-construction or established knowledge mastery. Hints and retries retain the existing assistance and verdict semantics.

## Current-format data and verification

Development policy in `AGENTS.md` prohibits compatibility readers, migrations and legacy aliases. Old `type-pinyin` profiles and stored sessions must be recreated. Do not present incompatible old serialized sessions as recoverable. The new exercise ID is `type` in the domain registry, practice draft, session configuration, UI routes, history and evidence.

Run Rustfmt, locked native/WASM Cargo checks and unit tests on the changed crates; run E2E for switching all four answer kinds, valid prompt filtering, retry/reload, native Chinese IME Enter candidate selection, correct/incorrect answer evidence, and single/multi-exercise session progression. Test `/` and `/zipeek/` deployments before release acceptance.
