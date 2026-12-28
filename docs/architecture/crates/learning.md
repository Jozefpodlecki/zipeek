# Learning and portable application crates

Part of the [Crate responsibility register](../crate-responsibilities.md) contract.

## `zipeek-application` — Portable application use cases

**Owns:** Portable runtime capability policy and validated AI provider/address values; portable onboarding desktop-download eligibility and official release destination; portable scoped-operation admission/publication and ticket lifetime; portable preferences document, defaults, field-level mutation diff/application, typed preference validation errors and conflict validation, runtime provider resolution, bounded matching tolerance and navigation identities; Practice configuration, setup transitions, portable profiles, preparation and generation admission, snapshots and codec, recovery inventory/admission and session storage sequencing, sessions, scheduling, evidence batches and submission/finalization sequencing, mutation/restoration sequencing, observation reconciliation and journal protocol, generation diagnostics, validated observation records and sentence material selection; speech policy/catalogue, pronunciation request validation, orthographic target verification, descriptive recording notices and median-relative pitch projection, and provider retry/selection; simulation evidence encoding, recording batch sequencing, committed accounting and recording invariants; Statistics activity, recognition, history and summary projections, recognition analysis scheduling and evidence batching, material progress request lifecycle, learning targets; dictionary criteria and filter catalogue policy, recognition workflow; personal backup format and validation, Word Set mutation, selection state, command identities, snapshot conflict resolution and lookup request policy; notification subscriptions, bounded queue, deduplication, operation correlation and severity/lifetime policy.

**Does not own:** Yew, Tauri, browser globals, CSS class selection, router mappings, concrete network/storage resources or committed database transactions.

**Platform and state:** Portable; owns application values, session revision and transition semantics, not durable writes.

**Public consumer contract and placement:** Use the domain modules and explicit capability features. `operations` owns request tickets without Yew or I/O; web closes component scopes and invalidates them on identity changes. Practice owns standalone sentence-generation target/complexity configuration and bounded target selection as well as saved-session configuration. Preserve serialized data contracts. Compose exercise-owned Type configuration and answer policy directly; do not implement exercise grading in Application. Practice evidence submission uses an explicit `EvidenceSubmissionPort`: the caller owns the session lock, current consent lookup, generation fence, concrete commits, snapshot writes and notifications; application owns their ordering and conflict decisions. Simulator recording uses a `RecordingPort` for concrete commits, generation guards, progress and cooperative yield; the simulation engine owns generation and catalogue identities. Notification queues and local subscriptions are portable; web owns presentation timers. `SessionFinalizationPort` extends submission with observation and removal operations; application validates expected progress and completes evidence before removal. `ObservationReconciliationPort` separates consent and durable recording from completed/latest-step selection. Callers retain the repository lock across these workflows. `SessionMutationPort` owns save/progress and restoration sequencing, including conditional consent/time capture and post-save or replay observation reconciliation. `ObservationJournalPort` separates immutable-key identity, size/encoding validation, idempotence/conflict decisions, exact read-back and stable-inbox verification from concrete storage. `sentence_vocabulary` and `prepare_saved_translation` own deterministic selection and validated local translation preparation over the existing protocol and database record types. Browser storage and AI execution stay outside these portable workflows. `SessionLaunchRequest`, `SessionReplayRequest` and `SessionRequirements` own launch admission/configuration construction, completed replay preparation and capability aggregation; construction-only associated methods on `PracticeExerciseOptions`, `ExerciseConfiguration` and `PracticeSession` own their validation and configuration responsibilities. `ExerciseConfiguration` resolves admitted dictionary parameter records to existing compiled settings and shares the stored-session validation contract; runtime catalogue cutover remains pending. `LearningPreferences` owns captured recognition/evidence policy application before storage. Saved-sentence launch eligibility and acquired-word filtering are also portable; browser service checks and resource acquisition remain adapters. `SessionInventoryPort` and `SessionStoragePort` provide portable inventory and create/save/remove/discard/invalid-record cleanup sequencing. The web adapter retains complete browser key capture, storage generation checks, repository locking, concrete reads/writes/removal and notifications. Setup, progress reset and update installation consume the inventory’s shared policy predicates; installation permits valid unfinished Practice sessions, but rejects invalid records or completed records awaiting cleanup. `PronunciationRequest`, `PronunciationPlan` and `PronunciationRetry` own validated request data, ordered eligible providers and cooldown state; the host supplies availability and monotonic time and executes media preparation/playback. Explicit discard reconciles the completed observation prefix before evidence submission even for unfinished sessions, retaining the snapshot if repair fails. Rolling journal compaction and cross-store atomicity remain unresolved.

**Manifest-declared workspace dependencies:** `zipeek-db` (dependencies; optional; no defaults); `zipeek-ai-protocol` (dependencies; optional); `zipeek-pedagogy` (dependencies; optional); `zipeek-core` (dependencies; optional); `zipeek-exercises` (dependencies; optional); `zipeek-simulator` (dependencies; optional; no defaults).

