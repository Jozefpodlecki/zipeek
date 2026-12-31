# Pedagogy: recognition acquisition foundation

## Status and authority

This design records the user's 2026-11-11 decisions for **historical Hanzi recognition acquisition**. The source-only checkpoint introduces `zipeek-pedagogy`, a pure Rust domain crate with deterministic, in-memory projections. It does **not** activate automatic assessment capture, a persistent personal-data authority, a worker, `/stats`, or dragon awards in the UI. Those remain separately gated.

It deliberately does not replace the historical source `zipeek-exercises::learning::MasteryPolicy`, which continues to represent its older multi-skill vocabulary projection until an approved migration of domain ownership and reconciliation of its separate definitions. Dragon acquisition and full multi-skill proficiency are not interchangeable.

## Recognition acquisition contract

- Each individual Hanzi independently earns a historical recognition award after **seven consecutive qualifying local dates**.
- Each qualifying day requires **ten correct, eligible, unassisted recognition observations**, across **at least three completed sessions**. Only **one** qualifying correct observation per item from any completed session counts; the daily ten therefore require at least ten distinct sessions.
- The maximum mistakes before daily qualification is **0, 1, or 2**, default 0. The allowance is frozen in the submitted evidence for each item and local date. An inconsistent allowance within one day is an error, not a retroactive adjustment.
- An additional eligible incorrect observation that exceeds the allowance **fails that day immediately** and resets the active acquisition streak. Earlier attempts are not deleted.
- Once a day qualifies it **locks immediately**. Later mistakes that day do not alter that qualification; they remain available for subsequent retention analysis.
- Qualifying days must be **consecutive local calendar dates** with **at least 24 elapsed hours** between the moments each day qualifies. A missed date resets the active streak.
- Later recall failures can change a separate retention status. They do not revoke the timestamp of a historical acquisition award.
- The full HSK 1-9 learning pool is accessible regardless of acquisition progress. Dragon achievements count distinct acquired Hanzi in the selected dictionary-HSK target; words and readings have independent evidence identities and do not automatically award character recognition.

## R818 WIP global recognition policy

The defaults above remain the normal recognition policy. Settings → Learning → Progression exposes qualifying days, interval hours, daily successes and distinct sessions, with an explicit fast manual-test preset and restore-defaults action. Enable learning before using Progression. Each new Practice session captures the policy; replay starts a new session under the current policy. Evidence format 4 stores the captured policy and optional logical Practice session identity, and database and worker projections replay it. Changing policy starts a new pending streak without revoking earned awards within the current evidence format. A session cannot count twice for the same item, even across a day or policy boundary. The four controls reuse the shared themed range field also used by Simulator; exact numeric entry is available without browser-native spinner chrome. Policy bounds are 1–365 qualifying days, 0–24 interval hours and 1–1,000 for each of the two count settings. Zero is valid only for the interval and disables the elapsed-time restriction, not the requirement for at least one qualifying day or for consecutive local calendar dates when multiple days are required. For immediate manual recognition, set one qualifying day, zero hours, one daily success and one distinct session. Recognition mistake allowance remains strict in Practice; the separate Matching round tolerance does not grant recognition credit for mistakes.

Local dictionary Hanzi/meaning Matching and Multiple Choice can submit validated vocabulary recognition observations. Matching requires at least four distinct visible choices, canonical sense identities, no Pinyin or audio assistance, and a completed round. The final remaining pair is supporting-only because it can be inferred by elimination. Matching has no AI generation path; other exercises retain their own evidence contracts. Matching answer columns are independently seeded and shuffled; the same seed remains reproducible within the current format. These awards are visual recognition, not full four-skill proficiency. The current implementation is source-only and requires runtime acceptance. Historical format-1/2/3 learning history and old in-progress Practice sessions are incompatible; use fresh personal test storage or explicitly clear obsolete learning history after backup, rather than automatically migrating or deleting it.

## R818 WIP evidence submission policy

Settings → Learning → Progression contains a fixed-session submission preference: On session completion (default) or After each round. The selected policy is snapshotted on launch/replay; Endless always uses incremental submission. A completed incremental round can qualify immediately without waiting for the overall session to end. It has its own immutable event/attempt ID and captured local time, but the original Practice session remains its recognition identity. All database, simulator and worker projections use that logical ID, so a repeated item earns at most one qualifying success per logical session even when multiple round records are committed. Learning-history consent is required and still defaults off. Previously pending eligible rounds are retained for retry if consent is disabled or a write fails.

## Evidence boundary

All games may submit scored observations, but game scoring is not itself an acquisition decision. Recognition events have stable attempt/session identities, submission time, local date and zone context, assessment version and evaluator provenance. Invalid dates, inconsistent local dates/UTC offsets, duplicate IDs with conflicting content, and evidence from the future are rejected.

Independent recognition assessments qualify when unassisted and complete. Multiple-choice recognition requires a validated assessment proof from a separate gate: the the historical source `ValidatedChoice` type carries a non-empty validation identifier, but **this crate cannot verify its content**. This is a provisional domain API, not permission for production games to fabricate validation IDs. Hinted, incomplete, unvalidated-choice and general exposure events are recorded as supporting-only evidence. No production game is wired to this API yet.

