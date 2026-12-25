# Practice vocabulary selection and admission

This article owns the current selection and preparation contract. [Session setup](practice-session-builder.md) owns the learner workflow; [exercise catalogue](../../dictionary-data/schema/exercise-catalogue.md) owns catalogue metadata; [session persistence](../../architecture/modules/practice-session-storage.md) owns durable state. Source presence is not runtime acceptance.

## Ownership and admission

- `zipeek-services/src/dictionary/queries/catalogue.rs`: `ExerciseCatalogueRepository::load` queries and decodes the catalogue, rejects duplicate codes and shares records through `Rc<Vec<_>>`. `find` is optional discovery; `require` returns a typed missing-definition error. Its derived default is an empty repository, not a successful database load.
- `zipeek-application/src/practice/session/requirements.rs`: `SessionRequirements` projects material plans and active variants into service and graphic requirements for draft/launch and saved sessions. Enabled records must match compiled material capability, verdict authority, session host and preparation kind. Unsupported values are errors. The debug test exercise bypasses material checks. This projection is not proof of live provider availability or adequate material.
- `zipeek-application/src/practice/session/launch.rs`: `SessionLaunchRequest::new` checks supported local session, material plan, recall/acquired support, draft and typed options, matching tolerance (0–2), dictionary selection validity and length. Endless starts with three rounds; fixed length uses resumable rounds. `prepare` constructs a session with seed, vocabulary and optional sentence snapshots, then configures it. Live repository preparation is separate.

## Source composition and loading

`zipeek-services/src/practice/selection.rs` owns `VocabularySelection`, constructed from saved session vocabulary or parsed query. Missing selection is a typed error; repository failures propagate. The two loading paths differ:

| Source | `load_exact` | `load_for_quiz` |
| --- | --- | --- |
| Explicit IDs | Eligible selected words | Same |
| Dictionary filters | Exact eligible pool | Seeded dictionary sample, limit 128 |
| Union | Explicit words plus exact dictionary pool excluding explicit IDs | Explicit words plus bounded dictionary sample excluding explicit IDs |
| Filter collections | Eligible intersection | Same |

Union deduplicates by word ID and sorts by ID. `quiz_candidates` partitions union results into explicit and dictionary groups, applies dictionary filters only to the latter during quiz projection, and sorts combined candidates by ID. `load` applies shared distinctness after quiz loading. The sample limit does not bound explicit selections or total union size.

## Ranked Type, Character Builder and Word Mosaics

`zipeek-web/src/practice/session_ui/vocabulary_exercises/round.rs` constructs `VocabularyRequest` from the current step instance seed and selection. It counts each vocabulary identity at most once per prior assessed step, ignoring invalid IDs, non-vocabulary evidence and other outcome kinds. These counts are assessment history, not presentation exposure.

`zipeek-exercises/src/vocabulary_round/sampling.rs` filters by exercise suitability, sorts by ascending count, then deterministic rank, then word ID. Rank mixes the full 64-bit seed and word ID with wrapping arithmetic, xor shifts and fixed multipliers. `selection.rs` rejects empty trimmed simplified text, Pinyin or first English gloss; distinctness uses trimmed simplified text and, for Mosaics, lowercased first gloss. First gloss is the text before `|`; concise prompt meaning additionally splits at `;`. The ranked path truncates only after distinctness, to 128 candidates.

`preparation.rs` checks suitability again and returns `InsufficientVocabulary { found, needed }` when width is inadequate (or zero). Type delegates suitability to typed assessment; Character Builder adds no option-specific word filter; Mosaics uses Unicode scalar length, with 0 unrestricted and 4 meaning four or more. Minimum width is one for Type and Character Builder, or the configured pair count for Mosaics. Ranked preparation chooses index zero; ordinary preparation uses seed modulo candidate count. Character Builder retains the pool in an `Rc`; Mosaics selects consecutive entries with wraparound. This is not a session-wide cache.

## Session transitions and evidence

`zipeek-application/src/practice/session/transitions.rs` requires matching current step ID, no prior outcome and Ready state for completion. Invalid scores, invalid assessments and Skipped submitted through `complete` are rejected. `skip_current` is a separate transition and can skip a non-ready step. Both advance the checked revision and current index, extend endless planning and queue generation with argument 3. `start_current` stamps a ready, previously unstarted step; skip also stamps start and finish times. A timestamp alone therefore cannot establish actual presentation. Persisted outcomes and presentation exposure must remain distinct.

## Verification and outstanding work

The sampling module includes a regression asserting repeatability and sensitivity to high seed bits. It does not establish population completeness, exposure fairness or runtime performance. Catalogue and workflow regression modules exist in Exercises and Application; their execution is not established here. TODO-10 retains exact live admission, cache identity/lifetime, bounded refill, presentation and cross-session exposure, other exercise paths and quantitative performance acceptance. The exact ranked path reads the full eligible population per preparation; 128 bounds the final candidate list, not database reads or peak memory. No new cache, refill or exposure policy is approved by this article.

## Shared material priority

[Adaptive material selection](learning-practice/practice/material-selection.md) owns reinforcement, evidence versus exposure, allocation, cache defaults and presentation fencing. Existing feature-specific eligibility remains mandatory. See the current source handoff for implementation and acceptance limits.
