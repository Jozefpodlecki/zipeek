# ISS-020 - Rolling grammar course visibility evidence

**Status:** Open  
**Priority:** P1  
**Area:** Courses  
**Reported:** 2026-11-17  
**Decision:** D55

## Reported observation

Only Translate Sentence, Sentence Builder and Transform Sentence should reveal grammar course tiles. If a user successfully translates sentences containing the relevant grammar structure ten times each day for seven consecutive days, the corresponding tile should change opacity.

## Expected behavior

Use approved per-pattern rolling 7 of 14 days, ten qualifying scored successes on each day, only for three eligible exercise types. Define opacity mapping and deduplicate evidence.

## Visual evidence

![Screenshot of Rolling grammar course visibility evidence](../assets/screenshots/ISS-020-rolling-grammar-course-visibility-evidence.png)

[Open screenshot](../assets/screenshots/ISS-020-rolling-grammar-course-visibility-evidence.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/courses/grammar_hooks.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/full_run_pedagogical.rs` (not executed in this reconciliation).
- Remaining specific check: Inspect the current grammar evidence projection, not a completion flag. Verify qualifying exercises, ten successes on each of seven distinct days in fourteen, duplicates and day boundary; reconcile any divergent rule with current pedagogy policy.

## Resolution

Unresolved. No passing browser evidence recorded.
