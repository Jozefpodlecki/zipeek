# Personal learner data and storage

## Icon Pairs game evidence (R816 WIP)

New completed Icon Pairs rounds carry individual observations in the existing `learning_games.result_json` payload, with the same game ID and recording identity. Historical aggregate-only records remain readable as aggregate evidence, not inferred per-word results. The validated detailed payload records the pair identity, outcome and mistakes; optional recording consent remains in force. No SQL schema, knowledge-ledger projection or mastery scoring changes. Older application builds may not understand the new detailed payload. Native and browser acceptance remain outstanding.

## Sentence Bank persistence (R816 WIP)

The shared additive schema lives in `zipeek-db/src/sentence_bank/schema.sql`. Personal database initialization now creates the six relational tables below without dropping or rewriting existing history or collections. Browser access also initializes these tables on demand. No dictionary database changes are required.

| Table | Ownership |
| --- | --- |
| `sentences` | Canonical text, conservative duplicate key, intended meaning, origin, revision and timestamps |
| `sentence_sets` | Named revisioned collections |
| `sentence_set_members` | Ordered many-to-many membership |
| `sentence_analyses` | Revision- and schema-bound assessment, Pinyin, translation, difficulty and other analysis fields |
| `sentence_vocabulary` | Ordered lexical observations from the existing analysis contract |
| `sentence_grammar` | Ordered grammar observations and source evidence |

The common typed query/mutation plans, SQL and checked wire conversions live under `zipeek-db::sentence_bank`. Browser `PersonalSentenceBank` uses the same personal database, exclusive storage lock, checked transaction, checkpoint and reopened read-back as existing learning persistence. Native `NativeSentenceBank` runs guarded transactions on the existing serialized desktop personal connection, with transactional and post-commit read-back. `DatabaseService::sentence_bank_query` and `sentence_bank_mutate` select the runtime-specific adapter; the Tauri commands accept typed requests, never caller-supplied SQL. Each record is structurally revalidated against the shared core material contracts at write and read boundaries. The application now connects the existing AI assessment runtime to the shared editor; persistent provider/model provenance is not yet stored, and structural validation alone cannot prove that a sentence has been reviewed by AI.

Insert and optional initial set membership are atomic. Set updates require the expected revision, an exact next revision and existing unique member IDs; membership is ordered, with at most 1,000 members per set and 250 sets. A canonical sentence may belong to multiple sets. The dedicated `AttachSentence` mutation appends existing content without replacing its analysis; it checks both revisions, capacity, duplicate membership and read-back atomically. Removing a set retains the sentences; deleting a sentence removes its analysis, observations and memberships, advancing affected collection revisions. The repository enforces references with transaction guards and checked read-back rather than introducing physical foreign keys into the existing DuckDB mutation pattern. Duplicate detection collapses runs of whitespace and normalizes equivalent terminal ASCII/Chinese sentence punctuation, retaining the actual submitted text. Different intended meanings of the same canonical sentence do not create duplicate records. Sentence search is bounded and supports Hanzi, Pinyin and English translation; set reads are ordered. The current analysis contract has unique lexical observations, not character-offset occurrences. Only variable-length insight lists use serialized structured values within the analysis row; vocabulary and grammar are relational.

Sentence saving is independent of learning-history recording consent. History and progress erase statements are unchanged and retain Sentence Bank rows. Full personal data reset removes them with the existing personal database. Whole-database snapshot exports naturally contain these tables after initialization; the separate Word Sets backup format and Sentence Bank import/restore are not yet extended. Profile Sentence Sets, manual assessment and saving from Sentences now use the same editor and persistence service; set maintenance, editing saved text, bank-wide search, cached transformations, occurrence-indexed segmentation, provider/model provenance and Practice integration remain outstanding. Native regression cases cover schema idempotence, round-trip, shared membership, stale edits, duplicate prevention, search, delete semantics, rollback and history preservation; Rust, native DuckDB, browser and desktop runtime tests remain unexecuted in this packaging environment.

