# Proficiency and assessment provenance

Status: in progress (partial source implementation; acceptance pending).

Framework rows are active; HSK 7–9 maps to canonical 7-9 while reported level is preserved. Remaining: generic framework DTO, validation, analysis identity, provenance and rubric design.

## Dependencies

03

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-core/src/material/analysis.rs`, `zipeek-db/src/sentence_bank/`, E3 registry, AI protocol.

## Implementation

Replace HSK and difficulty columns with analysis-owned framework/level rows. Add analysis identity, revision binding, explanation language and provider/model provenance where known. Define accepted versus rejected assessment lifecycle without treating structural validation as AI verification.

## Acceptance criteria

Multiple frameworks or none; invalid level/framework pair rejected; stale analysis cannot be used for revised text; no invented provenance.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Reuse Zipeek Difficulty Framework (ZDF)

The independent four-label difficulty contract has been removed from active DDL, core, AI prompts/schema, SQL plans/decoders, UI and fixtures. Sentence difficulty is unassessed until a reviewed ZDF methodology exists. Do not map those labels to arbitrary ZDF scores. ZDF currently supports Hanzi, Vocabulary and Grammar, not Sentence; its v1 reference population is Mandarin-specific. Extend the shared scoring and validation contracts with an explicitly reviewed sentence methodology and language/reference-population scope. Inspect `zipeek-data-protocol/src/difficulty/`, `zipeek-data-compiler/data/difficulty/`, `zipeek-data-compiler/src/difficulty.rs`, `zipeek-ai-protocol/src/prompts/` and `docs/learning-practice/pedagogy/difficulty-framework.md`. Keep personal sentence assessment records separate from canonical dictionary assessments. Store methodology identity/version, metric values, provenance and revision; derive aggregate using the shared scorer, preserving unknown values. Do not invent weights or calibration or conflate proficiency with difficulty. Audit wire/protobuf and exhaustive entity matches before extending the shared entity enum. Acceptance: no independent four-label contract, no guessed HSK/ZDF conversion, incomplete metric coverage yields no aggregate, stale revision rejected, and native/WASM read-back agrees.
