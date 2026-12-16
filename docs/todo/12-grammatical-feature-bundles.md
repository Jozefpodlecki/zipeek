# Grammatical feature bundles (E6-1)

Status: open; approved linguistic architecture work, pending E5 lexical foundations (task 09).

## Objective

Implement canonical feature dimensions, values, roles and checked bundles from the existing linguistic blueprint. Keep inherent lexical features distinct from agreement and role-dependent features. Do not invent a second feature taxonomy or a production inflection engine.

## Source entry points

`crates/zipeek-db-gen/tests/fixtures/linguistic-blueprint/domains.sql`, the Polish and Swahili fixtures in that directory, `crates/zipeek-data-protocol/src/{model,wire,codec,validation}.rs`, `crates/zipeek-data-compiler/src/`, `crates/zipeek-db/src/dictionary/schema.sql`, and `crates/zipeek-db-gen/src/`. Read E6-1 in the linguistic architecture roadmap before implementation.

## Implementation

Inspect existing feature and registry contracts and E5 ownership. Add typed dimensions, values, participant roles and validated bundles in the canonical protocol; coordinate serialization, compiler materialization and dictionary readers when activating storage. Validate dimension/value ownership, role specificity and duplicate/conflicting assignments. Preserve explicit unknown and absent states. Optional domains can remain empty for Mandarin. Preserve schema version 1, existing identities, licensing and dependency pins.

## Compilation and acceptance

Compile protocol, compiler, generator and database consumers and affected test targets. Run focused bundle/ownership fixtures, including lexical gender versus agreement and role-specific Swahili features. If dictionary DDL changes, regenerate/install and inspect the actual dictionary structure. Record remaining realization and runtime acceptance separately; productive morphology is a later E6 package.
