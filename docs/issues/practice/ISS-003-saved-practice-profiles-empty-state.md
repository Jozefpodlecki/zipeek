# ISS-003 - Saved Practice profiles empty state

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The Saved Practice profiles section is also not user-friendly.

## Expected behavior

Display a useful empty state with direct next action and clear hierarchy.

## Visual evidence

![Screenshot of Saved Practice profiles empty state](../assets/screenshots/ISS-003-saved-practice-profiles-empty-state.png)

[Open screenshot](../assets/screenshots/ISS-003-saved-practice-profiles-empty-state.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/session_ui/setup/profiles.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/practice_profile_vocabulary.rs` (not executed in this reconciliation).
- Remaining specific check: Saved profile restoration and rapid launch scenarios exist; the no-profiles view and action need a dedicated visual check.

## Resolution

Unresolved. No passing browser evidence recorded.
