# Sentence exercise architecture

## Ownership

`zipeek-exercises` owns pure exercise definitions, draft validation and session-domain types. `zipeek-ai` constructs structured prompts, validates bilingual generation and evaluation responses, and handles seeded vocabulary selection and canonical sentence tiles. `zipeek-ai-client` is the HTTP transport. The Yew application orchestrates the configured provider, browser dictionary, rendered question and temporary Practice persistence.

For every supported Practice run, `crates/zipeek-web/src/services/practice_launch.rs` creates a UUID-backed `PracticeSession` in `practice_session_store/mod.rs`. The serialized record includes a typed configuration registry (including normalized translation direction), seeded scheduled steps, ISO start/completion timestamps, generated questions and scored outcomes. `practice_generated.rs` generates questions respecting that direction; `pages/practice/local_session.rs` renders, advances, restores and completes them. `pages/practice/generated_session.rs` collects tile selections, calls AI evaluation, and reports scoring to the session host.

The generated sentence model is **Chinese + English only**. The model does not provide pinyin, solution indices or tiles. Zipeek derives canonical tiles and validates reconstruction, including duplicate-word handling. The browser exposes `data-solution-order` and first/last flags for deterministic interaction testing. This is not a language-quality oracle or a guarantee of context-perfect segmentation.

The former `#/practice/translation` and other dedicated Practice exercise URLs are intentionally removed. The public `#/sentences` route is the unified Translate, Generate and Analyse workspace, separate from scored Practice. The former `#/translate-sentence` route redirects to it. Generate selects dictionary vocabulary or an explicit grammar subset, requests a Chinese example, then uses the same structured translation and dictionary verification pipeline as the other modes. Sentence-level pinyin is displayed only when the returned vocabulary readings cover the Chinese text in order.

## Persistence and limitations

In-progress UUID Practice records live under `zipeek.practice.session.v1.*` in browser localStorage. They are temporary and support resumption. Finishing a run removes its record, while the results screen explains that there is no durable learning-history writer. The app's private DuckDB/OPFS work is not yet an authoritative outcome store. AI evaluation can be inaccurate and does not independently certify a translation.

## Tests

Local AI generation and evaluation in the UUID-backed exercise use the realtime transport described in [AI server](ai-server.md#sentence-practice-realtime-transport). Its component keeps tile selection and evaluation state in one reducer. Clear becomes Cancel evaluation while a request is active; cancellation clears the answer without recording an outcome. Navigation cancels in-flight evaluation and generation. Model responses are fully accumulated and validated before entering domain or scoring state. Other providers retain HTTP, and the standalone free-text translator is outside this change.

- Pure/unit tests near `zipeek-ai` generation and `crates/zipeek-web/src/services/practice_session_store/mod.rs` cover sampling, persisted direction, outcomes and Endless handling.
- `crates/zipeek-e2e/src/harness/ai_fixture.rs` is the deterministic Rust API fixture.
- `crates/zipeek-e2e/tests/translation_fixture.rs` tests generation, tile assembly, progression and interruption; `ai_learner.rs` is optional and requires LM Studio or a compatible provider.
- `crates/zipeek-e2e/tests/translation_realtime.rs` tests the actual AI server WebSocket transport with a deterministic backend at root and Pages. It does not load a GGUF model. Execution evidence is recorded separately in CURRENT and completed history.

Implementation detail and acceptance status: [current state](../../project-management/current.md), [E2E](../../archive-history/audits/e2e.md).


## Practice generated translation: state ownership and R608 boundary

The generated Practice translation path owns answer ordering and evaluation in `pages/practice/generated_session/translation.rs`; image-vocabulary loading and answer state live in its sibling `image.rs`. These are different independently mounted components. The current source does **not** implement the prospective R608 audio-only prompt and free-text response policy; see [Knowledge Points](../../learning-practice/pedagogy/knowledge-points.md). An AI evaluation presently returns sentence-level accuracy, feedback and suggested translation, not validated per-entity/per-dimension evidence. Dismissing a pending UI result is not a transport cancellation. Historical extraction notes are in [release engineering history](../../archive-history/audits/release-engineering-review-history.md).
