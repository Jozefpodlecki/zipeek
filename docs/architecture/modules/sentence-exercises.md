# Sentence exercise architecture

## Material-centric Practice and Sentence Bank foundation (R816 WIP)

`zipeek-core::material` now owns shared sentence drafts, accepted linguistic content, sentence and sentence-set identifiers, revision-aware ordered collections, the existing structured sentence analysis model and versioned derivation keys. The `zipeek-ai-protocol::sentence_analysis` public interface continues to expose the shared analysis types and validate its existing wire response. The existing ten-field analysis schema is unchanged.

`zipeek-exercises::material` owns source selection and pure material planning. Every exercise definition declares its material capability. Translation and transformation can be planned from vocabulary or saved sentences; other existing exercises retain their lexical preparation path. Mixed plans require both sources where applicable. Preparation services and assessment authority are separate. The existing draft maps to the current generated-from-vocabulary path, and the legacy fixed-session planner and Practice setup readiness consume the material plan. Existing profile/session representations, active-session host, scoring and progress UI are unchanged. This is not yet a saved-sentence source selector or material resolver.

`zipeek-ai-protocol::sentence_assessment` defines a versioned structured acceptability request. Accepted output must echo the submitted text and intended meaning, contain Pinyin and structurally validated analysis. Needs-context, needs-correction and invalid responses are distinct from accepted content. A proposed correction is a new draft, never an automatically accepted replacement. AI linguistic judgement is advisory; structural checks cannot establish naturalness or semantic accuracy independently. The current vocabulary analysis contains unique observations rather than an occurrence-indexed segmentation.

`zipeek-ai-protocol::saved_sentence_exercises` prepares a translation from validated content using the existing canonical word-bank validation, without a generation request. The current 3–16 tile, text-length and nonempty vocabulary-observation constraints still apply. Unsuitable sentences produce typed preparation errors. Translation assessment may still require AI. The saved transformation protocol binds a request to the original sentence, reading and grammar pattern, accepts a validated challenge or an explicit incompatible-pattern result, and rejects replacement originals. It does not yet provide persistent caching, automatic retries or runtime dispatch.

The follow-up persistence checkpoint introduces six additive personal database tables and a shared typed repository contract in `zipeek-db::sentence_bank`. Both browser OPFS and desktop DuckDB service adapters are connected. Canonical assessed sentences, revision-bound analysis, vocabulary and grammar observations, and named ordered Sentence Sets are persisted together through guarded transactions. This does not yet invoke AI at runtime or expose the editor, saved-material source selector, persisted material snapshots, transformation cache or Practice dispatch. The existing Practice profile/session formats and active UI remain unchanged. See [personal data storage](../../dictionary-data/personal/personal-data-storage.md#sentence-bank-persistence-r816-wip) for persistence details, backup limitations and verification status. Existing learner data and Icon Pairs are untouched. Native regression cases are authored; compilation, formatting, DuckDB execution, provider integration, browser tests and Docs regeneration are pending.

## Ownership

`zipeek-exercises` owns pure exercise definitions, draft validation and session-domain types. `zipeek-ai` constructs structured prompts, validates bilingual generation and evaluation responses, and handles seeded vocabulary selection and canonical sentence tiles. `zipeek-ai-client` is the HTTP transport. The Yew application orchestrates the configured provider, browser dictionary, rendered question and temporary Practice persistence.

For every supported Practice run, `crates/zipeek-web/src/practice/session_controller.rs` creates a UUID-backed `PracticeSession` in `practice/session_store/`. The serialized record includes a typed configuration registry (including normalized translation direction), seeded scheduled steps, ISO start/completion timestamps, generated questions and scored outcomes. `practice_generated.rs` generates questions respecting that direction; `pages/practice/local_session.rs` renders, advances, restores and completes them. `pages/practice/generated_session.rs` collects tile selections, calls AI evaluation, and reports scoring to the session host.

The generated sentence model is **Chinese + English only**. The model does not provide pinyin, solution indices or tiles. Zipeek derives canonical tiles and validates reconstruction, including duplicate-word handling. The browser exposes `data-solution-order` and first/last flags for deterministic interaction testing. This is not a language-quality oracle or a guarantee of context-perfect segmentation.

The former `#/practice/translation` and other dedicated Practice exercise URLs are intentionally removed. The public `#/sentences` route is the unified Translate, Generate and Analyse workspace, separate from scored Practice. The former `#/translate-sentence` route redirects to it. Generate selects dictionary vocabulary or an explicit grammar subset, requests a Chinese example, then uses the same structured translation and dictionary verification pipeline as the other modes. Sentence-level pinyin is displayed only when the returned vocabulary readings cover the Chinese text in order.

## Persistence and limitations

In-progress UUID Practice records live under `zipeek.practice.session.v1.*` in browser localStorage. They are temporary and support resumption. Finishing a run removes its record, while the results screen explains that there is no durable learning-history writer. The app's private DuckDB/OPFS work is not yet an authoritative outcome store. AI evaluation can be inaccurate and does not independently certify a translation.

## Tests

Local AI generation and evaluation in the UUID-backed exercise use the realtime transport described in [AI server](ai-server.md#sentence-practice-realtime-transport). Its component keeps tile selection and evaluation state in one reducer. Clear becomes Cancel evaluation while a request is active; cancellation clears the answer without recording an outcome. Navigation cancels in-flight evaluation and generation. Model responses are fully accumulated and validated before entering domain or scoring state. Other providers retain HTTP, and the standalone free-text translator is outside this change.

- Pure/unit tests near `zipeek-ai` generation and `crates/zipeek-web/src/practice/session_store/mod.rs` cover sampling, persisted direction, outcomes and Endless handling.
- `crates/zipeek-e2e/src/harness/ai_fixture.rs` is the deterministic Rust API fixture.
- `crates/zipeek-e2e/tests/translation_fixture.rs` tests generation, tile assembly, progression and interruption; `ai_learner.rs` is optional and requires LM Studio or a compatible provider.
- `crates/zipeek-e2e/tests/translation_realtime.rs` tests the actual AI server WebSocket transport with a deterministic backend at root and Pages. It does not load a GGUF model. Execution evidence is recorded separately in CURRENT and completed history.

Implementation detail and acceptance status: [current state](../../project-management/current.md), E2E.


## Practice generated translation: state ownership and R608 boundary

The generated Practice translation path owns answer ordering and evaluation in `pages/practice/generated_session/translation.rs`; image-vocabulary loading and answer state live in its sibling `image.rs`. These are different independently mounted components. The current source does **not** implement the prospective R608 audio-only prompt and free-text response policy; see [Knowledge Points](../../learning-practice/pedagogy/knowledge-points.md). An AI evaluation presently returns sentence-level accuracy, feedback and suggested translation, not validated per-entity/per-dimension evidence. Dismissing a pending UI result is not a transport cancellation. Historical extraction notes are in release engineering history.
