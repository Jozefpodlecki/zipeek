# ISS-025 - Classifier Market presentation and inventory

**Status:** Open  
**Priority:** P2  
**Area:** Games  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The Classifier Market interface needs improvement, particularly the progress bar. Could the hint play audio? I do not think the game includes all possible classifiers.

## Expected behavior

Redesign feedback/progress, consider audio, audit classifier coverage against the source.

## Visual evidence

![Screenshot of Classifier Market presentation and inventory](../assets/screenshots/ISS-025-classifier-market-presentation-and-inventory.png)

[Open screenshot](../assets/screenshots/ISS-025-classifier-market-presentation-and-inventory.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/games/catalogue/mini_games/classifier_page.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/mini_game_scenarios/classifier.rs` (not executed in this reconciliation).
- Remaining specific check: Starter uses CLASSIFIER_QUESTIONS and selected vocabulary filters question indices; count is not complete classifier coverage. Audit authored inventory and requested layout/audio separately.

## Resolution

Unresolved. No passing browser evidence recorded.
