# ISS-016 - Browse meaning presentation

**Status:** Open  
**Priority:** P1  
**Area:** Vocabulary  
**Reported:** 2026-11-17  
**Decision:** [Declarative presentation policy](../../project-management/decisions/presentation-policy.md)

## Reported observation

Browse displays both meanings and an “Explore meanings” widget, which seems redundant.

## Expected behavior

Avoid showing an already visible meaning twice; expansion should expose additional useful data only.

## Visual evidence

![Screenshot of Browse meaning presentation](../assets/screenshots/ISS-016-browse-meaning-presentation.png)

[Open screenshot](../assets/screenshots/ISS-016-browse-meaning-presentation.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/dictionary`.
- Related authored E2E: `crates/zipeek-e2e/tests/browse_interactions/detail.rs` (not executed in this reconciliation).
- Remaining specific check: Existing detail journey and prior source resolution support separate meaning/detail navigation. Verify configurable summary, no duplicate widget and accessible direct link.

## Resolution

The current source uses a configurable first meaning summary in the Browse row and the existing direct detail link to complete normalized sense information. There is no duplicate inline Explore meanings widget. Settings controls summary visibility; the existing fixture regression checks summary and separate detail navigation. Browser acceptance is still outstanding; leave this issue open until verified.