**Outstanding correctness requirements before persistent mastery:** define the authoritative choice-validation gate (prompt/distractor diversity and independent recall), fixed-zone behaviour across travel, trustworthy item identity through dictionary refresh, recovery of clock anomalies, and atomic persistence with one active tab. the historical source's projection must not be the sole source of durable mastery until those gates pass.

## Crate boundaries

`zipeek-pedagogy` is independent of Yew, JS, DuckDB and all third-party crates. `zipeek-exercises` continues to own game outcomes and the existing the historical source learning contract. The future adapter validates outcomes and passes independent evidence to pedagogy. The existing database crate owns authoritative writes after persistence acceptance. A Rust/WASM browser worker is an execution host in existing browser infrastructure, not a reason to put learning rules in `zipeek-worker`.

The new crate includes its own pure calendar-date validation because no dependency direction between the existing learning calendar module and this new domain was approved for the historical source. Consolidating identical calendar functionality is a follow-up refactoring task before production integration.

## Scheduled stages

1. **Domain prototype:** pure evidence and recognition projection plus deterministic tests. WIP until compiled and reviewed.
2. **Later:** validated game-to-evidence adapter, historical policy readback, OPFS DuckDB durability/atomicity, and consent gating. Schema changes require separate approval.
3. **Later:** background WASM worker host, pending-work recovery, single-tab ownership and Settings diagnostics.
4. **Later:** `/stats`, separate skill and retention views, dragon colour progression, HSK-target denominator and accessible UI.
5. **Later:** optional advanced AI insights with external-transfer consent and independently validated generated exercises.

Do not imply the app is collecting pedagogical data, awarding character mastery, or using a running analysis worker until these integrations and tests are completed.

## verified evidence-journal boundary (WIP)

`zipeek-pedagogy::EvidenceJournal` is a synchronous pure-Rust port for reading
recorded recognition events and atomically appending a batch. `append_and_verify`
first validates candidate evidence against the existing journal, requests the
append, then rereads stored records and refuses to return a learning projection
unless the candidate events are present and unchanged. `project_committed`
computes only from journal readback. Replayed identical attempt identifiers are
idempotent; conflicting IDs are rejected before append.

The port contract requires an adapter to provide **atomic, durable** append,
consistent readback, and exclusive single-writer coordination. Those
requirements are **not** implemented by this port itself. Test doubles model
write failures, discarded writes, altered readbacks, and duplicate retries. The
existing Practice session JSON table is not automatically equivalent to a
character-level assessment event journal, and cannot be used without approved
schema and provenance work.

No worker, browser persistence adapter, production capture, award writes, or
`/stats` view was described in the historical source. The independent choice-validation gate,
learner timezone authority, consent controls, and authoritative OPFS durability
remain prerequisites to production integration.

## Current application worker integration (R816 WIP)

The current learning-event pipeline records and projects vocabulary and Hanzi recognition evidence transactionally. The WASM-only worker uses a shared unversioned typed contract and a Rust-owned Blob module bootstrap. It receives bounded batches of changed item histories through the existing personal database service; it never opens OPFS. Derived checkpoints are persisted with source fingerprints and stale results are rejected. Recording consent gates analysis; simulation pauses it. Manual health checks may run without evidence while recording is disabled.

Practice can select Recall review using current checkpoint results for vocabulary with unresolved recall mistakes. The launch boundary rechecks consent, checkpoint freshness, saved exclusions and dictionary eligibility. Multiple Choice and dictionary-based Matching are supported; at least ten eligible entries are required. Home links to this source. The existing transactional recognition projection remains authoritative. Recall review is not a scheduled review queue.

Committed learning changes notify other tabs through a same-origin BroadcastChannel without transmitting evidence. Focus refreshes locally. When Web Locks are available, a dedicated analysis lock serializes analysis across tabs; fingerprint validation remains in place even when the lock is unavailable. Individual changed item histories are replayed, not incrementally folded event by event. Scheduled review policy, event-level incremental processing and runtime verification remain outstanding.

## Current saved-mistake search

Studio's `history:mistakes` query reuses the implemented personal `learning_events`, `learning_attempts` and `learning_observations` tables. It joins assessed learner Practice attempts to vocabulary observations with `mistakes > 0`, optionally filtering exercise and observation time, groups by word identity and orders by most recent mistake with a stable identity tie-breaker. Parameterized keyset continuation bounds each request to 100 candidates plus one lookahead. Simulator events are excluded.

No additional event table, dictionary DDL, migration or version change is needed for this query. The development policy remains zero backward compatibility, and the physical dictionary schema version remains 1. Existing evidence captures outcomes and mistake counts; it does not supply a complete classified mistake taxonomy. Classified pedagogical diagnostics retain their separate design and evidence gates. This implementation does not reinterpret generic mistakes as tone, stroke or lexical errors.
