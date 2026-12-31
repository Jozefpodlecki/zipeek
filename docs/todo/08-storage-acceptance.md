# Personal storage integrity and acceptance

Status: partial source implementation and existing test coverage; acceptance pending.

Native Sentence Bank mutation requests now repeat shared registry and canonical lexical-reference admission against the installed dictionary before personal writes. Personal transaction plans, sequence allocation, rollback, checkpoint and reopen mechanisms are retained; no schema, FK or personal data reset changes. Native/WASM durability, concurrency and corruption scenarios remain unexecuted in the compilation-only scope.

## Dependencies

01–07

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

Native/WASM Sentence Bank repositories, shared plans, personal storage docs and existing native/E2E tests.

## Implementation

Audit transaction guards, orphan detection, revision and read-back checks, sequence allocation and deletion order. Decide physical foreign keys only after verifying DuckDB update/delete constraints. Document explicit development reset and backup implications; never reset automatically.

## Acceptance criteria

Run native/WASM checks, rollback and concurrent writes, membership ordering, reopen persistence and history preservation; no compatibility schema or silent data deletion.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Current execution evidence and remaining gates

Numeric identity creation and exact decimal transport compile in native services, Tauri and WASM frontend. Native Sentence Bank tests cover sequence allocation above JavaScript safe integer precision, ordered repeated-word spans, rollback, stale revisions, deletion and independent history erasure. Browser OPFS reopen, concurrent tabs, both deployment base paths and desktop flows remain unverified. Existing development stores require explicit backup/reset for changed DDL; never reset automatically. Continue auditing multiple-form and annotation ownership as tasks 02-07 evolve.

Generic written forms: native tests now cover five languages, exact text/serde, ordered alternate forms, primary reordering, alternate lookup/search, language/orthography-scoped duplicate checks, secondary collisions, canonical dictionary registry projection and corrupt form read-back. Browser and desktop acceptance of the registry-driven editor and both base paths remain open.

Current source also contains native fixtures `generic_assessment_preserves_alternate_occurrences_notations_translations_and_provenance`, `proficiency_supports_multiple_canonical_frameworks_without_independent_difficulty_labels` and `canonical_occurrence_resolution_is_batched_scope_checked_and_never_picks_an_ambiguous_entry`. Their execution against this archive is unverified. Audit service and repository boundaries, including direct native entry points; do not infer runtime integrity from fixture presence.

Automatic learner-event retention is implemented as an opt-in age/cadence/batch policy in existing preferences. Shared personal scheduling metadata and atomic deletion/reprojection preserve derived consistency; the desktop host owns its single job and the browser coordinates through existing Practice/history locks. All 15 native learning repository regressions pass, including cadence, oldest-first bounds and rollback. The root handoff records root/Pages timed-cleanup evidence. Packaged native cleanup/shutdown, multiple real WebViews, browser-tab contention and error-after-commit recovery remain acceptance gates; Android automation is unavailable. No dictionary schema/version, interchange or dependency-pin change was made.

## Detailed remaining-work contract

**Objective:** Demonstrate integrity of personal storage independently of packaged dictionary storage.

### Owning specifications

- [personal-data-storage.md](../dictionary-data/personal/personal-data-storage.md)
- [practice-session-storage.md](../architecture/modules/practice-session-storage.md)
- [testing.md](../testing-quality/acceptance/testing.md)

### Verified source entry paths

- `crates/zipeek-db/src/native/sentence_bank/repository.rs`
- `crates/zipeek-db/src/native/sentence_bank/tests.rs`
- `crates/zipeek-db/src/sentence_bank/plan.rs`
- `crates/zipeek-db/src/sentence_bank/sql.rs`

### Implementation sequence and requirements

1. Map transaction boundaries and mutation order for forms, analysis, annotations and memberships; compare native and WASM execution of shared plans.
2. Audit revision checks, identity allocation and read-back corruption handling; verify failures do not leave partial rows or orphaned children.
3. Exercise deletion and independent history erasure; preserve unrelated records.
4. Document OPFS reopen and concurrent-tab scenarios, backup/reset prerequisites and actual DuckDB constraint behavior before proposing physical foreign keys.

### Acceptance test matrix

- [ ] Rollback after partial write.
- [ ] stale revision.
- [ ] concurrent allocation above JS safe integer range.
- [ ] ordered memberships.
- [ ] orphan/corrupt read-back.
- [ ] deletion and independent history erasure.
- [ ] OPFS reopen.
- [ ] concurrent tabs.
- [ ] desktop and both base paths.

### Scope, decisions and closure

No automatic reset, migration for obsolete formats, or physical FK change without evidence and applicable approval. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.

## Native preference prerequisite and dependency review

The native `preferences` feature selects a specialised authoritative repository using Application-owned preference values and mutation policy. Its private file helper has no application imports. One host-composed instance serializes field mutations, rejects stale changed fields and replaces the file before publishing its revision. The semantic adapter hydrates and subscribes before frontend bootstrap; native failure never writes to WebView localStorage. Browser preference writes now use the existing Web Locks capability. Recording consent consumers receive the composed preference store rather than constructing independent browser stores.

The desktop implementation now includes shared voice/AI/Profile preferences, native onboarding, a host-owned window registry and Practice lease, domain invalidation, database maintenance admission, playback arbitration and geometry persistence. Settings read one reactive preference snapshot. Selected simultaneous native preference/lease operations and persistence-failure behavior have been exercised in independent Windows WebViews. The primary Practice custom frame, transition from Matching to Write Hanzi, independent Studio canvas input, primary exit cancellation and secondary closure with an active owner have also been exercised. These checks do not complete native filesystem storage or full multi-window acceptance.

Remaining work includes renderer-crash recovery, remaining Practice recovery/evidence and real-device handwriting journeys, multi-monitor/restart geometry, real audio supersession, initial hydration and deliberately reordered frontend responses, and a complete coordinated boundary for backup restoration and browser-held destructive cleanup. Full reset retains its exclusive browser-storage guard; do not remove it until the complete workflow is coordinated. Verify failure recovery and active-session preservation end to end. No task is accepted or removed; the inherited ten indexed tasks and three unindexed documents remain unchanged.

Android device coverage now includes native dictionary/personal-store readiness, Studio search/navigation, one canonical touch stroke with reset/replay, and both Matching pinyin variants with incorrect-pair recovery and next-round advancement. The harness preserves existing sessions and restores temporary preferences through native transactions. This does not close human handwriting calibration, destructive recovery, full lifecycle, microphone/audio or simultaneous-window acceptance; use the root handoff for exact evidence.
