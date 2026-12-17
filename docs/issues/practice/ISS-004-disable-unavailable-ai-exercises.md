# ISS-004 - Disable unavailable AI exercises

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** D53

## Reported observation

Should exercise tiles be disabled when their required services are unavailable?

## Expected behavior

Probe required service availability; disable unavailable exercises with an actionable reason and retry.

## Visual evidence

![Screenshot of Disable unavailable AI exercises](../assets/screenshots/ISS-004-disable-unavailable-ai-exercises.png)

[Open screenshot](../assets/screenshots/ISS-004-disable-unavailable-ai-exercises.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/components/setup/builder/exercise_selector/mod.rs`.
- Related authored E2E: `crates/zipeek-e2e/tests/exercise_type_journeys.rs` (not executed in this reconciliation).
- Remaining specific check: Registry service requirements are explicit, but setup selection does not establish live health gating. Test unavailable, recovering and ready providers without altering saved selections.

## Resolution

Unresolved. No passing browser evidence recorded.
