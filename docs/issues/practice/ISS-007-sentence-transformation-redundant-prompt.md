# ISS-007 - Sentence Transformation redundant prompt

**Status:** Open  
**Priority:** P2  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The “Select Chinese tiles below” label in Sentence Transformation is unnecessary.

## Expected behavior

Remove the redundant instructional label without losing screen-reader context.

## Visual evidence

No specific screenshot supplied for this observation.

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/session_ui/sentence_transformation.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/exercise_type_journeys.rs` (not executed in this reconciliation).
- Remaining specific check: Exercise journey covers tile restoration; check absence of redundant instruction in rendered prompt while preserving accessible name.

## Resolution

Unresolved. No passing browser evidence recorded.
