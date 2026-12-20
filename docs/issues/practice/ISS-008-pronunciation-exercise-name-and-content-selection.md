# ISS-008 - Pronunciation exercise name and content selection

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** D53

## Reported observation

Rename Pronunciation Practice to “Pronunciation”. The configuration should allow users to choose whether to pronounce Hanzi or sentences. Sentence-based practice must use AI.

## Expected behavior

Rename to Pronunciation; configure word or AI sentence prompts, with unavailable state if AI cannot be reached.

## Visual evidence

![Screenshot of Pronunciation exercise name and content selection](../assets/screenshots/ISS-008-pronunciation-exercise-name-and-content-selection.png)

[Open screenshot](../assets/screenshots/ISS-008-pronunciation-exercise-name-and-content-selection.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- R901 source WIP: `crates/zipeek-web/src/practice/session_ui/speaking_session/` uses selected vocabulary rather than fixed preview sentences; fixed/endless hosts and local TTS are catalogue-backed. Optional reading and translation remain configurable. AI sentence mode is still outstanding.
- Related authored E2E: `crates/zipeek-e2e/tests/speaking_interactions.rs` (not executed in this reconciliation).
- Remaining checks: actual selected vocabulary, local synthesis availability, sequential non-repeating rounds, fixed/endless progression, and future AI sentence composition/selection. Do not relabel text matching as calibrated pronunciation assessment.

## Resolution

Unresolved. No passing browser evidence recorded.
