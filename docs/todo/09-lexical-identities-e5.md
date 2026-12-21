# Canonical lexical identities (E5-A1)

Status: E5-A1 direct producer/consumer inventory and replacement map documented; indirect carrier review and acceptance pending.

See the [current ownership inventory](../dictionary-data/schema/lexical-identity-ownership.md) for cardinalities, generator mappings, direct source paths, representative existing fixtures and explicit E5 settlement decisions. No identities or DDL changed.

## Dependencies

Sentence Bank stable reference contract agreed; 05 may depend on this work

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`docs/dictionary-data/schema/linguistic-blueprint.md`, `docs/project-management/linguistic-architecture-roadmap.md`, data protocol/compiler, db-gen and dictionary repository.

## Implementation

Inventory entry/form IDs, spelling fields, source relationships, all SQL and typed consumers. Document exact cardinalities, ownership and replacement map with representative source fixtures. Resolve identity assumptions before DDL changes. Canonical form allocation, orthography representations, sense normalization and rebuild acceptance belong to subsequent E5 packages, not this inventory. Preserve existing identities and source evidence.

## Acceptance criteria

Concrete producer/consumer inventory, representative source fixtures, explicit cardinalities and ownership, replacement map, and no unresolved identity assumptions hidden in DDL. No schema or dependency changes required for this inventory.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Detailed remaining-work contract

**Objective:** Deliver E5-A1 inventory, not an identity implementation.

### Owning specifications

- [linguistic-architecture-roadmap.md](../project-management/linguistic-architecture-roadmap.md)
- [linguistic-blueprint.md](../dictionary-data/schema/linguistic-blueprint.md)
- [lexical-protocol.md](../dictionary-data/schema/lexical-protocol.md)

### Verified source entry paths

- `crates/zipeek-db/src/dictionary/lexical_reference.rs`
- `crates/zipeek-db/src/dictionary/schema.sql`

### Implementation sequence and requirements

1. Inventory protocol/compiler/generator producers, persisted tables and SQL/typed consumers for entry, spelling, form, sense and source identity. Include path and symbol or query for each.
2. For each relationship record current key, cardinality, owner, allocation authority, lifecycle and rebuild assumptions; distinguish observed facts from target blueprint.
3. Provide representative source fixtures and a replacement map from current fields to proposed E5 ownership, with affected consumers and unresolved decisions.
4. Record dependencies on E4 acceptance and subsequent E5 packages; do not allocate new IDs or alter DDL in A1.

### Acceptance test matrix

- [ ] Inventory covers producer-to-reader paths.
- [ ] representative homograph/multiple-form/multiple-sense/source-evidence cases.
- [ ] every replacement has an owner or explicit unresolved decision.
- [ ] no source identity changes.

### Scope, decisions and closure

Deliver the inventory in the owning linguistic documentation, with review evidence; no schema or dependency changes. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.
