# Canonical lexical identities (E5-A1)

Status: open (source and acceptance pending).

## Dependencies

Sentence Bank stable reference contract agreed; 05 may depend on this work

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`docs/dictionary-data/schema/linguistic-blueprint.md`, `docs/project-management/linguistic-architecture-roadmap.md`, data protocol/compiler, db-gen and dictionary repository.

## Implementation

Inspect current E5-A1 contract and fixture before editing. Implement canonical lexical identity, written form and sense boundaries across protocol, compiler, generator and read models; preserve existing source evidence and deterministic identity assignment. Keep dictionary physical schema version 1.

## Acceptance criteria

Regenerate/install dictionary; verify identities survive rebuild, references resolve, Browse and FTS work; no dependency changes.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.
