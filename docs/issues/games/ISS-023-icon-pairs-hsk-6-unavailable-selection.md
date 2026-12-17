# ISS-023 - Icon Pairs HSK 6 unavailable selection

**Status:** Open  
**Priority:** P1  
**Area:** Games  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

After selecting HSK 6, I received the error “Unable to start this HSK level”.

## Expected behavior

Provide enough curated pairs or clearly disable unsupported levels with counts and a fallback.

## Visual evidence

![Screenshot of Icon Pairs HSK 6 unavailable selection](../assets/screenshots/ISS-023-icon-pairs-hsk-6-unavailable-selection.png)

[Open screenshot](../assets/screenshots/ISS-023-icon-pairs-hsk-6-unavailable-selection.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/games/catalogue/icon_pairs`.
- Related authored E2E: `crates/zipeek-e2e/tests/icon_pairs_journey.rs` (not executed in this reconciliation).
- Remaining specific check: Curated round and assistance journeys do not prove HSK 6 coverage. Run actual dictionary availability check; distinguish insufficient compatible board from service error.

## Resolution

Unresolved. No passing browser evidence recorded.

R816 WIP: Expanded catalogue and compatible-board availability checks implemented; actual HSK coverage remains limited by the installed dictionary. Compiler and browser acceptance pending.
