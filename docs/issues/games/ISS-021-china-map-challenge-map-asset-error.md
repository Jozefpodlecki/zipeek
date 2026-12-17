# ISS-021 - China Map Challenge map asset error

**Status:** Open  
**Priority:** P0  
**Area:** Games  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

China Map Challenge displays the error “Map asset has an invalid schema: expected value at line 1 column 1”.

## Expected behavior

Install valid generated geography assets and verify both root and /zipeek/ paths in browser.

## Visual evidence

![Screenshot of China Map Challenge map asset error](../assets/screenshots/ISS-021-china-map-challenge-map-asset-error.png)

[Open screenshot](../assets/screenshots/ISS-021-china-map-challenge-map-asset-error.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/games/catalogue/province_quest`.
- Related authored E2E: `crates/zipeek-e2e/tests/province_quest_gameplay.rs` (not executed in this reconciliation).
- Remaining specific check: Dedicated setup/gallery and complete/endless game journeys exist. Verify actual generated geography schema, asset installation, root and Pages delivery and no successful start with malformed asset.

## Resolution

Unresolved. No passing browser evidence recorded.
