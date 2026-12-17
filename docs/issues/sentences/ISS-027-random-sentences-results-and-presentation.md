# ISS-027 - Random Sentences results and presentation

**Status:** Open  
**Priority:** P1  
**Area:** Sentences  
**Reported:** 2026-11-17  
**Decision:** D53

## Reported observation

The Random Sentences interface needs improvement. It generated only one sentence, but it should generate at least five. I prefer a “Generate” button with an icon rather than “Generate sentence”. The AI-generated content disclaimer (“AI-generated not a verified dictionary citation”) could be placed near the top, perhaps behind an information icon. There is no audio playback button, the Hanzi font is too small, and Pinyin is missing beneath the Hanzi.

## Expected behavior

Generate at least five sentences, larger Hanzi with Pinyin, audio, compact regenerate action and accessible provenance info.

## Visual evidence

![Screenshot of Random Sentences results and presentation](../assets/screenshots/ISS-027-random-sentences-results-and-presentation.png)

[Open screenshot](../assets/screenshots/ISS-027-random-sentences-results-and-presentation.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/translation/pages/sentence_translator/generation`.
- Related authored E2E: `crates/zipeek-e2e/tests/translator_interactions.rs` (not executed in this reconciliation).
- Remaining specific check: Generation-tab selection and limits have tests; locate the current Random Sentences owner before assuming translator coverage proves five generated items. Verify count, Pinyin, audio, regeneration and provenance.

## Resolution

Unresolved. No passing browser evidence recorded.
