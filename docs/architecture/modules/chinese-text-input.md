# Shared Chinese text input

## Ownership and API

`ChineseTextInput` lives in `zipeek-web/src/components/input/chinese_text/`. It is a focused Yew input widget, not an exercise and not an IME engine. A `use_reducer` state machine owns only the local display draft and composition phase. A synchronous `use_mut_ref` flag guards closely spaced native DOM events before Yew can render. No app-wide context or provider is required, because each text field has an independent composition lifecycle.

The calling feature owns the authoritative answer (`value`), correctness, progress, retry, scoring, and any persistence. The widget receives `value`, `on_change`, and an input mode. Optional callbacks provide committed Enter values and composition start/end notifications. The modes available today are `Hanzi`, `Pinyin`, and `Latin`. A future mixed mode must be added only alongside explicit mixed-answer scoring rules.

Single-line `<input>` and multiline `<textarea>` share composition handling. `id` and `aria_label` are required; the input is not wrapped in a form. The consumer provides associated visible `<label>` text where appropriate. The widget does not intercept ordinary Tab navigation and does not emit answer changes from provisional IME composition text.

## Browser composition and shortcuts

The browser and installed operating-system IME own native Pinyin-to-Hanzi candidates. Intermediate `input` events during composition are ignored by the parent; after `compositionend`, the widget emits the actual committed DOM value. An ordinary subsequent `input` may also emit the same value; consumers must treat answer updates idempotently. During composition the widget does not rerender on each provisional keystroke, to avoid resetting the IME buffer.

The optional single-line Enter-commit callback runs only outside IME composition. The widget does not cancel Enter while composing, because that key may select an IME candidate. Parents with `<form>` submit handlers continue checking their own `composing` state and answer eligibility. Native IME candidates are not recreated as a web popup, so keyboard navigation belongs to the operating system.

## Existing integration

- `AuthoredExercise`: Hanzi fill-blank and audio dictation, with the existing form/assessment reducer.
- `SpotMistake`: Hanzi replacement, with the existing form and reducer.
- `TypeExercise`: a configurable vocabulary typing mechanic using `Hanzi`, `Pinyin`, and `Latin` input presentation; the exercise owns typed prompt/answer selection, assessment and retry.

`SentenceTransformation` retains its existing textarea and direct E2E selector in this checkpoint. Moving it to the shared widget requires a coordinated browser test migration so `data-transformation-typed-answer` still resolves to an editable control.

## Testing and constraints

The reducer has native Rust tests for composition protection, cancellation, and controlled value replacement. Browser acceptance must cover Windows Microsoft Pinyin and at least one mobile IME, Enter candidate selection, blur/cancel flows, backspace, external reset, disabled states, retry, and both `/` and `/zipeek/` deployment paths. `data-component="chinese-text-input"`, `data-state`, `data-mode`, and `data-chinese-input` are stable component selectors.

No new dependency, service, storage format, or provider was introduced. `web-sys` enables its existing `CompositionEvent` feature to provide strongly typed event callbacks. The Type/Hanzi path has the focused automated browser coverage described below; other consumers retain their own acceptance gates.

## Type exercise integration (R710)

### Browser regression coverage

`crates/zipeek-e2e/tests/type_hanzi_input.rs` drives the real Practice setup and Type exercise through shared page objects. Both root and Pages suites run four independently isolated Chrome scenarios:

- Native WebDriver Hanzi typing, backspace correction, Tab/Shift+Tab focus, Enter grading, disabled review input, and an empty controlled field on the next round.
- Chrome DevTools composition start/update and committed insertion, with candidate Enter left unhandled by the widget and no grading until an ordinary committed Enter.
- Same-turn synthetic composition/input/Enter ordering, duplicate final input, and separate `isComposing` and legacy key-code 229 Enter guards. Exactly one attempt is recorded after submission.
- A synthetic `insertFromPaste` input event, wrong-answer retry, cleared draft after reload, preserved prompt, and persisted two-attempt/one-mistake evidence after correction.

The tests enable the visible expected-answer hint for deterministic guided input, then verify that the persisted result is assisted and partially correct, with `hanzi_typing` evidence. They do not claim independent recall or learning mastery. Paste-event testing does not read or overwrite the system clipboard. Browser composition simulation does not validate Microsoft Pinyin's candidate UI or a mobile keyboard; those manual checks remain required.

Run the focused journeys with the pinned toolchain and existing browser prerequisites:

```powershell
cargo test --locked -p zipeek-e2e --test type_hanzi_input -- --test-threads=1 --nocapture
```

The harness builds WASM separately for `/` and `/zipeek/`, records checkpoints/video, and keeps fresh browser state for every scenario. See the [completed record](../../archive-history/completed/2026-11-30.md) for actual execution evidence and limitations.

### Configuration and assessment

The reusable widget is not an exercise or a grader. `TypeExercise` owns a `TypeExerciseOptions` value containing `TypePromptKind`, `TypedAnswerKind`, answer retry policy, and optional hints. The Practice setup screen uses the existing shared `PracticeCheckbox` and a shared typed-callback `PracticeChoice` radio control. Changing answer kind automatically chooses a valid prompt if the old pair would reveal the answer. The selected configuration is stored with the session and validated before dispatch.

The pure `type_assessment` module compares Pinyin in normalized romanization, Chinese headwords in simplified or traditional forms, and English glosses against explicitly listed dictionary gloss alternatives. `ChineseMeaning` currently expects the dictionary headword for the given cue. It is not an AI semantic synonym evaluator. Evidence capability reflects the assessed representation.

`TypePinyin` and the `type-pinyin` exercise ID are removed, not aliased. This follows the development-phase zero-backward-compatibility policy in `AGENTS.md`: practice profiles/sessions saved in the old format need to be recreated. Existing history generated by an older schema is not migrated.
