# AI narrative Practice exercises

## Scope

Story Builder, Reading Comprehension, and Conversation Practice are AI-generated, resumable Practice exercise types. They reuse the configured Local Llama or LM Studio provider and the selected Practice vocabulary source. No personal history or learning evidence is sent to the model.

## Setup and limits

- Story Builder: a coherent multiline passage with **a requested 5 to 10 complete Chinese sentences**, selectable in Practice setup. Default: 7. The sentences must be kept in their authored order, with a requested 2 to 6 single-span gaps and a unique answer for every gap. The word bank contains those answers plus plausible distractors.
- Reading Comprehension: an article or story with **a requested 5 to 10 complete Chinese sentences**, selectable in Practice setup. Default: 7. AI chooses whether to ask about the main idea, a character's action, or circumstances, returning three distinct options and one answer index.
- Conversation Practice: **5 to 10 dialogue turns**, configured separately. Default: 7. Each turn presents an AI-authored utterance and three candidate replies. The first experimental implementation generates a coherent fixed dialogue plan rather than branching dynamically based on every learner response.
- Grammar focus: the setup offers automatic grammar selection or a selected subset of database-backed grammar patterns. It is passed to the generator as a generation instruction; semantic grammatical accuracy is not automatically verified.

The configured passage sentence count is *not* the number of exercises in the Practice session. One generated passage constitutes one scheduled exercise. The saved instance contains an ordered `sentences` array and is checked for playability both at generation time and on reload; requested count deviations are warnings.

## Recoverable generation deviations

Playable count differences are warnings, not failed exercises. Actual narrative length must remain between one and sixteen sentences or turns, and Story Builder must retain one to six valid gaps with a distractor. Invalid answer references, malformed responses and unusable content remain blocking. Optional missing pinyin does not block play; gap pinyin is hidden before submission. Failed generation exposes always-visible diagnostics and the available model completion (bounded to 32 KiB, with configured API key redaction); retry or skip clears the previous response.

## Dictionary-derived pronunciation

Story, reading and conversation generation schemas accept Chinese content without Pinyin. After structural validation, the web generator requests dictionary reading candidates for the whole passage in one repository call (at most two SQL queries), then resolves each sentence or speaker utterance independently. Story gaps are restored for lookup, and the existing display masks the corresponding syllables before submission. Missing or ambiguous readings suppress the entire affected line; dictionary failures are logged and do not prevent otherwise valid exercise play. The persisted exercise structure and scoring are unchanged. Rebuild the AI server and web client together because the response schemas have changed.

## Trust and scoring

All model responses are untrusted. The parser rejects unknown fields, missing text, invalid answer indices, duplicate choices, malformed story gaps, oversized passages and mismatched exercise kinds. The server-generated answer key, rather than a second model judgement, determines the learner's result. This is automated answer-key grading, not verified reading proficiency or pedagogical mastery. The question's factual answerability and stylistic quality still require model-backed human acceptance tests.

The current conversation prototype advances along a pre-generated plan even when the learner selects a different reply. Adaptive branching, answer explanations before leaving the step, generated-content caching, and real provider acceptance tests are outstanding work, not implemented claims.

## Acceptance

- Build `zipeek-exercises`, `zipeek-web` and the WASM target with `--locked`.
- Test all six passage sizes from 5 to 10 sentences, invalid and duplicate word-bank entries, three-option answer validity, and 5 to 10 dialogue turns.
- Exercise setup, resume, failure/retry, session scoring and statistics against both browser OPFS and Tauri persistence.
- Test a genuine Local Llama GGUF and LM Studio provider with long-form response constraints, including invalid JSON and generation-time cancellation.
- Verify layout, keyboard access and theme contrast on narrow and desktop displays.
