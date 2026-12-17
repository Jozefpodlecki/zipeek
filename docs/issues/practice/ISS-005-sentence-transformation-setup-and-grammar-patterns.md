# ISS-005 - Sentence Transformation setup and grammar patterns

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** D53

## Reported observation

The Sentence Transformation setup needs a better layout. The tab already identifies the exercise, so an additional heading seems redundant. I expected a custom autocomplete control rather than the browser’s built-in suggestions, using the grammar patterns available in the grammar course. It should display at most five suggestions while the user types, with readable pattern labels. Users should be able to select multiple patterns, but each generated sentence should use only one of the selected patterns.

## Expected behavior

Remove duplicated heading; custom accessible pattern autocomplete at most five suggestions during input; allow multiple selected patterns, choose one per generated question.

## Visual evidence

![Screenshot of Sentence Transformation setup and grammar patterns](../assets/screenshots/ISS-005-sentence-transformation-setup-and-grammar-patterns.png)

[Open screenshot](../assets/screenshots/ISS-005-sentence-transformation-setup-and-grammar-patterns.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/components/setup/material/grammar_picker`.
- Related authored E2E: `crates/zipeek-e2e/tests/suites/practice/setup.rs` (not executed in this reconciliation).
- Remaining specific check: Grammar selection now belongs in Material. Existing setup assertions include pattern structure, example, pagination and selected ID. Verify multiple patterns, suggestion limit and exactly one target per generated question.

## Resolution

Unresolved. No passing browser evidence recorded.
