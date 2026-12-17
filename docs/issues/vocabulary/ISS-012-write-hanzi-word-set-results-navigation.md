# ISS-012 - Write Hanzi Word Set results navigation

**Status:** Open  
**Priority:** P1  
**Area:** Vocabulary  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

In Write Hanzi, the My Word Sets section of Vocabulary Market needs either vertical scrolling or pagination.

## Expected behavior

Provide reachable results using scroll containment or pagination and keyboard navigation.

## Visual evidence

![Screenshot of Write Hanzi Word Set results navigation](../assets/screenshots/ISS-012-write-hanzi-word-set-results-navigation.png)

[Open screenshot](../assets/screenshots/ISS-012-write-hanzi-word-set-results-navigation.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/session_ui/local_session/registry`.
- Related authored E2E: `crates/zipeek-e2e/tests/writing_interactions.rs` (not executed in this reconciliation).
- Remaining specific check: Hosted and standalone writing journeys exist. Verify long Word Set selection lists, scroll/focus and results navigation against plugin writing UI.

## Resolution

Unresolved. No passing browser evidence recorded.
