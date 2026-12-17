# Language-aware AI and plugin boundary

Status: partial source implementation; acceptance pending.

Generic assessment validation and registration exist; `sentence_assessment/registration.rs` registers Mandarin/English in the protocol crate. Generic evidence is now represented and persisted as described in 03–05. Independent plugin registration and non-Mandarin provider capabilities are not complete.

## Dependencies

02–05

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-ai-protocol/src/sentence_assessment/`, `zipeek-core/src/material/`, plugin crates and AI service consumers.

## Implementation

Complete independent plugin registration/composition and configurable explanation/translation language dispatch. Audit generic consumers for Mandarin-specific constructors and assumptions; verify unsupported requests fail before provider calls. Complete pronunciation/translation provenance dependencies and saved exercise capability dispatch. Retain generic validation separate from Mandarin prompts, Han admission and Pinyin validation.

## Acceptance criteria

Mandarin behavior retained; non-Mandarin fixture validates without Han/Pinyin; unsupported capabilities fail clearly; malformed provider output rejected.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Detailed remaining-work contract

**Objective:** Make assessment capabilities product-composed and language-aware while preserving generic validation.

### Owning specifications

- [registration.md](../architecture/plugins/registration.md)
- [dependency-boundaries.md](../architecture/plugins/dependency-boundaries.md)
- [product-composition.md](../architecture/plugins/product-composition.md)
- [plugin-policy.md](../project-management/decisions/plugin-policy.md)

### Verified source entry paths

- `crates/zipeek-ai-protocol/src/sentence_assessment/registration.rs`
- `crates/zipeek-core/src/material/analysis.rs`

### Implementation sequence and requirements

1. Inventory the current product_registry and MANDARIN_ENGLISH registration, consumers, plugin manifests and feature edges; identify the owning composition boundary before moving registration.
2. Resolve requested source, explanation and translation languages against registered capabilities before invoking transport; unsupported combinations return an explicit failure.
3. Keep generic identity and evidence validation independent of Mandarin prompt and Pinyin checks; route saved exercise capabilities through the same admitted product composition.

### Acceptance test matrix

- [ ] Existing Mandarin/English request.
- [ ] generic non-Han fixture.
- [ ] unsupported language pair with zero provider calls.
- [ ] malformed response.
- [ ] omitted-plugin build and unavailable saved capability.

### Scope, decisions and closure

No new production language provider, plugin dependency or capability identifier without approved scope; resolve interface choices against plugin policy. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.
