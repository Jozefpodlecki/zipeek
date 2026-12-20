# ISS-009 - Speech-to-text verification exercise

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** D56

## Reported observation

There appears to be no exercise that uses speech-to-text to verify what I say.

## Expected behavior

Offer browser and configured local STT through an explicit privacy and availability boundary, with transcript assessment distinct from mastery.

## Visual evidence

![Screenshot of Speech-to-text verification exercise](../assets/screenshots/ISS-009-speech-to-text-verification-exercise.png)

[Open screenshot](../assets/screenshots/ISS-009-speech-to-text-verification-exercise.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/speech`.
- Related authored E2E: `crates/zipeek-e2e/tests/speaking_interactions.rs` (not executed in this reconciliation).
- R901 source WIP automatically invokes the trusted local recorded-audio STT path after each Practice recording; compact feedback and auto-continuation are restricted to text recognition. Discover still uses explicit checks. Fake microphone permission/retry and fixed/endless progression are authored, not executed. Real transcript accuracy, service failure, privacy and calibrated pronunciation assessment still require verification.

## Resolution

Unresolved. No passing browser evidence recorded.
