# Personal-data storage: implemented state and proposed database

## Current authority

The [Sentence Bank relational storage](sentence-bank-storage.md) article owns the current sentence-specific physical schema; the [core material contract](../../architecture/modules/core-material.md) owns portable validation. The historical and proposed learning-storage material below is not a substitute for those contracts.

The packaged dictionary is read-only in production. Personal learning, Word Sets and Sentence Bank use separate writable storage. Browser preferences, exclusions and temporary Practice sessions use localStorage; Word Sets use the personal repository. See [learner storage](../personal/personal-data-storage.md) for keys and UI policy, and [repository lifecycle](personal-repository-lifecycle.md) for execution and recovery contracts.

## Active relational learning schema

`crates/zipeek-db/src/learning/schema.rs` owns the shared initialization and erase SQL. The current schema includes `learning_events`, `learning_attempts`, `learning_observations`, `learning_games`, `learning_study_sets`, `learning_recognition`, `learning_analysis_sources`, `learning_analysis_checkpoints` and the material progress tables described below. The separate acquisition initializer creates `material_acquisitions`. The event payload is authoritative evidence; normalized rows and recognition projections are derived during recording. Source presence does not establish browser durability or pedagogical acceptance.

## recognition evidence table (approved WIP, not activated)

The user explicitly approved a dedicated recognition-evidence table and Rust/WASM
adapter on 2026-11-12. The WIP adapter is implemented in
`crates/zipeek-db/src/wasm/recognition_history/mod.rs` and uses the existing personal OPFS
DuckDB file, the same exclusive Web Lock, and the existing DuckDB-WASM bridge.
The table is created lazily on the first explicit append:

```sql
CREATE TABLE IF NOT EXISTS recognition_evidence (
    attempt_id VARCHAR PRIMARY KEY,
    evidence_json VARCHAR NOT NULL
);
```

The versioned JSON payload includes `schema_version: 1`, `attempt_id`, a single
`character`, session `session_id` and `completed`, `occurred_at_utc_ms`,
`timezone_iana`, `timezone_offset_minutes`, `local_date`, `mistake_allowance`
(0, 1 or 2), `evaluator_id`, `assessment_version`, `correct`, `assisted`, and
`format` (tagged object: `independent_recall`, `validated_choice` with
`validation_id`, or `supporting_only`). The adapter rejects inconsistent
identities, invalid fields, oversized records/batches and conflicting duplicate
IDs. It inserts an entire batch in a transaction, checkpoints, reopens the
database and verifies the exact stored JSON by attempt ID. Exact-match retries
are idempotent. `PersonalLearningHistory::erase` executes the shared `ERASE` statements in a transaction. Those statements do not name `recognition_evidence`; do not assume this separate table is cleared by history erasure.

The API provides `PersonalRecognitionHistory::append_verified` and `read_all`.
The latter is bounded to two million records and is intended for replay and
verification, not repeated per-render dashboard queries. Aggregate SQL and
pagination will be needed before high-volume dashboard adoption.

**Not activated:** This adds neither opt-in collection wiring nor a production
`RecognitionEvent` serializer, browser worker, `/stats` UI or authoritative
acquisition projection. The personal DuckDB migration is additive and lazy;
existing `practice_sessions` records remain untouched until the user explicitly
requests deletion. Browser transaction/OPFS/restore/consent acceptance is
pending; do not treat source-level tests as durability proof.

## Design gates before adoption

1. Implement the approved session-first scored observations in a personal DuckDB with explicit recording consent; finalize opt-in defaults and raw audio/text retention before production collection.
2. Select versioned vocabulary identity keys that remain valid when the read-only dictionary changes; generated integer WordIds alone are not portable.
3. Define append-only attempt semantics, stable exercise/step IDs, schema versions, deletions, backup/import/rollback and a quota/retention policy.
4. Prove write, checkpoint, restart, cross-tab lock, failure recovery, export/import and corruption handling in real browsers for the approved DuckDB-WASM package.
5. Only after durable-write verification, show a success confirmation; when disabled show a privacy notice, and on real write errors show an explicit failure.

The remaining gates are requirements, not claims of deployed behaviour.

## Approved pedagogical eligibility requirements (acceptance outstanding)

Persist Practice sessions as the evidence authority; derive attempt and skill observations linked to their original session/step, normalized word/Hanzi IDs, exercise kind, HSK/category labels and assessed grammar point. The approved eligibility floor is **seven distinct active local calendar days**, **at least ten qualifying scored encounters over three or more distinct Practice sessions**, a per-session counting cap, and separately successful evidence for recognition, listening, assessed speaking and sentence use. The per-session cap, exact modality thresholds, learner timezone policy and audio privacy/retention remain undecided; never grant mastery automatically on the tenth encounter. Inject a test clock so E2E can advance dates without altering the OS clock. Preserve a distinct irreversible grammar course-completion record once all required grammar-point assessments pass. See [learning evidence](../../learning-practice/practice/learning-evidence.md) and [future Courses spec](../../learning-practice/courses/courses-mosaic.md).

## personal Word Set schema

The writable personal schema adds `word_set_repository` (activation marker), `word_sets` (stable identity, ordered name and optional course source) and `word_set_members` (unique set and dictionary reading ID). Repository writes validate the complete replacement and expected prior snapshot within a transaction. An active empty repository is distinct from an inactive repository. The dictionary artifact schema is unchanged.

Derived material progress: `learning_material_progress` holds per-set learned/total counts and dictionary membership fingerprint; `learning_material_progress_dirty` holds typed changed identities; `learning_material_progress_state` guards projection publication with a revision. These are rebuildable from recognition and immutable dictionary membership, not independent learning evidence.
