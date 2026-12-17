# ISS-014 - Word Set creation feedback

**Status:** Open  
**Priority:** P2  
**Area:** Vocabulary  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

Why is there no notification when a Word Set is created?

## Expected behavior

Show an accessible, non-blocking success notification after creation.

## Visual evidence

![Screenshot of Word Set creation feedback](../assets/screenshots/ISS-014-word-set-creation-feedback.png)

[Open screenshot](../assets/screenshots/ISS-014-word-set-creation-feedback.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/word_sets/controller.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/practice_profile_vocabulary.rs` (not executed in this reconciliation).
- Remaining specific check: Creation is a controller workflow; related tests do not establish a visible notification. Verify one success notification after committed creation and none for failed creation.

## Resolution

Unresolved. No passing browser evidence recorded.
