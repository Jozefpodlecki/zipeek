# ISS-017 - Browse five varied database words

**Status:** Open  
**Priority:** P1  
**Area:** Vocabulary  
**Reported:** 2026-11-17  
**Decision:** None recorded

## Reported observation

I expect Browse to query five random words from the database each time, but it appears to repeatedly select the same words.

## Expected behavior

Return five varied dictionary entries with clear repeat and seed behavior; do not silently hard-code the first page.

## Visual evidence

![Screenshot of Browse five varied database words](../assets/screenshots/ISS-017-browse-five-varied-database-words.png)

[Open screenshot](../assets/screenshots/ISS-017-browse-five-varied-database-words.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/dictionary`.
- Related authored E2E: `crates/zipeek-e2e/tests/browse_interactions.rs` (not executed in this reconciliation).
- Remaining specific check: Browse owns dictionary presentation and source queries. Verify five results from actual eligible dictionary material and variety over repeated independent requests; no claim of randomness based on UI smoke.

## Resolution

Unresolved. No passing browser evidence recorded.
