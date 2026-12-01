# Practice summary UX

The authoritative current contract is [Practice outcomes and session lifecycle](../../learning-practice/practice/practice-outcomes.md). This page specifies how those outcomes should be presented. No universal percentage, correct-pairs total or doughnut chart is required for mixed Practice sessions.

## Information hierarchy

1. Use one compact results card headed Practice complete! Centre the entire creature and results composition vertically when space permits, allowing natural scrolling on short viewports. Show the completed exercise count once alongside the total mistakes actually supplied by exercise assessments. Omit repeated congratulatory copy and a separate completion progress bar.
2. Show three individually labelled, theme-derived verdict bars for Correct, Partially correct and Incorrect final outcomes, with distinct icons and numeric counts. Each bar uses the assessed outcome count as its denominator. Mistakes are cumulative incorrect attempts and are independent of final verdicts; eventual correct matching does not erase earlier mistakes.
3. Sum assessment-level mistake counts once. Do not add item-level evidence again. If some completed exercises do not report mistakes, label the known sum Reported mistakes and state the coverage gap. If none report, show Unavailable instead of a false zero. Completion-only results do not imply correctness or mistake evidence.
4. Show skips only when explicitly recorded and nonzero, separately from scored verdicts. Do not infer skips from missing results. A skipped exercise normally receives a replacement, so skips are attempts rather than completed slots.
5. Keep the save status, recovery/retry and existing navigation actions directly beneath the results in the same card. Pending, disabled-history and failed-save states remain explicit. The approved navigation target remains a Practice again action that retains session configuration and starts fresh eligible content, plus a secondary return to Practice Setup. Current code instead opens Practice Setup from Practice again and uses Explore vocabulary as its secondary action. This presentation-only change preserves that behavior; reconciling the discrepancy requires a separate behavior change.

Type-specific secondary details, such as assisted writing strokes or evaluator feedback, remain appropriate only where actually reported and useful.

Fit the card, compact creature toolbar and actions within ordinary desktop heights, including 1280x720 and 1366x768. Allow natural scrolling on short/narrow screens and for long error details rather than clipping content or disabling overflow.

## State and accessibility

The distribution must be understandable without color. Respect reduced motion. Reserve space for feedback and actions to avoid layout jumps. Do not show unsupported percentages, claim a mastery gain for assisted content or treat dragon progress as session progress. An empty or not-yet-available verdict set displays an honest empty state rather than inventing zero accuracy.

Session recovery is governed by locally persisted state, not URL round offsets. Where source implementation still uses older behavior, track the mismatch as an open acceptance issue, not an alternative product requirement. See [acceptance criteria](../../testing-quality/acceptance/approved-behavior-acceptance.md).

## Completion save feedback (2026-11-28)

Successful local history persistence is silent in the results card. Keep visible saving, disabled-history and failed-save/retry feedback so the user can distinguish pending or unsuccessful persistence from successful completion.
