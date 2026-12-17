# ISS-022 - Icon Pairs listening and readability settings

**Status:** Open  
**Priority:** P2  
**Area:** Games  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

Icon Pairs settings are missing options to play audio when Hanzi is clicked, show Pinyin and configure the font size.

## Expected behavior

Provide per-game audio, Pinyin and tile text-size controls.

## Visual evidence

![Screenshot of Icon Pairs listening and readability settings](../assets/screenshots/ISS-022-icon-pairs-listening-and-readability-settings.png)

[Open screenshot](../assets/screenshots/ISS-022-icon-pairs-listening-and-readability-settings.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/games/catalogue/icon_pairs`.
- Related authored E2E: `crates/zipeek-e2e/tests/icon_pairs_journey.rs` (not executed in this reconciliation).
- Remaining specific check: The feature crate owns settings as recorded below; verify saved Pinyin/audio/size controls, playback and layout in the current gallery and game.

## Resolution

Unresolved. No passing browser evidence recorded.

R816 WIP: Pinyin, click-to-pronounce and Hanzi size configuration implemented in the new game feature crate. Compiler and browser acceptance pending.
