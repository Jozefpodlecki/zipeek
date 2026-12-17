# ISS-006 - Sentence Transformation answer method layout

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The Answer method control should use a horizontal button group instead of three radio buttons.

## Expected behavior

Provide a horizontal accessible segmented control that wraps on narrow screens.

## Visual evidence

![Screenshot of Sentence Transformation answer method layout](../assets/screenshots/ISS-006-sentence-transformation-answer-method-layout.png)

[Open screenshot](../assets/screenshots/ISS-006-sentence-transformation-answer-method-layout.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/session_ui/sentence_transformation.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/exercise_type_journeys.rs` (not executed in this reconciliation).
- Remaining specific check: Tile recovery journey exists. Verify actual Configure control semantics, horizontal wrapping, saved value and keyboard selection.

## Resolution

Unresolved. No passing browser evidence recorded.