See [sentence exercise architecture](../../architecture/modules/sentence-exercises.md#material-centric-practice-and-sentence-bank-foundation-r816-wip).

## Existing browser storage

Zipeek uses a generated read-only DuckDB dictionary and separate learner-owned browser storage. The dictionary must not be described as the writable destination for learning results.

- `zipeek.preferences.v1`: consolidated appearance/character preferences, explicit default-off Practice-history recording consent (`learning_history_enabled`), independent typed `tts_provider` and `stt_provider` preferences, and non-secret AI endpoint/model configuration. Automatic speech fallback does not write these preferences. The optional AI API key is memory-only.
- `zipeek.user_word_sets.v1`: editable personal Word Sets. Courses ownership is stored separately as material-set references in the personal database; current Word Set records have no course source field.
- `zipeek.excluded_words`: vocabulary exclusions.
- `zipeek.crosswords.rotation.v1`: optional browser-local crossword variety history. Contains the 100 most recently used distinct Hanzi answers with usage sequence/count and the 10 most recent puzzle word lists and session IDs; assists seed selection but does not change restored crossword solutions or Practice learning evidence. Separate from `zipeek.crosswords.v5.<session-id>` puzzle snapshots. This key is not included in Word Set personal-data exports.
- `zipeek.practice.session.v1.<uuid-v7>`: temporary session JSON containing one configuration per exercise type, ordered step instances with ISO start/finish timestamps, and session lifecycle timestamps. Finished records are removed after successful optional learning-history handling. Existing records with an incompatible JSON shape are not migrated; they fail current-session validation and must be cleared explicitly if they block new sessions.

The Settings Data & Storage panel supports a versioned JSON personal-data backup/import for Word Sets and exclusions, plus selective deletion. This does **not** imply backups include temporary Practice records or an authoritative learning-history database. Existing importer validation and deletion confirmation remain application features.

Courses no longer reads or writes lesson-completion state. The obsolete `zipeek.courses.progress.v1` key is not an acquisition authority. Current acquisition is idempotent ownership by material-set ID in the separate personal database, independent of recording consent, practice and recognition. See [Courses world](../../learning-practice/courses/unified-world.md).

## Personal OPFS/DuckDB status

Application composition owns a shared browser PersonalDatabase factory, initialized lazily on first use. Enabled and disabled availability describes the browser capability, not recording consent. Repositories acquire operation-scoped connections and close them explicitly, retaining exclusive locking and read-back verification. Native storage is dispatched through the injected database service.

The inspected but browser-unverified source includes an opt-in personal DuckDB Practice-outcome writer with commit/readback-before-cleanup behavior, separate from the diagnostics and snapshot/probe functionality. A browser-local OPFS snapshot is a point-in-time backup, not a live transactional learning store. Do not claim real-world persistence until a browser-verified commit and readback succeed. The completion view only reports success after that operation returns successfully.

The Practice completion screen now distinguishes recorded, disabled and retryable failure outcomes; recording defaults to off. The **approved future direction** is session-first pedagogical evidence with derivation of per-Hanzi/word, exercise, HSK/category and grammar observations. The eligibility floor is seven distinct active dates and ten qualifying scored encounters over at least three sessions with a per-session cap, plus separately assessed recognition, listening, speaking and sentence use; this does **not** constitute a running proficiency algorithm. See [learning evidence](../../learning-practice/practice/learning-evidence.md). The new default-off opt-in and minimal v1 outcome table are source-implemented but not browser-verified; retention, portable export/import, migrations and durability acceptance remain open.

## Learning Simulator preflight and execution

The development Learning Simulator validates the required catalogue identities before generating a scenario and before erasing saved history. Vocabulary identities use the canonical ID and simplified headword, retaining the existing meaning eligibility and ID ordering. The general dictionary decoder permits an intentionally absent reading for a symbol (for example the reviewed iteration mark `々`, entry 133) while continuing to reject blank headwords and blank readings for other kinds. No lexical records are rewritten. A failure report preserves its execution stage, typed cause, configuration, storage phase and checkpoints. The replacement and recording phases retain their existing destructive semantics; cancellation after replacement begins can leave partial records. The confirmation dialog precedes execution, and closing a report drawer does not cancel the app-level task. The simulator provider holds the cancellation token only while a run is active; Stop consults that live ownership rather than a render-time phase snapshot. Source-only regression coverage is awaiting WASM and browser verification.

### Browser Simulator recovery

Each committed browser batch uses a fresh WASM worker. A known fatal memory trap can reopen once within the same exclusive history lock and compare exact event markers; only an entirely absent batch is retried. Matching markers are checkpointed without replay, and partial/conflicting markers fail closed. The existing replacement warning and final verification remain authoritative. This is not full-run resume or restoration of pre-replacement history. Recognition group reads and bulk upserts retain the existing scoring and batch transaction contracts. See [browser database architecture](../../architecture/modules/browser-db.md#simulator-import-recovery-and-bounded-recognition-projection-r816-wip).

## Development-only persistence simulator
The debug DuckDB diagnostics panel has explicit Start/Stop controls for a synthetic persistence run: at most ten cycles scheduled five seconds apart. Every cycle uses the existing personal DuckDB-WASM/OPFS file and exclusive Web Lock, atomically updates the isolated `persistence_simulator` table, checkpoints, closes/reopens, and verifies the revision and deterministic payload. The latest saved run can be checked again after a page reload with **Verify saved state after reload**. Background tab timer throttling and DuckDB startup time can extend the actual interval. Stop prevents later cycles; an in-flight transaction may still finish.

The simulator neither writes real Practice sessions nor changes R608 learner scores. Its synthetic table is dropped when personal learning history is erased. Browser acceptance and failure-injection checks have not been executed; the implementation does **not** establish durable Knowledge Points persistence.

## Data risks and planned acceptance

Browser-local storage can be deleted by site-data clearing and may fail due to quotas or browser restrictions. JSON export is the user-controlled portability path for the categories that it actually exports. OPFS and future personal DuckDB adoption require close/reopen, reload, cross-tab, quota, corrupt-record, export/import and deletion coverage.

See [schema design](../schema/personal-data.md), [current implementation](../../project-management/current.md) and [Current state](../../project-management/current.md).

## Confirmed app reset
Settings has a Reset app section with an explicit destructive confirmation. It permanently removes Zipeek-owned preferences, course progress, Word Sets, exclusions, saved sessions, personal snapshots and learning history, then reloads the current deployment base at `#/` to show fresh landing/onboarding. The packaged dictionary, model files, exported files outside application storage and unrelated same-origin data are retained. This reset scope was explicitly approved by the user; the browser confirmation is still required when using it.

Confirmation stores a one-use session authorization and fully reloads into the isolated `#/reset-app` bootstrap. Normal UI providers, microphone state, credentials in WASM memory and browser workers are discarded before cleanup. Opening that URL directly does not authorize deletion. Normal documents hold a shared `zipeek-app-storage-session` Web Lock; the reset runner requires an exclusive lock and refuses while another app tab/window is active. A newly opened app document waits for the reset lock before normal startup. Browsers without the required storage/locking APIs show a failure instead of claiming success.

Browser/WebView cleanup removes `zipeek.*` local/session keys and the app's `RUST_LOG` preference, and deletes only top-level personal OPFS entries beginning `zipeek-` or `zipeek.`. It does not clear the whole origin or WebView profile. Current DuckDB personal history, its WAL, snapshot and probe files use those owned names. Native `personal_data_reset` requires an explicit confirmed argument; its serialized database worker closes owned connections, removes only the expected `zipeek-personal.duckdb` and its WAL, and reinitializes empty personal storage on the next normal open. Unexpected paths, symlinks/directories and filesystem errors are rejected.

Cleanup across browser and native storage is not atomic. Errors remain visible in the isolated runner with an explicit partial-cleanup message and Retry. Success navigation occurs only after every required stage succeeds; retries are idempotent. Data reset cannot be undone. Exported backups can restore only the categories supported by the existing importer, not all removed history. Canceling the initial confirmation leaves data unchanged.

### Externally cleared browser storage

Browser documents capture the UUID installation marker `zipeek.installation.v1` when bootstrapping. The application root checks the captured identity on storage, focus, pageshow and visibility events and at one-second intervals while the document is visible. Hidden documents skip periodic storage reads. A missing or changed marker causes the operational UI to be withdrawn and a full reload at the same deployment base `#/`; a tab-local pending flag opens onboarding directly and is removed only after onboarding completes. The marker is not evidence of completed onboarding. Storage access/decoding errors are shown as failures, not treated as confirmed deletion. Chrome DevTools has no dedicated application-facing Clear selected event; event delivery and timer throttling mean detection is best-effort rather than instantaneous.

This is not a destructive reset command. Clearing only cache/cookies or individual stores while preserving the installation marker does not trigger it; remaining personal data is not deliberately deleted. Desktop native storage is excluded. Preferences, Practice mutation/generation locks, Word Set mutation/reconciliation, game recording and Simulator replacement/batch submission check the captured generation before applicable operations. The Simulator cancels its token on provider teardown; bulk batch semantics are unchanged. Already-submitted worker writes and other unguarded persistence paths cannot be guaranteed to stop before an external clear completes. A cross-tab reset can race with an initial marker creation or a write already past its guard. No claim of atomic reset or complete write fencing is made. The explicitly confirmed Settings reset remains the authoritative destructive workflow.

Browser regression scenarios cover same-document localStorage clearing, cache-only clearing and Chrome CDP origin clearing without an explicit page reload. Execution, cross-tab race and active-worker reset coverage remain outstanding.

### Shared personal storage infrastructure

The browser learning, recognition and simulator services share an OPFS DuckDB bootstrap and reopen adapter (`wasm::personal_storage::PersonalDatabase`). Recognition and simulator writes use the same typed transaction runner with checked rollback. Domain SQL remains in local `queries.rs` modules. All operations remain serialized through `HistoryLock`; checkpoint and reopened-session verification are retained.

## Learning settings

The Data subtab provides a checkpointed personal DuckDB download (64 MiB maximum), distinct from the Word Sets/exclusions JSON backup. Learning progress wipe is confirmed and clears attempts, games, observations, recognition projections and local course checkpoints. Study-set records and their events, personal collections, preferences and the dictionary remain. Finish/discard saved Practice sessions and close other app windows first. This operation is logical deletion rather than secure physical erasure.

## Word Set storage

Word Sets use localStorage while learning is disabled and the personal DuckDB while learning is enabled. The shared repository serializes transfer and mutation through a browser Web Lock, verifies destination records before switching the preference and removes the old copy only after transfer. A local recovery marker permits retry after interruption; conflicting snapshots are retained rather than merged silently. Backup operations follow the active provider. Exported personal DuckDB snapshots include its Word Sets. Progress-only wipe preserves collections.

The personal database owns reusable `PrivateStorage` and `BrowserLockService` capabilities. Snapshot reading takes `&PrivateStorage`; file acquisition, size inspection and byte extraction belong to the storage wrappers. The isolated diagnostics probe uses the same locking abstraction and revision-independent identifiers. Native learning writes reuse `DatabaseSession::with_transaction`, preserving operation and rollback failures. These source changes require native and browser verification.

## Application session admission and destructive operations

Normal application documents acquire the exclusive application admission gate before acquiring their lifetime shared session lock. Progress deletion holds the same gate while checking that exactly one session is held, validating saved Practice sessions and completing database/local cleanup. New documents wait at the gate, so a session-count snapshot cannot race with a newly admitted window. Full reset holds the gate while attempting the exclusive session lock; active application documents cause a visible refusal. No shared lock is upgraded. Gate release follows completion or failure of the protected operation.

This protocol coordinates Zipeek application documents. Browser and native cleanup across separate stores remains nontransactional, with explicit partial-cleanup errors and retries. Browser race and failure-path tests are required before accepting the protocol.

Shared PrivateStorage owns filename validation, checked directory entry kinds, typed listing results, bounded byte/text reads, writable streams and idempotent removal. A failed write or close attempts abort; an abort failure retains both causes. Snapshot reads enforce the existing import limit before allocation and validate UTF-8 and actual byte length. OPFS capability acquisition happens in composition and failures remain available to the storage UI without making OPFS mandatory for application startup.

Ordinary personal-history operations queue on the exclusive Web Lock rather than failing on transient contention; the separate application reset admission gate retains fail-fast exclusivity. Rapid navigation and concurrent-operation acceptance remain unverified.

## Synthetic learning-history bulk import

The learning simulator (distinct from the isolated persistence diagnostic) imports normalized evidence in bounded batches of up to 128 events, grouping SQL inserts into up to 256 rows. Native and WASM use the same preparation plan. Each batch updates affected recognition projections and analysis revisions in a transaction; WASM retains a checkpoint per batch. Cancellation can leave earlier committed batches intact. The ordinary learner recording path remains unchanged. Normal Simulator execution ends at acknowledged batch completion, without a final audit. Runtime performance and integrity are not yet verified.

The generated-history drawer is opened by a labelled history icon beside Run. Its contents and simulation execution contracts are unchanged by the navigation refinement.


## R816 WIP: preview and batched replacement

Preview is a separate run mode and never enters the replacement, import or learning-notification boundary. Confirmed replacement preserves the existing 128-event batching and per-batch checkpoint semantics; no encompassing transaction or extra database copy. Catalogue and scenario preflight, Practice presence and Study Set encoding precede erasure. A stopped or failed run after replacement starts is explicitly Interrupted, not Committed. There is no durable resume or automatic rollback; previously committed batches remain, and the prior history may be gone. A new confirmed run can replace partial data. Existing seed and end date remain in the execution report.

The stored simulation Icon Pairs detail variant contains catalogue-resolved synthetic associations and is accepted only for Simulator source. Stable mapping consumes no scenario draws; original round counts, correctness, elapsed time and session identity remain intact. Prior numerical synthetic records and learner observations retain their original interpretation. No recognition/mastery observations are derived from these game details.

Simulator terminal success requires a generated scenario/report and, for replacement runs, acknowledged successful batch commits and cleanup, matching in-memory parent record totals, and an unchanged storage generation. Preview completion requires untouched storage and no recording summary. Stale stage regressions and duplicate generated payloads are ignored. This is reducer validation, not a new transaction or recovery mechanism; the bounded batch writer is unchanged.

## History summary projection (R816 WIP)

The shared personal `learning_events` schema adds a required `summary_json` column. The recording plan derives the compact typed summary from the same validated event as the authoritative `evidence_json`, including for Simulator grouped inserts and normalized recording verification. Existing personal database files lack this column; regenerate the writable personal database before using this checkpoint. There is no automatic migration. Back up any data you need before regeneration; the application reset flow is destructive and requires explicit confirmation. The packaged dictionary is unchanged. Simulator ingestion retains its existing bounded batch commits without a simulation-wide transaction.

### Optional repeated-practice simulation

An independent deterministic rehearsal stream adds synthetic practice sessions of at most 128 attempts each. The original exact recognition stage stream is unchanged; supplementary recognition observations are supporting-only and do not alter its eligibility. The optional mode has a conservative total-attempt budget. Preview-only Knowledge Points are computed from virtual dated events using the pure scoring engine, without wall-clock waitouts or writes. Replacement runs retain Simulator source provenance, existing batched import and exact-marker recovery after ambiguous failures; no overarching or per-attempt transaction is introduced. Synthetic context markers and points are not persisted as authoritative learner evidence. The generated report remains available for the current run only. No schema changes. Browser performance and recording verification of the optional mode remain unmeasured.

### Simulator timing and recording pressure (R816 WIP)

Timing exposes nominal virtual recognition-session spacing (2–6 hours, default 6) and repeated-practice revisit intervals (1–14 days, default range 1–4). The first slot remains anchored at 08:00 UTC, with existing offsets; supplementary rehearsals are offset by one hour and can contain multiple sessions at one timestamp. This is not a global minimum start-to-start delay. The existing 24-hour recognition qualification rule and Knowledge Points policy are unchanged. No real waiting or runtime timeout changes. The execution report includes the captured timing configuration, failed-run progress, a typed failure code, recovery context and technical error details.

Following a reported WASM out-of-bounds trap during recording, bulk insert statements now target at most 64 rows, 512 parameters and an estimated 256 KiB parameter payload; an individually larger row is sent alone. The outer 128-event transaction and existing checkpoint/recovery semantics remain unchanged. Statement context identifies the affected record type. This is a pressure mitigation, not a confirmed root-cause fix or worker-recovery guarantee; browser reproduction and throughput verification remain pending. No automatic retry after replacement failure.

### Simulator configuration and fatal worker recovery

UI-created scenarios always include repeated learning; the low-level default remains available for deterministic benchmark tests. History supports one to six months, with a reusable small-scenario preset. Virtual Practice durations are configurable from zero to sixty minutes; no wall-clock learning delays are imposed. Configuration uses Targets, Learning, Timing, Exercises and Games sections, with exercise category subtabs. Report and Preview are distinct actions; the widened report separates execution from generated learning and mounts the daily Chart.js activity chart only after recording.

A reported WASM memory-access trap during prepared execution, raw query or commit marks the connection unusable; further rollback/statement cleanup is skipped where the fault has already been detected, and session cleanup terminates the worker. Import errors log the statement index, operation and parameter count. Earlier committed batches can remain, and a failed commit may have an uncertain outcome. One bounded recovery is available for ambiguous fatal/Arrow import failures under the existing history lock; general recording query deadlines are not implemented. The oversized prepared-string trap was subsequently reproduced in an isolated worker and mitigated by bounded prepared transport and Rust Arrow IPC; the native failure mechanism remains unconfirmed.

### Live Simulator execution metrics

The execution report uses a component-local one-second timer and the existing monotonic performance clock. Elapsed time, the active phase duration and average recording throughput remain live between reducer progress samples; terminal values freeze. Closing the report or changing report sections disposes of the timer without cancelling the run. The fixed report header presents an overall progress bar with an embedded percentage, active batch detail, elapsed time, committed parent records and recording throughput. The Overview has a single generated/committed parent-record table.

Browser bulk imports publish completed import work units for insertion groups and recognition/source-revision work, throttled to 250ms except at batch boundaries. These are in-transaction work indicators, not committed observations; overall recording percentage and committed totals advance only at successful batch boundaries. Initialization, commit and checkpoint are outside the import work-unit count. Desktop imports retain commit-boundary progress because their native command does not stream statement counts. No transaction or query count changes. The preflight-failure regression checks terminal elapsed stability and absence of an active batch indicator. Live browser timing and throughput still require runtime verification.

The Learning Simulator report uses an opaque themed drawer with six sections (Overview, Learning, Exercises, Games, Performance and Diagnostics). Its progress component distinguishes weighted run progress from active batch work. The latter is hidden without an active measurable batch. Generated and acknowledged committed parent-record counts are distinct; generated outcome breakdowns are not learner mastery. Ordinary replacement warnings are reserved for confirmation and interrupted execution. No ingestion contract changes in this presentation checkpoint.

### Explicit vendor filesystem cleanup (R816 WIP)

Healthy writable OPFS sessions keep the existing SQL checkpoint policy, disconnect, await the vendor `flushFiles()` acknowledgement once, terminate the owned Worker, and detach the JavaScript listeners before returning from the existing storage-lock callback. Each disconnect/flush step has a 10-second deadline; a failure or timeout terminates the worker without further native calls. Fatal memory traps skip graceful cleanup. No per-record flushes, new transactions, unsafe drops of active files, resets, or new automatic retries are introduced. Actual worker memory reclamation and browser timing are unverified. The pinned vendor's namespaced `/duckdb/fs` layout and legacy root fallback need a separate audit of snapshot and reset paths; no destructive filesystem changes are made here. See [explicit browser-worker resource cleanup](../../architecture/modules/browser-db.md#explicit-browser-worker-resource-cleanup-r816-wip).

### Simulator completion and audit boundaries

Normal Simulator execution no longer reconstructs or reads back the complete generated history after recording. The former dedicated verification worker, query deadlines specific to that audit, repeated expected-row/projection construction and verification UI have been removed. Synthetic data is disposable; a failed or undesirable scenario can be replaced by a confirmed rerun. Successful completion is defined by acknowledged batch import (including its existing transaction, checkpoint, worker cleanup and any bounded recovery) plus in-memory record-count and storage-generation checks. It is not a claim that all persisted fields were independently compared. No additional readback or post-recording count query is performed. Committed counts are limited to acknowledged parent events; child attempts and observations are still persisted but not counted by this report.

Keep the shared learning validation, normalized-row and audit-query contracts, regression tests, genuine learning-history recovery, exact event-marker checks after ambiguous Simulator batch failures, OPFS locks and cleanup deadlines. Those mechanisms are not the removed end-of-run audit. No new transaction, persistent schema, dependencies or generator changes are introduced. Recording may still be interrupted with partial replacement data; recording query deadlines beyond existing connection and cleanup handling remain outstanding. Runtime acceptance of the simplified completion path is pending.