**Exact manifest feature declarations:** `operations` = (empty); `dictionary` = `dep:zipeek-core`; `default` = `dictionary`, `operations`, `preferences`, `speech`, `simulation`, `practice`, `statistics`, `personal-data`, `notifications`; `preferences` = `speech`, `dep:zipeek-exercises`, `dep:zipeek-pedagogy`, `dep:serde_json`, `dep:thiserror`; `speech` = `dep:zipeek-core`; `simulation` = `dep:zipeek-simulator`, `zipeek-simulator/resolved-catalogue`, `dep:zipeek-pedagogy`, `dep:zipeek-db`, `dep:chrono`, `dep:thiserror`; `practice` = `preferences`, `dep:zipeek-pedagogy`, `dep:zipeek-core`, `dep:zipeek-exercises`, `dep:zipeek-db`, `dep:zipeek-ai-protocol`, `dep:thiserror`, `dep:serde_json`, `dep:chrono`, `dep:uuid`; `statistics` = `dep:zipeek-core`, `dep:zipeek-db`, `dep:zipeek-pedagogy`, `dep:chrono`, `dep:thiserror`; `personal-data` = `dep:zipeek-core`, `dep:zipeek-db`, `dep:serde_json`, `dep:thiserror`; `notifications` = `dep:zipeek-db`.

**Declared Cargo features:**

- `default`: `dictionary`, `operations`, `preferences`, `speech`, `simulation`, `practice`, `statistics`, `personal-data`, `notifications`
- `dictionary`: `dep:zipeek-core`
- `operations`: no additional dependencies
- `preferences`: `speech`, `dep:zipeek-exercises`, `dep:zipeek-pedagogy`, `dep:serde_json`, `dep:thiserror`
- `speech`: `dep:zipeek-core`
- `simulation`: `dep:zipeek-simulator`, `zipeek-simulator/resolved-catalogue`, `dep:zipeek-pedagogy`, `dep:zipeek-db`, `dep:chrono`, `dep:thiserror`
- `practice`: `preferences`, `dep:zipeek-pedagogy`, `dep:zipeek-core`, `dep:zipeek-exercises`, `dep:zipeek-db`, `dep:zipeek-ai-protocol`, `dep:thiserror`, `dep:serde_json`, `dep:chrono`, `dep:uuid`
- `statistics`: `dep:zipeek-core`, `dep:zipeek-db`, `dep:zipeek-pedagogy`, `dep:chrono`, `dep:thiserror`
- `personal-data`: `dep:zipeek-core`, `dep:zipeek-db`, `dep:serde_json`, `dep:thiserror`
- `notifications`: `dep:zipeek-db`


## `zipeek-core` — Foundational domain vocabulary

**Owns:** Lexical identities, Chinese language/material types, validated sentences, practice variants, deterministic randomness and round primitives.

**Does not own:** Yew, networking, persistence, desktop lifecycle, application workflows.

**Platform and state:** Portable; values and pure algorithms.

