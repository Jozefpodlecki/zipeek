# Occurrence-based lexical and grammar annotations

Status: partial source implementation; acceptance pending.

Core observations already carry form positions and checked Unicode scalar spans. Vocabulary observations optionally carry entry/sense references and dictionary fingerprint. Shared SQL stores and projects these fields; `dictionary/lexical_reference.rs` implements batched resolution and fingerprint/entry/sense ownership checks, with service mutation admission. Native fixtures cover alternate-form occurrences, ambiguous resolution and wrong fingerprint/sense ownership. The Mandarin adapter remains primary-form oriented.

Occurrence resolution now stages the whole result before publishing it, preserving the input on an invalid/conflicting batch. Native mutation requests independently check fingerprint, entry and sense ownership. Mandarin admission validates every submitted written form, and all provider responses reject invented canonical lexical references. Form-owned evidence presentation and ordered corrections are implemented; stable rebuild reconciliation remains dependent on E5.

## Dependencies

02, 04; coordinate E5 stable lexical identities

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-core/src/material/analysis.rs`, `zipeek-db/src/sentence_bank/`, lexical registry, AI protocol.

## Implementation

Verify occurrence and reference admission across native/WASM boundaries, including alternate forms and repeated surfaces. Complete alternate-form provider annotation production and coordinate analysis lifecycle with 04. Coordinate stable rebuild identity and reference reconciliation with the E5 roadmap (09 is the inventory prerequisite, not the entire identity cutover). Do not use replaceable row IDs or guess ambiguous references.

## Acceptance criteria

Repeated identical words retained separately; supplementary Unicode offsets valid; invalid spans rejected; grammar can span multiple tokens.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Detailed remaining-work contract

**Objective:** Preserve exact form-owned occurrences and avoid guessing dictionary identity.

### Owning specifications

- [linguistic-blueprint.md](../dictionary-data/schema/linguistic-blueprint.md)
- [linguistic-architecture-roadmap.md](../project-management/linguistic-architecture-roadmap.md)

### Verified source entry paths

- `crates/zipeek-core/src/material/analysis.rs`
- `crates/zipeek-db/src/dictionary/lexical_reference.rs`
- `crates/zipeek-db/src/sentence_bank/plan.rs`
- `crates/zipeek-db/src/native/sentence_bank/tests.rs`

### Implementation sequence and requirements

1. Trace scalar spans against the owning form, including surface matching and grammar fragments; retain separate repeated occurrences.
2. Audit batch resolution and entry/sense/fingerprint ownership at mutation and read-back boundaries; ambiguous candidates remain unresolved.
3. Extend provider production to alternate forms only through registered capabilities; fence results against the assessed revision.
4. Use 09 inventory to identify rebuild hazards; defer stable identity cutover to the subsequent approved E5 packages.

### Acceptance test matrix

- [ ] Repeated identical surface at different offsets.
- [ ] supplementary scalar.
- [ ] out-of-range or wrong-form span.
- [ ] multi-token grammar.
- [ ] ambiguous reference.
- [ ] wrong sense owner or fingerprint.
- [ ] alternate-form round-trip.

### Scope, decisions and closure

Do not invent a rebuild mapping or treat E5-A1 as canonical identity settlement. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.
