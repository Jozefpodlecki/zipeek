# ISS-028 - Translate Sentence does not work

**Status:** Open  
**Priority:** P0  
**Area:** Translation  
**Reported:** 2026-11-17  
**Decision:** D53

## Reported observation

Translate Sentence does not work, and an unexpected warning or error appears in the browser console.

## Expected behavior

Confirm service connection, typed action callback behavior and successful translation in Chrome.

## Visual evidence

![Screenshot of Translate Sentence does not work](../assets/screenshots/ISS-028-translate-sentence-does-not-work.png)

[Open screenshot](../assets/screenshots/ISS-028-translate-sentence-does-not-work.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/translation/pages/sentence_translator`.
- Related authored E2E: `crates/zipeek-e2e/tests/translation_fixture.rs` (not executed in this reconciliation).
- Remaining specific check: Deterministic translation fixture has valid, malformed-response and recovery scenarios. Standalone translator service and current Chrome console/network evidence still required; fixture success alone would not prove real provider connectivity.

## Resolution

Unresolved. No passing browser evidence recorded.
