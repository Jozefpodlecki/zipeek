# Practice session persistence and lifecycle boundaries

**Current source boundaries:** `crates/zipeek-web/src/practice/session_store/`, `crates/zipeek-web/src/practice/session_ui/local_session/` and `session_ui/generated_session/`. These modules do not yet constitute a verified end-to-end browser acceptance. This architecture concerns temporary Practice session state, **not** authoritative R608 pedagogical evidence.

## Local session ownership

`local_session/mod.rs` exports the route-keyed component; `page.rs` composes Yew state and effects; `restore.rs` recovers stored sessions; `generation.rs` reconciles generation attempts; `persistence.rs` writes retries, progress and completion; `history.rs` owns finalization; `exercise.rs` renders validated steps. Route-keyed mounting and stale-result checks prevent some old-session result publication; they do **not** cancel external generation requests. A persisted `PracticeSession` remains authoritative.

`lifecycle.rs` owns mutually exclusive empty, displaying, generation-waiting, preparing, failed, fading-out and fading-in states. The pending and displayed snapshots share immutable allocations; same-preparation session updates refresh the pending or incoming presentation without restarting the query. Preparation comparison borrows the step inputs, configuration and vocabulary rather than cloning a separate identity. Tickets invalidate stale results and exchange callbacks. Aborting a preparation future does not establish worker-side cancellation. `preparation.rs` maps validated exercise configurations to quiz, vocabulary, direct-render or inactive preparation. The rendering registry consumes that typed result; direct adapters retain their existing resource-loading contracts. Only legacy query-shaped adapters serialize the one-round vocabulary map. The generation-waiting surface is interactive, whereas an outgoing exercise is inert until preparation and exchange complete. Failure recovery remains outside the inert region. `layout.rs` provides a declarative top anchor without DOM height reservations.

Generated Practice isolates translation in `generated_session/translation.rs`, image vocabulary in `image.rs`, and deterministic tile ordering in `order.rs`. Separate child lifecycle state does not provide transport-level cancellation.

## Persistence and concurrency

`practice/session_store/mod.rs` exposes the store contract. `codec.rs` validates persisted JSON and `inventory.rs` validates record membership and cleanup. `persistence/` separates storage, transaction locks, inventory, recovery, mutation and outbox commands. `evidence.rs` validates acknowledgement state and captured fixed-session timestamps. Other modules own model, transitions, generation and invariants.

The WIP repository uses asynchronous exclusive Web Locks for cooperating Practice writers. Creation, save, progress, discard, invalid-record cleanup, restoration and completion finalisation validate authoritative storage inside the repository lock. A separate generation lease serialises generation and permits interrupted-generation recovery only when that lease is available. Storage notifications refresh the active reducer; restoration epochs and session/revision checks reject obsolete results. Read-only inventory snapshots are not atomic, and unrelated writers that bypass the lock are not serialised. Observation reconciliation and session storage are separate writes; crash atomicity is not established. A two-tab browser regression queues competing Continue commands behind the repository lock and asserts one revision advancement and one journal record. It then removes a test observation and verifies finalisation reconciles it before session removal. The test is authored, not executed.

A completed practice outcome may be finalized into optional personal history. Session-history recording and R608 assessed-knowledge evidence are distinct contracts; one cannot substitute for the other.

## Acceptance still required

Run locked native/WASM tests and Chrome E2E for rapid route navigation, stale generation, restart/restore, completion/history idempotency, quota errors, invalid saved records, two-tab writes and inventory changes. Failed storage commits must not silently discard the last recoverable record.

Historical R602-R606 source-review detail is preserved in release engineering history.

## reviewed-answer progress preview

Character Builder reports reviewed correctness through an optional typed callback. The local resumable session uses its existing step-identified preview state so the theme creature animates on a correct reviewed answer without marking the persisted step complete. Continue remains the sole completion action. Wrong/retried answers do not grant preview progress. The page hides its Leave control after session completion, and the existing round transition honours reduced-motion CSS.

## saved-session recovery controls

