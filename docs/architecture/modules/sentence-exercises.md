# Sentence exercise architecture

## Written forms and Sentence Bank

`zipeek-core::material` owns checked language and orthography codes, exact written forms, sentence drafts/materials, positive numeric identities, revision-aware collections and derivation keys. A draft has ordered forms in one canonical language, with position zero primary. Generic structural validation does not require Han characters or a particular pronunciation, translation or AI assessment. The current editor and Mandarin capability retain their admission bounds.

The dictionary owns language and orthography registries. The shared writing-profile query reads their current codes and labels. The Sentence Bank editor uses this profile for admission and orthography selection; it supports an optional alternate form. Inspectors render all stored forms with their actual language and orthography. This provides generic storage and presentation, not additional language AI products.

`zipeek-db::sentence_bank` owns shared native/WASM SQL, mutation guards, typed transport, ordered form reconstruction and exact read-back. Creation allocates numeric identities within existing serialized mutations. Duplicate detection checks every form by language, orthography and normalized text; secondary forms cannot silently overwrite another identity. Mandarin normalization is capability-specific; other languages currently use exact-text keys. Search includes alternate forms. Replacement rewrites the complete form collection under revision guards; deletion removes every owned form. See [personal data storage](../../dictionary-data/personal/personal-data-storage.md#sentence-bank-replacement-schema-r845-wip) for current storage and acceptance contracts.

## Assessment and Practice admission

A sentence may be structurally valid without an assessment. The existing explicit Mandarin assessment stores acceptability, Pinyin and English analysis against the primary form. Intended meaning is supplied context, separate from generated translation. Generic pronunciation/translation collections, assessment provenance and alternate-form annotations remain outstanding.

`zipeek-ai-protocol::sentence_assessment` validates supported requests before provider execution. Mandarin accepted output must echo exact source/context and pass content and Unicode scalar occurrence validation. Proposed corrections preserve the source language/orthography, require fresh assessment and never become automatically accepted content. Unsupported language assessment is explicit; the editor can save unassessed forms when its installed dictionary has no implemented assessment capability.

Saved translation, transformation and builder preparation require the existing Mandarin assessment and their own exercise suitability checks. Generic text is not automatically admitted to Mandarin exercises. Vocabulary observations retain distinct Unicode scalar spans for repeated surfaces; grammar evidence uses the reported occurrence. Full language-aware AI capabilities and generic Practice admission remain separate work.

The editor uses reducer-owned state and serialized commands, clears review after form changes, and guards detached requests. Saving remains independent of learning-history consent. Browser OPFS, both deployment base paths and desktop user-flow acceptance remain open; compilation and focused native tests are recorded in the root handoff.

## Ownership

The standalone Sentences route also accepts stable dictionary `entry_id` and optional `sense_id` context. `translation/pages/sentence_translator/dictionary_target.rs` resolves that context using Dictionary's existing detail query, checks sense ownership and the existing target-size limits, and mounts the same Generate workspace. It guards obsolete requests and exposes lookup errors with retry. It does not request inference until the learner submits. Text-based `word`, `pinyin` and `meaning` links remain supported. Canonical dictionary examples and the learner's saved Sentence Bank remain separate.

`zipeek-exercises` owns pure exercise definitions, draft validation and session-domain types. `zipeek-ai` constructs structured prompts, validates bilingual generation and evaluation responses, and handles seeded vocabulary selection and canonical sentence tiles. `zipeek-ai-client` is the HTTP transport. The Yew application orchestrates the configured provider, browser dictionary, rendered question and temporary Practice persistence.

For every supported Practice run, `crates/zipeek-web/src/practice/session_controller/` creates a UUID-backed `PracticeSession` in `practice/session_store/`. The serialized record includes a typed configuration registry (including normalized translation direction), seeded scheduled steps, ISO start/completion timestamps, generated questions and scored outcomes. `practice_generated.rs` generates questions respecting that direction; `pages/practice/local_session.rs` renders, advances, restores and completes them. `pages/practice/generated_session.rs` collects tile selections, calls AI evaluation, and reports scoring to the session host.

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

## Phrase Builder and shared answer slots (R816 WIP)

Phrase Builder is an Advanced vocabulary-based AI-text exercise, separate from Translate Sentence. The structured response contains only the simplified Hanzi phrase, word/particle segments, English cue and distractors. The target must occur in the phrase; segmentation must reconstruct it exactly. Unknown fields (including model Pinyin) are rejected. Dictionary word and character candidates are fetched after validation and resolved into aligned tile readings using the shared dictionary resolver formerly owned by speech recording. Ambiguous exact dictionary readings are omitted. The mapping is conservative but not a guarantee of context-perfect pronunciation.

The pure `zipeek-exercises::phrase_builder` domain owns configuration, seeded tile order, occurrence identity, assembly and terminal assessment. The existing `SentenceWordBank` and `zipeek-core::sentence_tiles` provide click, drag, insert, remove and reorder interactions. Free-form is default; optional fixed slots expose the number of required tiles and grouped slots add spacing at canonical lexical boundaries. Mixed mode keeps the first multi-character segment intact and splits remaining segments into Hanzi. Hanzi, whole-word or mixed tiles, 0/2/4/6/8 distractors, target visibility, dictionary Pinyin and next-tile assistance are configurable. Distractors need not be used. Submission compares the assembled Hanzi with the canonical generated phrase; no AI evaluation request is made. This is not a guarantee that alternate natural answers will be accepted.

Configuration and enriched content are persisted in the existing Practice session; lexical-combination evidence records the reference phrase, assessment and assistance. It is observational rather than independent vocabulary recognition evidence. History displays it on demand. Sentence Builder and tile-mode Translate Sentence also expose optional answer slots without changing their existing assessment. Generated Translate Sentence now uses a strict two-field Chinese/English response and post-validation dictionary-derived Pinyin; saved sentence readings remain intact. Ambiguous longest dictionary matches are not decomposed into guessed shorter readings. Touch-specific drag support, simulator generation and dedicated Phrase Builder browser fixtures remain outstanding. P0 deferred.

Generated and saved-source Sentence Transformation share a strict `TransformationDraft` without Pinyin fields. The saved source reading is copied from the validated sentence, never echoed by the model. New source and bank readings are resolved after structural validation. Empty hints are permitted; bank reading arrays still have exactly one entry per tile.

## Complete the Chat (EX-11, R816 WIP)

Separate from Conversation Practice: each generated instance is one independent utterance and two or three reply choices, selected in Practice configuration. The selected vocabulary and grammar focus are provided to the AI. The structured response includes the correct reply, distractors, translation and contextual explanation. The application validates reply count and distinctness, rotates answer positions deterministically, derives optional speaker Pinyin from dictionary readings, and uses the existing speech and UUID session services. After Check answer, choices are locked and the correct reply, translation and explanation are shown; Continue commits the binary score to the session. Reload before scoring restores the generated exercise, not transient selection or feedback. Structural validation cannot establish semantic uniqueness; real-model linguistic acceptance remains required.

The deterministic `narrative_practice` E2E target covers two replies with a correct answer and three replies with an incorrect answer at both root and hosted base paths, including initial disabled action, reload and option order, feedback, audio-control presence, locked choices and Continue. Its HTTP fixture recognizes the new prompt and enforces the requested distractor count. No live AI or audio playback quality is asserted. Native/WASM compilation and E2E execution are unverified: Cargo is unavailable in the packaging environment.

## Portable authored interaction

Fill Blank and Audio Dictation configuration, check/playback gates and grading now belong to `zipeek-exercises::authored`. Spot the Mistake selection, repair and verdict construction belong to its domain module. Narrative conversation transitions and story grading belong to `ai_narrative`. These states can execute without a manual Practice session; web supplies presentation, speech calls and completion adapters. Existing prompt selection, replay limits, strict final punctuation, attempts, mistakes and practice-only evidence semantics are preserved. Translation/transformation preparation and service orchestration remain separate work.

## Portable sentence preparation and assessment

`zipeek-exercises::sentence_builder`, `listening_choice` and `translation` own their existing option/configuration types. Translation direction resolution preserves explicit choices and alternating mixed ordinals; no serialized direction or option field changes. Sentence Builder and Transformation expose completed-assessment construction from domain state, retaining verdict, attempts, mistakes, zero hints and the existing practice-only evidence semantics. Web hosts feedback and forwards the assessment; it does not independently reconstruct it.

Application's `sentence_material` owns sorted seeded vocabulary sampling and bounded-by-input saved-sentence selection for local translation, including the existing canonical record validation and protocol material preparation. Generated translation and narrative/transformation vocabulary consumers use that common preparation. AI calls, dictionary-reading enrichment, and saved/generated transformation request orchestration remain web-owned. This foundation is useful without an AI Tutor session; no Tutor-specific runtime or generated-media feature has been added.


## Shared pointer sorting and review (R818 WIP)

`zipeek-ui::interaction::pointer_sort` owns pointer capture, gesture threshold, insertion geometry, preview and cancellation. The word bank consumes drop intent and delegates to existing Core ordering operations. The pool is fixed-order, reserves occupied tile positions, and accepts returned answer tiles. The Practice review slot owns responsive reserved presentation and local/AI waiting states, not evaluation or scoring. Translation, transformation, phrase and sentence builders use it; other review consumers remain to migrate. Application owns bounded validation retry policy, driven by the Exercises preference; the Web generation future remains under existing cancellation and persistence fencing. Earlier failures are summarized only on final failure. Transport retries remain deferred.

## Material planning and Sentence Builder interaction (R818 WIP)

`MaterialCapability::Authored` and `PreparationKind::Authored` classify the four built-in sentence exercises without requiring lexical filters or a saved sentence snapshot. Material launch and saved-session validation share the preparation plan. Narrative material exposes its grammar selection separately from Transformation. `GrammarMaterialEdit` owns edits to these groups, while existing serialized profile and per-exercise configuration fields retain replay inputs. No storage schema migration is required. Web's `setup/material/` owns the sentence collection and grammar presentation; only one grammar picker is mounted at once to preserve unique accessibility IDs.

Builder and compact word-bank presentations omit visible tile reorder buttons; guided standalone translation retains them while editable. Drag/drop, click placement and keyboard arrow reordering remain supported. Sentence Builder options add opt-in tile placement pronunciation and sentence playback in final feedback, both disabled by default in older saved options. Tile audio starts only after a valid new placement, not during pointer motion or reordering. The scoped playback hook tracks and cancels only its own speech ticket. Full sentence playback is unavailable before final assessment or during a retryable incorrect response. Authored prompts and deterministic grading remain unchanged. Compile and browser verification are outstanding.
