# Occurrence-based lexical and grammar annotations

Status: in progress (partial source implementation; acceptance pending).

Core and AI observations now require checked nonempty half-open Unicode scalar spans. Shared native/WASM SQL preserves offsets and form position; repeated surfaces are supported and validated at write/read boundaries. Grammar evidence uses the reported occurrence; UI vocabulary keys use spans. Multiple written forms now survive transport; the existing Mandarin assessment explicitly targets primary form zero. Remaining: annotations on alternate forms, canonical optional lexical/sense references coordinated with 09, analysis identity and provenance from 04. The current adapter owns primary form zero only.

## Dependencies

02, 04; coordinate E5 stable lexical identities

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-core/src/material/analysis.rs`, `zipeek-db/src/sentence_bank/`, lexical registry, AI protocol.

## Implementation

Replace unique word observations with analysis-owned ordered spans referencing written forms. Specify Unicode scalar offsets and validate boundaries against exact text. Store contextual meaning, optional stable lexical/sense IDs and grammar spans. Do not reference replaceable dictionary row IDs.

## Acceptance criteria

Repeated identical words retained separately; supplementary Unicode offsets valid; invalid spans rejected; grammar can span multiple tokens.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.
