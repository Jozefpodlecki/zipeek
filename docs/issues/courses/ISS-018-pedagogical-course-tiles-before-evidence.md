# ISS-018 - Pedagogical course tiles before evidence

**Status:** Open  
**Priority:** P1  
**Area:** Courses  
**Reported:** 2026-11-17  
**Decision:** D54

## Reported observation

With pedagogical data enabled, I expect all course tiles to be hidden initially because the system does not yet know how much content I have unlocked or acquired.

## Expected behavior

Show locked, dimmed tiles without claiming mastery until evidence is established, as approved.

## Visual evidence

![Screenshot of Pedagogical course tiles before evidence](../assets/screenshots/ISS-018-pedagogical-course-tiles-before-evidence.png)

[Open screenshot](../assets/screenshots/ISS-018-pedagogical-course-tiles-before-evidence.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/courses/illumination.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/full_run_pedagogical.rs` (not executed in this reconciliation).
- Remaining specific check: Illumination has its own presentation module; current Course evidence and ownership are distinct. Verify unassessed/locked state and opacity with empty and seeded personal stores.

## Resolution

Unresolved. No passing browser evidence recorded.
