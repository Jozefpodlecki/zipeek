# Pronunciation and translations

Status: partial source implementation; acceptance pending.

`material/analysis.rs` defines ordered generic pronunciations with form position, notation and optional variety, and translations with target language and natural/literal/intended kind. Shared Sentence Bank DDL, write plan and read projection carry these collections. `WrittenForm` writing-profile validation checks notation/variety admission at the service mutation boundary. The native generic assessment fixture exercises alternate forms and multilingual translations; execution is unverified. Mandarin/English remains the only registered provider capability.

Shared mutation registry admission now validates the complete writing profile, optional pronunciations and framework/level ownership. Native requests repeat dictionary admission before writing. Empty requested pronunciation sets produce a null-only vocabulary pronunciation schema, without empty JSON Schema enums. External translation-language registry policy and ordered native/WASM runtime acceptance remain open.

## Dependencies

02

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-core/src/material/{validated,analysis}.rs`, shared persistence plans, AI protocol, Sentence Bank views.

## Implementation

Audit registry admission across native/WASM entry points, including translation language codes and notation/variety ownership; verify optional evidence and ordered read-back. Complete configurable target-language capability and presentation coverage with 06/07. Preserve intended meaning separately from generated translations; do not introduce mandatory Pinyin or implicit English.

## Acceptance criteria

No pronunciation required; multiple notations and target languages round-trip; invalid registry codes rejected; Mandarin display remains available.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Detailed remaining-work contract

**Objective:** Preserve optional, ordered, language-qualified evidence without imposing Mandarin defaults.

### Owning specifications

- [linguistic-blueprint.md](../dictionary-data/schema/linguistic-blueprint.md)

### Verified source entry paths

- `crates/zipeek-core/src/material/analysis.rs`
- `crates/zipeek-db/src/sentence_bank/plan.rs`
- `crates/zipeek-db/src/sentence_bank/sql.rs`
- `crates/zipeek-db/src/native/sentence_bank/tests.rs`

### Implementation sequence and requirements

1. Trace pronunciation form ownership and notation/variety admission from request through service, write plan and read projection; apply the same registry rules to every mutation entry point.
2. Trace translation language and kind admission; preserve Natural, Literal and Intended as distinct values and retain collection order.
3. Coordinate configurable target languages with 06 and rendering with 07; do not register an unsupported provider merely to expose a selector.

### Acceptance test matrix

- [ ] Empty pronunciation and translation collections.
- [ ] two forms with different registered notations.
- [ ] multiple target languages and kinds.
- [ ] unknown language/notation/variety.
- [ ] nonexistent form position.
- [ ] native/WASM ordered read-back.

### Scope, decisions and closure

Do not change evidence cardinality or duplicate policy without checking the owning contract; unresolved registry policy requires approval. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.

Native playback remaining: resolve Rodio/CPAL lockfile, compile desktop and Android, connect frontend adapter with request identity and completion semantics, verify fallback and Android lifecycle. Browser playback remains independent.
