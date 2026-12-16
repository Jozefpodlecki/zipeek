# Personal storage integrity and acceptance

Status: open (source and acceptance pending).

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
