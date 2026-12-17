# ISS-002 - Practice path layout and empty guidance

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The Practice path contains an unexplained empty panel. The text colour of “Choose a practice path to continue to exercises.” does not match the theme, and the guidance does not seem user-friendly.

## Expected behavior

No purposeless empty surface, theme-consistent instruction contrast, and clear path selection.

## Visual evidence

![Screenshot of Practice path layout and empty guidance](../assets/screenshots/ISS-002-practice-path-layout-and-empty-guidance.png)

[Open screenshot](../assets/screenshots/ISS-002-practice-path-layout-and-empty-guidance.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/components/setup/path_selector.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/suites/practice/setup.rs` (not executed in this reconciliation).
- Remaining specific check: Path selectors and staged setup are covered; inspect the actual empty-state space, contrast and keyboard focus on both paths.

## Resolution

Unresolved. No passing browser evidence recorded.
