# Practice overview

Practice has separate setup, active-session and completion stages. The shared session controller manages configuration, persistence and outcomes; exercise components provide their particular interactions.

## Authoritative behavior

- [Session setup](practice-session-builder.md) describes exercise and vocabulary configuration.
- [Shared exercise foundation](shared-exercise-foundation.md) describes reusable Yew layout and behavior.
- [Outcomes and Word mosaics feedback](practice-outcomes.md) defines the three verdicts, attempts, Skip and Replace, and shared exercise presentation.
- [Portable profiles](practice-profile-portability.md) defines local profile JSON import/export.
- [Learning evidence](../practice/learning-evidence.md) distinguishes learning evidence from simple completion.
- [Vocabulary eligibility](../../dictionary-data/vocabulary/vocabulary-selection.md) controls exclusions and visitation policy.

For current visual design see [Practice UX](../../product-ux/practice/ux-practice-setup.md) and [global UX](../../product-ux/ux.md). Historical Practice notes have been retained for provenance in the archive, not as active behavior.

## AI narrative exercises

Story Builder and Reading Comprehension use a shared requested 5–10 sentence passage setting. Conversation Practice uses a separate requested 5–10 turn setting. See [AI narrative exercises](ai-narrative-exercises.md) for the validation contract and implementation limitations.

## Phrase Builder (R816 WIP)

Advanced AI vocabulary exercise for short natural lexical combinations, not full sentences. Assemble Hanzi, word or mixed tiles against an English cue, optionally using fixed or grouped slots, dictionary Pinyin and next-tile hints. The deterministic assessor accepts the generated reference phrase and leaves distractors unused. See [sentence exercise architecture](../../architecture/modules/sentence-exercises.md#phrase-builder-and-shared-answer-slots--r816-wip).

## Ambient Practice vocabulary

When enabled in Settings → Exercises, active sessions use a bounded decorative vocabulary pool derived once from the session's saved setup selection (the existing eligible-word query, not the complete unrestricted dictionary). Retain whole Hanzi words up to six characters; use constituent Hanzi for longer or mixed-script entries. The pool is deduplicated, shuffled independently of exercise seeds, and capped at 256 entries. Sentence-only sessions without a vocabulary source use one bounded ordinary dictionary query instead, without a global distinct or random sort; deduplication and shuffle happen locally. A failed selected-source query does not substitute unrelated vocabulary. Animation cycles use local CSS and per-glyph events; there is no per-cycle database query or exercise-state update. The effect is hidden on narrow displays and with reduced motion, is non-interactive and does not record evidence or affect scoring. It may incidentally cue selected vocabulary, so learners can disable it. Completed sessions do not mount the field.

## Automatic continuation

Settings → Exercises provides automatic continuation (enabled by default) and a delay of zero, one or two seconds (default one). Completed Matching rounds and correct Multiple Choice answers use the existing assessment submission action. Incorrect Multiple Choice answers and other exercise types retain manual review. Manual continuation remains available. The timer is suspended during exit confirmation and session transitions and dropped on unmount. The existing submission ticket prevents duplicate assessment. Browser acceptance remains pending.
