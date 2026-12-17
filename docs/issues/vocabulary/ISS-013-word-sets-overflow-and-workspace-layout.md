# ISS-013 - Word Sets overflow and workspace layout

**Status:** Open  
**Priority:** P1  
**Area:** Vocabulary  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The Word Sets layout needs improvement. The right-hand panel has no vertical scrolling.

## Expected behavior

All words must be reachable through a single predictable scroll model; use empty horizontal space thoughtfully.

## Visual evidence

![Screenshot of Word Sets overflow and workspace layout](../assets/screenshots/ISS-013-word-sets-overflow-and-workspace-layout.png)

[Open screenshot](../assets/screenshots/ISS-013-word-sets-overflow-and-workspace-layout.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/word_sets/page.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/practice_profile_vocabulary.rs` (not executed in this reconciliation).
- Remaining specific check: Word Sets has a dedicated page/controller; profile test exercises collection membership, not long-list layout. Check nested scrolling, overflow and narrow width directly.

## Resolution

Unresolved. No passing browser evidence recorded.
