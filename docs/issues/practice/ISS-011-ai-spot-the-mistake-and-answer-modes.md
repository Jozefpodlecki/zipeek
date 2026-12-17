# ISS-011 - AI Spot the Mistake and answer modes

**Status:** Open  
**Priority:** P1  
**Area:** Practice  
**Reported:** 2026-11-17  
**Decision:** D53

## Reported observation

Spot the Mistake should use AI to generate the sentence. The answer method should allow either word-bank selection or typed input, depending on the exercise configuration, rather than always asking the user to “type a replacement.”

## Expected behavior

Require AI-created, unambiguously correctable errors and configurable word bank or typed answer.

## Visual evidence

![Screenshot of AI Spot the Mistake and answer modes](../assets/screenshots/ISS-011-ai-spot-the-mistake-and-answer-modes.png)

[Open screenshot](../assets/screenshots/ISS-011-ai-spot-the-mistake-and-answer-modes.png)

## Acceptance

- [ ] Reproduce against the current build or record why it cannot be reproduced.
- [ ] Implement a focused change with appropriate unit and browser checks.
- [ ] Verify behavior in Chrome with relevant service and data conditions.
- [ ] Verify keyboard navigation, accessible feedback, narrow viewport and the `/zipeek/` deployment path where relevant.
- [ ] Record release, verification command and observed result before marking this issue resolved.

## Current source review

- Source entry point: `crates/zipeek-web/src/practice/session_ui/local_session/registry`.
- Related authored E2E: `crates/zipeek-e2e/tests/exercise_type_journeys.rs` (not executed in this reconciliation).
- Remaining specific check: Current Spot Mistake definition is local authored and PracticeOnly; detection and repair scenarios exist. AI-only generation and answer-mode requirements need explicit reconciliation against the current approved material/verdict contract.

## Resolution

Unresolved. No passing browser evidence recorded.
