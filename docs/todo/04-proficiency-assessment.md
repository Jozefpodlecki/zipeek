# Proficiency and assessment provenance

Status: partial source implementation; acceptance pending.

`SentenceAnalysis` has generic proficiency framework/level collections. Writing-profile validation checks registered pairs. `sentence_analyses` stores revision, acceptability, explanation language, methodology and optional paired provider/model; `sentence_proficiency` stores ordered unique framework rows. Native fixtures cover multiple frameworks and generic assessment provenance; execution is unverified.

Profile validation now rejects duplicate framework identities and malformed level registries; shared native/service admission checks structural assessment evidence. Saved-sentence editing assesses the next revision and saves against the original revision, preserving origin. Sentence ZDF entity/wire targets and a revision-bound scorer entry point already exist in source, but no reviewed sentence metric methodology is installed; scoring and calibration remain gated.

## Dependencies

03

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-core/src/material/analysis.rs`, `zipeek-db/src/sentence_bank/`, E3 registry, AI protocol.

## Implementation

Audit analysis identity and revision lifecycle, accepted versus rejected assessments, reported versus canonical level semantics, and provenance completeness across provider and storage boundaries. Retain unknown provenance rather than inventing it. Complete reviewed ZDF sentence methodology below; do not treat structural validation as AI verification.

## Acceptance criteria

Multiple frameworks or none; invalid level/framework pair rejected; stale analysis cannot be used for revised text; no invented provenance.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Reuse Zipeek Difficulty Framework (ZDF)

The independent four-label difficulty contract has been removed from active DDL, core, AI prompts/schema, SQL plans/decoders, UI and fixtures. Sentence difficulty is unassessed until a reviewed ZDF methodology exists. Do not map those labels to arbitrary ZDF scores. The installed ZDF methodology covers Hanzi, Vocabulary and Grammar; sentence target/wire/scorer foundations do not supply a sentence methodology, and its v1 reference population is Mandarin-specific. Extend the shared scoring and validation contracts with an explicitly reviewed sentence methodology and language/reference-population scope. Inspect `zipeek-data-protocol/src/difficulty/`, `zipeek-data-compiler/data/difficulty/`, `zipeek-data-compiler/src/difficulty.rs`, `zipeek-ai-protocol/src/prompts/` and `docs/learning-practice/pedagogy/difficulty-framework.md`. Keep personal sentence assessment records separate from canonical dictionary assessments. Store methodology identity/version, metric values, provenance and revision; derive aggregate using the shared scorer, preserving unknown values. Do not invent weights or calibration or conflate proficiency with difficulty. Audit wire/protobuf and exhaustive entity matches before extending the shared entity enum. Acceptance: no independent four-label contract, no guessed HSK/ZDF conversion, incomplete metric coverage yields no aggregate, stale revision rejected, and native/WASM read-back agrees.

## Detailed remaining-work contract

**Objective:** Make revision-bound assessment provenance trustworthy; keep proficiency distinct from difficulty.

### Owning specifications

- [difficulty-framework.md](../learning-practice/pedagogy/difficulty-framework.md)
- [linguistic-blueprint.md](../dictionary-data/schema/linguistic-blueprint.md)

### Verified source entry paths

- `crates/zipeek-core/src/material/analysis.rs`
- `crates/zipeek-db/src/sentence_bank/plan.rs`
- `crates/zipeek-db/src/native/sentence_bank/tests.rs`

### Implementation sequence and requirements

1. Trace accepted and rejected verdicts, revision checks and analysis replacement through service and repository; document any bypass and close it using the existing ownership boundary.
2. Validate each framework/level pair and preserve absence of assessment and unknown provider/model; distinguish reported evidence from canonical admission.
3. Specify the sentence ZDF methodology for review before implementing scoring; only after approval extend shared entity, wire, validation and scorer contracts as described above.

### Acceptance test matrix

- [ ] No framework.
- [ ] multiple frameworks.
- [ ] mismatched pair.
- [ ] stale revision.
- [ ] rejected verdict.
- [ ] missing provenance.
- [ ] incomplete ZDF metrics produce no aggregate after methodology approval.

### Scope, decisions and closure

ZDF weights, calibration, reference population and any new lifecycle semantics are approval gates, not delegated design choices. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.