The setup recovery panel and compact session reminder provide direct one-click deletion of a saved session with no confirmation step. Deleting a valid session can lose results not yet committed to personal history. Recovery or resumption is the non-destructive alternative. Invalid records can be deleted separately; the storage service rechecks each record before removal and must not remove a record that has become decodable. Corrupt session-key suffixes are handled by the invalid-record cleanup path without relaxing the validation of loadable session IDs. This is browser-storage cleanup, not a migration or restoration of data.

## immediate observation recording and Endless setup

Practice setup now exposes Endless for any selection of registered exercises with a resumable host, not only translation. Translation-only setup and mixed setup share `SessionLength` as the launch authority; the translation-only count picker updates that same state. The existing deterministic scheduler and three-step lookahead remain in place. The hard 1,000-step limit is still enforced; genuinely unlimited practice needs a bounded active-session window plus lossless chunked history persistence and updated readers.

When the user has enabled Practice learning-history recording, `practice_observations` records each committed exercise outcome under an immutable, step-identified local-storage key. This happens after successful session progress persistence, and restoration, a no-op progress retry and completion finalisation replay missing observations from the saved committed prefix. Finalisation reconciles before optional history commit and session deletion under the repository lock; newly written observations are read back. Typed journal errors preserve their source chain; conflicts retain the session and are not overwritten. The separate writes remain recoverable, not atomic. Duplicate writes with identical evidence are idempotent; conflicting evidence is rejected. Erase Practice history also removes these observations; app reset clears local storage. This separate observation journal does not assert knowledge-entity attribution, validated mastery, or progression of the pedagogical engine. Qualified `KnowledgeLedger` updates still require independently verifiable exercise-level target manifests and a durable authoritative knowledge journal, and cannot be inferred from session outcomes alone.

Generated Sentence Translation and retry-resolved Sentence Builder now use the shared `ExerciseReview` for feedback plus Continue. Sentence Builder's retry branch remains distinct and does not emit Continue until its existing retry policy allows it.

## Session replay and Listening readiness

Replay uses the normal scheduler and storage admission with a new UUID and random seed, the completed session's configuration, vocabulary selection and length policy, and no previous outcomes. Replay is available only after completion finalization succeeds. Completed endless sessions retain their original mode and selected configurations, while truncating unused future steps. Previously flattened completed snapshots cannot reconstruct omitted settings. Listening prepares vocabulary, seeded choices and pronunciation before exchange and consumes the prepared result on mount. Failure uses the host preparation recovery path. The outgoing exercise remains inert while preparation is pending; the workspace remains top-anchored.

## Launch and replay ownership

`SessionLauncher` validates the launch specification before asynchronous preflight or material retrieval. `SessionReplayer` reuses saved material and exercise configurations, without resolving the launch-only repositories. Both capture current learning preferences, share capability planning and finalization, and return a `PracticeSessionId` only after successful storage. Endless uses incremental evidence submission. The Yew admission reducers correlate each completion with its admitted ticket; leaving the route suppresses navigation without aborting an in-flight storage operation.

`PracticeSessionId` validates canonical UUIDv7 strings on construction and deserialization. String representation remains at routing, evidence and browser storage boundaries. `SessionVocabulary` owns either a validated dictionary filter, a bounded canonical word snapshot, or no vocabulary for sentence-only material. Legacy query maps are constructed at the exercise adapter boundary. Character Hunt difficulty belongs to its typed exercise configuration. Older saved Character Hunt records using vocabulary-map difficulty are incompatible and must be explicitly discarded through existing recovery controls; no migration or automatic deletion is provided. Other valid saved sessions retain their serialized identity and vocabulary shapes. The 1,000-step lifetime ceiling and rolling evidence persistence are separate outstanding work.

## Evidence acknowledgement

Practice persistence now separates storage, locking, inventory, recovery, mutation and evidence submission. A monotone acknowledgement cursor in the saved session record tracks processed completed rounds; acknowledgement-only writes do not advance the exercise revision. Each round event identity derives from its persisted step identity. Queries retrieve at most 64 requested event IDs and their committed evidence; conflicting payloads are rejected. Fixed completion captures its timestamps before submission. Existing locks, consent, idempotency and recognition transactions remain authoritative. The WASM history repository is split by responsibility. The 1,000-round ceiling, full saved-session snapshots and observation journal remain; rolling compaction is not implemented. No database schema or dependency changes. Source-only; compilation and runtime verification pending.
