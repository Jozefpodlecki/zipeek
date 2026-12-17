# ISS-015 - Word Sets data tools

**Status:** Open  
**Priority:** P2  
**Area:** Vocabulary  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

The Data tools layout needs improvement. Why is the right-hand panel not being used?

## Expected behavior

Simplify backup and restore access without nested clutter; use available workspace or a focused dialog.

## Visual evidence

![Screenshot of Word Sets data tools](../assets/screenshots/ISS-015-word-sets-data-tools.png)

[Open screenshot](../assets/screenshots/ISS-015-word-sets-data-tools.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/word_sets/page.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/personal_storage.rs` (not executed in this reconciliation).
- Remaining specific check: Snapshot round-trip and failure cases are separate from Word Sets JSON tools. Verify actual backup/import entry placement, category consent and error handling without modifying private data.

## Resolution

Unresolved. No passing browser evidence recorded.