**Public consumer contract and placement:** New foundational types should be shared here only when domain semantics justify it.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-exercises` — Exercise domain and planning

**Owns:** Current authoritative typed exercise catalogue (pending validated database catalogue cutover), executable activity contracts, descriptive interaction classifications and capabilities, material planning, session/queue algorithms, generation, assessment and exercise-specific runtime rules. Owns typed vocabulary configuration, answer policy and deterministic grading, and local quiz interaction transitions, pair routing, readiness, scoring and per-item assessment evidence. Owns vocabulary exercise configurations, prepared rounds, vocabulary eligibility and distinctness, Character Builder bank/placement and retry transitions, Word Mosaics deterministic tile generation and matching, Type answer transitions and shared vocabulary-round assessment, Sentence Builder/Listening Choice/translation configuration, translation direction policy, and Sentence Builder/Transformation completed assessment construction. Also owns the portable Character Hunt, Cloud Match and Province Quest activity-controller transitions beside their existing game engines.

**Does not own:** Yew shell, persistent session storage, service calls and navigation.

**Platform and state:** Portable domain; exercise runtime state and deterministic random streams.

**Public consumer contract and placement:** Use `local_quiz::needs_waveform` for the selected Matching formats' waveform requirement; Application aggregates it with existing material capability plans. Use `typed_vocabulary` and `answer_policy` for Type exercise configuration/assessment and `local_quiz` for matching and multiple-choice transitions and evidence. Use `character_builder`, `word_mosaics`, `typed_vocabulary` and `vocabulary_round` for their portable options, preparation, transitions and evidence; consumers import these interfaces directly. Application composes these types in persisted Practice settings without defining copies; web owns repository access, reducer adapters, drag/keyboard input, timers and diagnostic selectors. The exercise crate consumes the portable assessment contract from Pedagogy; the web crate owns its Yew reducer adapter, timers and presentation, and Application owns the enclosing session. `authored` owns the existing serialized authored options, Fill Blank/Audio Dictation interaction and strict grading; `spot_mistake` owns interaction and assessment; `ai_narrative` owns conversation transitions and story answer comparison. These contracts do not require a Practice session or Yew. `sentence_builder`, `listening_choice` and `translation` also own their existing configuration types; Application composes the same serialized fields. Sentence Builder and Transformation construct completed assessments in their domain state, with web forwarding the result. No new assistance evidence or scoring rule is implied. Character Hunt, Cloud Match and Province Quest expose their existing action/state contracts from their domain roots; runtime transitions own hint/feedback revisions, round advancement, pause/tick and load-request guards as appropriate. Web owns the thin Yew reducer adapters, seed acquisition, map fetching, DOM, scheduling and recording integration. These game-like exercise engines remain in their existing Exercises domains; do not duplicate them in Games. Continue cohesive engine/eligibility/scoring decomposition.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-pedagogy` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-games` — Reusable game features

**Owns:** Game engines, game Yew surfaces, semantic icon catalogue and injected application interfaces.

**Does not own:** Application routing, direct service discovery, personal database ownership.

**Platform and state:** Domain and UI mixture; game-local state, not durable app records.

**Public consumer contract and placement:** Retain injected adapters; separate engine and presentation within game families. Icon Pairs state transitions and scoring no longer import Yew; its private state adapter alone implements Reducible and delegates to the portable transition method. Existing tests target that method without changing assertions. The crate still includes presentation dependencies; this is not a claim of a domain-only Cargo feature.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-ui` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-handwriting` — Portable handwriting engine

**Owns:** Geometry, ink capture, comparison, elastic matching, sequential writing sessions, policy-configured ordered-stroke recognition and logical animation phases.

**Does not own:** Script policy, reference dataset conversion, DOM, rendering, database or routes.

**Platform and state:** Portable; dependency-free deterministic calculations and session state. Existing sequential matching rules are unchanged and do not establish suitability for other scripts.

**Public consumer contract and placement:** Consumers use exported geometry, capture, matcher and session types directly. Han-specific workflows depend on this engine, not vice versa.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:** None.

## `zipeek-hanzi-writing` — Han-specific handwriting and activity

**Owns:** Han character detection, Hanzi Writer reference conversion, Han recognition policy and messages, guided practice state, validated study construction and assistance.

**Does not own:** Generic geometry and matching, canvas lifecycle, DOM pointer events, database or route policy.

**Platform and state:** Portable; depends on `zipeek-handwriting` for stroke/session values and calculations.

**Public consumer contract and placement:** The handwriting `practice` domain accepts host-selected character indices, reference data, assistance thresholds, pointer samples and epoch-tagged animation completions. Browser/web retain input/graphics resources, reference fetching, animation scheduling, target presentation and evidence dispatch. Application owns the existing serialized assistance preference; Pedagogy remains authoritative for handwriting evidence.

**Manifest-declared workspace dependencies:** `zipeek-handwriting` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:** None.

## `zipeek-pedagogy` — Learning and recognition domain

**Owns:** Calendar, clocks, observations, learning journal, evidence, recognition, knowledge and worker wire.

**Does not own:** UI notification scheduling, DB connections, browser worker management.

**Platform and state:** Portable; learning values and algorithms, not durable database writes.

**Public consumer contract and placement:** Application composes learning workflows; database owns commit integrity.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-pedagogy-worker` — Independent recognition worker entry point

**Owns:** WASM worker initialization, runtime and typed request/response handling.

**Does not own:** Database access, authoritative writes, UI or browser worker ownership.

**Platform and state:** WASM worker; worker-local computation state.

**Public consumer contract and placement:** Browser owns client lifecycle; pedagogy owns algorithms and wire.

**Manifest-declared workspace dependencies:** `zipeek-pedagogy` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-simulator` — Portable simulation engine

**Owns:** Scenario configuration and validation; seeded planning and typed phase transitions; synchronous and bounded cooperative generation; deterministic activity distributions, recognition and rehearsal scheduling, game round outcomes, cancellation and event ordering; recognition, knowledge and activity outcome projections; optional resolved catalogue validation, canonical item identities, deterministic synthetic Icon Pairs resolution and study-set projection.

**Does not own:** Yew task status, browser clocks or actual event-loop yielding, service calls, SQL, evidence-row encoding, database writes, destructive history replacement, or storage-generation fencing.

**Platform and state:** Portable; owns transient scenario state, independent seeded random streams and deterministic event order. No native or WASM runtime dependency. Never treats synthetic evidence as actual learner assessments.

**Public consumer contract and placement:** `ScenarioConfiguration`, `ScenarioBuilder`, `generate`, `generate_scenario`, `verify`, `GenerationObserver`, `ScenarioReport` and the optional resolved catalogue API are the engine boundary. Consumers supply a clock snapshot, progress observer/yield function, canonical exercise labels and resolved catalogue entries. Application owns evidence-row encoding and recording policy through `RecordingPort`; services owns catalogue retrieval and persistence adapters. Keep algorithmic changes here, not in the application coordinator. See [Simulator orchestration](../modules/simulator-orchestration.md).

**Manifest-declared workspace dependencies:** `zipeek-pedagogy` (dependencies); `zipeek-core` (dependencies; optional).

**Exact manifest feature declarations:** `default` = `resolved-catalogue`; `resolved-catalogue` = `dep:zipeek-core`.

**Declared Cargo features:**

- `default`: `resolved-catalogue`
- `resolved-catalogue`: `dep:zipeek-core`
