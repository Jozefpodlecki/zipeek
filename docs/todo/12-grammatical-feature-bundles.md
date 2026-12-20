# Grammatical feature bundles (E6-1)

Status: open; R898 WIP activates the shared feature, value and role registries and construction-level slot constraints. E6 lexical feature bundles, applicability, protocol serialization/validation and runtime evaluation remain open; E5 lexical foundations (task 09) remain prerequisites.

## Objective

Implement canonical feature dimensions, values, roles and checked bundles from the existing linguistic blueprint. Keep inherent lexical features distinct from agreement and role-dependent features. Do not invent a second feature taxonomy or a production inflection engine.

## Source entry points

`crates/zipeek-db-gen/tests/fixtures/linguistic-blueprint/domains.sql`, the Polish and Swahili fixtures in that directory, `crates/zipeek-data-protocol/src/{model,wire,codec,validation}.rs`, `crates/zipeek-data-compiler/src/`, `crates/zipeek-db/src/dictionary/schema.sql`, and `crates/zipeek-db-gen/src/`. Read E6-1 in the linguistic architecture roadmap before implementation.

## Implementation

Inspect existing feature and registry contracts and E5 ownership. Add typed dimensions, values, participant roles and validated bundles in the canonical protocol; coordinate serialization, compiler materialization and dictionary readers when activating storage. Validate dimension/value ownership, role specificity and duplicate/conflicting assignments. Preserve explicit unknown and absent states. Optional domains can remain empty for Mandarin. Preserve schema version 1, existing identities, licensing and dependency pins.

## Compilation and acceptance

Compile protocol, compiler, generator and database consumers and affected test targets. Run focused bundle/ownership fixtures, including lexical gender versus agreement and role-specific Swahili features. If dictionary DDL changes, regenerate/install and inspect the actual dictionary structure. Record remaining realization and runtime acceptance separately; productive morphology is a later E6 package.

## Detailed remaining-work contract

**Objective:** Implement checked canonical feature bundles after E5 foundations are settled.

### Owning specifications

- [linguistic-blueprint.md](../dictionary-data/schema/linguistic-blueprint.md)
- [linguistic-architecture-roadmap.md](../project-management/linguistic-architecture-roadmap.md)

### Verified source entry paths

- `crates/zipeek-db-gen/tests/fixtures/linguistic-blueprint/domains.sql`
- `crates/zipeek-db/src/dictionary/schema.sql`

### Implementation sequence and requirements

1. Inventory existing dimension/value/role definitions and E5 ownership; map blueprint fixtures to protocol types before changing storage.
2. Implement typed dimensions, values, roles and validated bundles; reject mismatched ownership, duplicate and conflicting assignments while preserving unknown versus absent.
3. Trace serialization, compiler materialization, generator and readers; activate storage only in accordance with the blueprint and retain schema version 1.

### Acceptance test matrix

- [ ] Polish lexical gender versus agreement.
- [ ] role-specific Swahili features.
- [ ] wrong dimension/value.
- [ ] invalid role.
- [ ] duplicate/conflicting assignment.
- [ ] unknown versus absent.
- [ ] empty optional Mandarin domain.
- [ ] wire/read-back parity.

### Scope, decisions and closure

E5-A1 alone is not sufficient prerequisite; productive morphology and later E6 applicability work are excluded. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.


## R898 grammar foundation

The dictionary now owns normalized construction identities, categories/functions, realizations, localizations, teaching examples, explicit precedence, agreement and typed slot constraints. The canonical feature/value/role names match the blueprint; do not create parallel feature taxonomies. Header-only sources for unpopulated optional domains are legitimate. The legacy compiled pedagogy catalogue and region-index bitset have been removed. See [dictionary schema](../dictionary-data/schema/schema.md). Follow up with the lexical feature bundle contract and typed realization/diagnostic readers, authored non-Mandarin fixtures, capability admission, source provenance refinements, and actual native/WASM/DuckDB verification. Do not mark the task complete from schema-only fixtures or describe literal marker evidence as grammar verification.
