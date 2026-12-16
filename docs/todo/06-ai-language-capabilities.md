# Language-aware AI and plugin boundary

Status: open (source and acceptance pending).

## Dependencies

02–05

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-ai-protocol/src/sentence_assessment/`, `zipeek-core/src/material/`, plugin crates and AI service consumers.

## Implementation

Separate generic assessment request/response validation from Mandarin-specific prompts, Han admission and Pinyin validation. Pass explicit source and explanation/translation languages; register supported capabilities; reject unsupported requests before provider call. Remove transitional Mandarin constructors from generic consumers.

## Acceptance criteria

Mandarin behavior retained; non-Mandarin fixture validates without Han/Pinyin; unsupported capabilities fail clearly; malformed provider output rejected.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.
