# Sentence Bank and Practice presentation

Status: open (source and acceptance pending).

## Dependencies

02–06

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-web/src/sentence_bank/`, translation pages, `zipeek-application/src/practice/sentence_material.rs`, shared UI and presentation registries.

## Implementation

Render primary/alternate forms, optional pronunciation and language-labelled translations through shared presentation. Update editor and material selection to explicit language and supported capabilities; retain revision fencing and diagnostic hooks. Use Tailwind and shared controls.

## Acceptance criteria

No empty mandatory pronunciation display; language-specific exercises gated; collection selection and edit/save work at both base paths; no custom CSS.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.
