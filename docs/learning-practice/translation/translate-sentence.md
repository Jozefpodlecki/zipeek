# Sentence translation: utility and Practice exercise

Zipeek has **two different translation experiences**. They share Settings-owned AI endpoint and model configuration but do not share scoring semantics.

## Translate a supplied sentence

`#/sentences` (with Translate, Generate and Analyse modes) accepts text authored by the learner and provides a model-generated translation, including optional analysis where supported. It is a utility, not a scored Practice question. Source input limits, direction controls and cancellation/error handling are owned by the translator page and AI client. Do not count its requests as Practice results.

The compact utility uses a language swap control, contextual model-configuration warning and submit-action shortcut tooltip. Source counts are disclosed near the UTF-16 input limit. Generate uses three freely navigable subtabs: Vocabulary, Grammar and Generate. The vocabulary catalogue shows up to twenty matching cards after a 200ms debounce, with an owned timer and revision-checked responses. Up to five distinct written target words may be selected; choosing a different sense of the same written word replaces that target. The grammar catalogue uses the verified course repository, semantic icons, compact removable badges, authored structures and examples, search across the existing category/function metadata, a selected-only filter and paginated cards. Unenriched entries retain their existing titles and examples. Both catalogues have bounded internal scrolling and retain search state across subtabs. The final tab contains a summary, typed complexity and the existing generate action; generated text, analysis and errors appear only on that tab. Tab changes do not invalidate the request or configuration. Editing the configuration invalidates obsolete results. At least one word or selected grammar pattern is required. Each request uses every selected vocabulary word and one of the selected grammar patterns as an alternative; output validation requires every target spelling to occur, not proof of grammatical correctness. Practice retains its compact autocomplete and independent generation contracts. No database changes are required.

## Sentence Translation in Practice

Under Practice -> Advanced, select **Sentence Translation** as the only exercise, select a vocabulary source, translation direction (Chinese to English, English to Chinese, or Mixed) and five, ten or Endless questions. The launch creates a UUID-backed record at `#/practice/session/<id>`; it does not require AI model or endpoint fields inside the exercise.

Generated questions use a seeded sample of at most ten distinct eligible source words. The generation prompt and structured schema request only a Chinese sentence and English translation. After validation, the web application resolves Pinyin from dictionary word and character candidates. If a reading cannot be established for every Hanzi, the complete sentence hint is omitted. Saved sentence readings remain unchanged. Zipeek validates the response, constructs the ordered answer and shuffled word bank, and persists the generated instance. Repeated words retain distinct occurrence identities. The UI exposes stable tile IDs for interaction, with optional boundary hints; it does not expose canonical answer positions. Deterministic browser tests use their own fixture answer and visible tile text. These checks do not certify linguistic quality.

The learner assembles the translation, submits it for AI evaluation and sees feedback before advancing. Fixed runs stop at five or ten questions; Endless continues until explicitly finished. Reload and navigation can restore saved unfinished questions. Completion removes the temporary record and explains that results are not durably retained.

## AI and privacy

Local AI (`local-gguf`) uses `/v1/realtime` WebSockets for generation and evaluation in the UUID-backed Practice exercise. Other providers retain HTTP. The application waits for a complete, validated response before showing tiles or evaluation feedback. During evaluation, Cancel evaluation closes the request and clears the answer without scoring; a transport failure offers retry. This does not change the free-text translation utility. See [transport ownership and limits](../../architecture/modules/ai-server.md#sentence-practice-realtime-transport).

Settings -> AI stores the endpoint (`ai_url`) and model (`ai_model`) in the consolidated preferences document (`zipeek.preferences.v1`). The optional API key is held in tab memory, not persisted. Requests go from the learner's browser to the chosen provider and require compatible CORS and transport security. Do not place an administrator API secret in a public browser deployment.

The inspected but browser-unverified source includes an unverified opt-in Practice-outcome writer and recording preference; browser acceptance and portable export are pending. The personal OPFS/DuckDB facilities are not an exercise-outcome store. See [personal data](../../dictionary-data/personal/personal-data-storage.md) and [technical boundary](../../architecture/modules/sentence-exercises.md).

## Implementation and tests

- Translation utility: `crates/zipeek-web/src/translation/pages/sentence_translator/`.
- Generated Practice translation runs through the resumable session host. The unused older standalone generated page and its root session providers have been removed.
- Persisted Practice: `crates/zipeek-web/src/practice/session_controller/`, `practice/generated/`, `practice/session_store/mod.rs` and `practice/session_ui/`.
- AI config and request clients: `crates/zipeek-web/src/platform/ai/`, `crates/zipeek-browser/src/ai_configuration.rs`, `crates/zipeek-browser/src/text_socket.rs` and `crates/zipeek-ai-client/`.
- Deterministic HTTP and actual server-backed realtime Chrome tests: `crates/zipeek-e2e/tests/translation_fixture.rs` and `translation_realtime.rs`. `ai_learner.rs` is optional live-model acceptance.

See [current validation](../../project-management/current.md) before claiming the latest Practice integration is browser-verified.

## Optional answer slots (R816 WIP)

Tile-mode Translate Sentence can optionally display the required tile count through shared answer slots. The existing translation directions, saved-sentence preparation and AI assessment remain unchanged. Phrase Builder uses the same interaction component with a separate deterministic assessor and dictionary-only reading enrichment.


## Generation configuration ownership

Application Practice owns the existing `SentenceTarget`, `SentenceComplexity`, five-target limit and `TargetVocabulary` selection policy. Selecting a different definition of the same Hanzi replaces the existing slot; selecting that exact target again removes it. Full selections still allow replacement. Invalid or over-limit targets cannot enter the configuration. Web retains dictionary acquisition, effect/service identity, prompt generation and presentation; serialized target fields and exercise defaults are unchanged.
