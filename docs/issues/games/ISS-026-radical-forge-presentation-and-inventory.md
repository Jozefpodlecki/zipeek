# ISS-026 - Radical Forge presentation and inventory

**Status:** Open  
**Priority:** P2  
**Area:** Games  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The Radical Forge interface needs improvement. Could it include an audio playback icon? I do not think the game covers all possible radicals.

## Expected behavior

Improve layout, optional audio, audit radicals/components coverage precisely.

## Visual evidence

![Screenshot of Radical Forge presentation and inventory](../assets/screenshots/ISS-026-radical-forge-presentation-and-inventory.png)

[Open screenshot](../assets/screenshots/ISS-026-radical-forge-presentation-and-inventory.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/games/catalogue/mini_games/radical_page.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/mini_game_scenarios/radical.rs` (not executed in this reconciliation).
- Remaining specific check: Portable radical state and shared game summary exist. Check actual authored radical inventory, readable progress and audio affordance; do not infer coverage of every radical.

## Resolution

Unresolved. No passing browser evidence recorded.
