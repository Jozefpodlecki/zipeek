# Write Hanzi activity

## Entry and selection

Write Hanzi is available as a standalone learning activity and as a Practice exercise. Its word picker supports searchable Word Sets, filterable set entries and dictionary search by Hanzi, English meaning and Pinyin forms. The list remains visible after choosing a word, highlights the active selection, and supports keyboard navigation. The word-set combobox filters by name and supports Arrow keys and Enter for collections of 100 or more sets. An empty Word Set must never make broader dictionary suggestions appear to belong to that set. Relevant Dictionary and Word discovery actions may pass a selected word into the workspace. Confirmed absence of saved Word Sets selects Search automatically, disables the My sets source and suppresses the set filter and duplicate empty-state messages. A genuinely empty selected set remains distinct from an absent collection or storage failure. Dictionary deep links retain the selected word during automatic source changes. Result pagination uses compact 32px controls.

Character Study Sets and Radical Study Sets are a separate persisted source of `StudyItem` glyph identities rather than dictionary Word IDs. A future selector should expose these as an independent source and use a typed writing target; it must not manufacture Word entries or conflate radical IDs with dictionary IDs. Character/Radical set browsing is not part of this WIP implementation.

## Writing workspace

Canonical stroke paths and medians are loaded per character from the ready dictionary database through the injected query service. The generator imports the original checksum-pinned Hanzi Writer JSON files; the browser does not download a combined character-reference JSON bundle. Missing or invalid database references retain the explicit unavailable/retry behavior and cannot count as successful writing.

The learner traces characters using pointer or touch input against canonical reference geometry. Show clear success, rejection and reference-loading errors, without accepting a missing or corrupt reference as completed handwriting. Preserve a stable drawing area during completion and responsive resize. The standalone Write Hanzi page uses a wider word picker and equal-height desktop columns; the active word has pinyin on the next line and compact previous/next character navigation. Canvas fill, guide, active-ink and stroke completion colors derive from theme tokens instead of fixed blues. Undo, guidance and Watch replay must not leave stale strokes or interfere with active input.

Practice options include guidance (`none`, `start_cue`, `full_guide`), optional stroke-order playback, independent Pinyin and meaning display, and manual word pronunciation when supported. Assistance after repeated failed attempts must be distinguishable from independently accepted strokes. A completed assisted stroke is not automatically mastery evidence.

## Playback and animation reliability

Canonical stroke animation, guidance preview and the learner's current stroke must share the correct reference-to-screen transform and have independent, cancellable lifecycles. Repeated Watch/replay, character changes, re-renders and viewport resizing must not produce displaced fragments, duplicated outlines, stale masks or clipped strokes. Interrupted playback must leave a coherent canvas. Honor reduced-motion settings, touch input and keyboard controls.

The screenshots provided by the developer show possible disconnected stroke fragments. Their cause is **unverified**; inspect reference geometry, SVG masking, transform order and competing timers before asserting a root cause. Record reproducible browser evidence across varied Hanzi.

## Stroke progress presentation
Standalone and hosted writing share the visual `zipeek-ui::stroke_progress` component. Rounded segments align with the canvas, use the active palette for clean, pending, active and mistake states, and distinguish repeated errors or assistance with a dashed outline. The former persistent numeric counters are removed; exact counts remain in segment tooltips and the accessible progress description. Completion text is displayed when the character is complete. Replay timing and reduced-motion support are preserved. This presentation does not change grading or stored evidence. Cross-palette visual acceptance remains pending.

## Practice integration and results

The Practice session host owns advancement, persistent session data and scored outcomes. Writing components return stroke and assistance evidence without independently updating global dragon progress. The active exercise uses the shared frame and has no redundant exercise-type title or exit button. See [Practice outcomes](../practice/practice-outcomes.md), [shared frame](../practice/shared-exercise-foundation.md) and [testing acceptance](../../testing-quality/acceptance/approved-behavior-acceptance.md).

Past implementation notes, matcher details and provisional thresholds remain in archived Write Hanzi source; do not mistake that snapshot for browser acceptance.
