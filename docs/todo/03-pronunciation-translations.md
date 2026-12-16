# Pronunciation and translations

Status: in progress (partial source implementation; acceptance pending).

Generic sentence records now carry ordered written forms and an optional explicit Mandarin assessment. Unassessed multilingual sentences persist without pronunciation or translation rows; intended meaning stays separate from generated translation. Remaining: replace the Mandarin capability payload with generic ordered pronunciation/translation collections, written-form ownership, canonical notation/variety validation and UI. Existing Mandarin assessment remains the only supported analysis capability.

## Dependencies

02

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-core/src/material/{validated,analysis}.rs`, shared persistence plans, AI protocol, Sentence Bank views.

## Implementation

Introduce optional ordered form pronunciation records with notation and variety codes; translations carry target language and natural/literal/intended kind. Remove mandatory Pinyin and implicit English from active schema and records. Use existing registries, not independent enums.

## Acceptance criteria

No pronunciation required; multiple notations and target languages round-trip; invalid registry codes rejected; Mandarin display remains available.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.
