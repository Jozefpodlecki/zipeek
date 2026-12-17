# ISS-024 - Icon Pairs mastery disclaimer

**Status:** Open  
**Priority:** P2  
**Area:** Games  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The label “Local practice. Icon associations are curated and are not automatically treated as HSK mastery.” seems unnecessary.

## Expected behavior

Reduce visual noise without falsely implying that curated associations provide mastery evidence.

## Visual evidence

![Screenshot of Icon Pairs mastery disclaimer](../assets/screenshots/ISS-024-icon-pairs-mastery-disclaimer.png)

[Open screenshot](../assets/screenshots/ISS-024-icon-pairs-mastery-disclaimer.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/games/catalogue/icon_pairs`.
- Related authored E2E: `crates/zipeek-e2e/tests/icon_pairs_journey.rs` (not executed in this reconciliation).
- Remaining specific check: Existing history/assistance journey is relevant. Verify absence of redundant gameplay disclaimer while score and consent remain separate from mastery.

## Resolution

Unresolved. No passing browser evidence recorded.

R816 WIP: Removed the visible gameplay mastery disclaimer; existing completed-round history policy retained. Compiler and browser acceptance pending.
