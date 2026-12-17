# ISS-019 - Grammar examples playback and controls

**Status:** Open  
**Priority:** P1  
**Area:** Courses  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

AI-generated examples do not have playable audio. Could “Generate again” and “Generate example” use icons instead, such as a repeat or dice icon? The “Correct. You can continue.” message is unnecessary. Could the Hanzi font size also be configurable?

## Expected behavior

Enable playback, compact regenerate control, avoid redundant feedback, support readable Hanzi size.

## Visual evidence

![Screenshot of Grammar examples playback and controls](../assets/screenshots/ISS-019-grammar-examples-playback-and-controls.png)

[Open screenshot](../assets/screenshots/ISS-019-grammar-examples-playback-and-controls.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/courses/grammar_presentation.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/course_interactions.rs` (not executed in this reconciliation).
- Remaining specific check: Current course entry suite is not a grammar playback journey. Verify example audio, regenerate, feedback removal and sizing if the feature remains in the current course presentation.

## Resolution

Unresolved. No passing browser evidence recorded.
