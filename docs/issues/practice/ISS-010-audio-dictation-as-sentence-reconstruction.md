# ISS-010 - Audio Dictation as sentence reconstruction

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** D53

## Reported observation

I expected Audio Dictation to generate a sentence, play its audio and require the user to reconstruct the sentence using a word bank. The current behaviour does not match that expectation.

## Expected behavior

Generate and play a Chinese sentence; learner reconstructs using a word bank, with clear replay and verification.

## Visual evidence

![Screenshot of Audio Dictation as sentence reconstruction](../assets/screenshots/ISS-010-audio-dictation-as-sentence-reconstruction.png)

[Open screenshot](../assets/screenshots/ISS-010-audio-dictation-as-sentence-reconstruction.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/session_ui/local_session/registry`.
- Related authored E2E: `crates/zipeek-e2e/tests/authored_session_completion.rs` (not executed in this reconciliation).
- Remaining specific check: Current registry uses authored Audio Dictation, not mandatory AI generation; current authored completion and playback/grade journeys exist. Reconcile original AI-generation request against current material policy before changing behavior.

## Resolution

Unresolved. No passing browser evidence recorded.
