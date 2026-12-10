# Shared Practice exercise foundation

## Purpose and scope

All active Practice exercise types share a coherent Rust/Yew presentation and lifecycle foundation. The foundation supplies consistent accessibility, instructions, session status, feedback and navigation, while domain-specific components retain their own gameplay logic, input method and evaluation. This is an approved architectural target, not a claim that a shared implementation already exists.

The `zipeek-exercises::definition` module owns the typed `ExerciseId`, its canonical string encoding, and session-host capability. Catalogue entries in `definition/catalogue.rs` carry their material, service, presentation and host contracts. Host capability queries resolve through the catalogue rather than maintaining separate identifier lists; the fixed playlist uses the same canonical IDs and retains its established order. Debug-only catalogue admission remains conditional. Stored session/profile identifiers remain strings; the existing broader resumable-host policy used by Practice drafts is unchanged.

## Portable vocabulary exercise engine ownership

`zipeek-exercises` owns the Type, Character Builder and Word Mosaics domain configuration, deterministic preparation and local answer transitions. The `vocabulary_round` module selects eligible words, preserves the established seeded rotation, and converts round results to Pedagogy assessment evidence. `character_builder` owns character bank generation, tile placement and answer validation, retry/review transitions and completion evidence. `word_mosaics` owns shuffled tiles, matching transitions, per-pair mistakes and completion evidence. `typed_vocabulary` owns answer transitions in addition to its existing grading rules. Practice configuration stores these domain types without changing their serialized representation. Yew reducers delegate to the portable states; web still owns repository loading, input and pointer events, retry and leaving timers, pronunciation playback, and presentation. The same shuffle salts, random operations, feedback timing and data selectors are retained. Compiler and browser acceptance are pending.

## Component responsibilities

| Logical component | Owner and responsibility |
| --- | --- |
| Practice session host | Session identity, configured slots, durable persistence, scheduling and resumption, global progress and exit behavior |
| Exercise frame | Consistent content hierarchy, accessible instruction, common feedback region and shared action placement |
| Exercise progress | Exercise-local counts (pairs, strokes, rounds) independent of session position |
| Exercise content | Typed task state, interaction and evaluation for the concrete exercise type |
| Outcome/attempt adapter | Typed correctness, hint/assistance evidence, attempt counts and session reporting |
| Shared audio control | Manual playback, user preferences, availability and safe audio lifecycle |

Use composition and typed props/actions rather than a large conditional component that owns every exercise's local fields. Shared UI components may be flexible about geometry: a writing canvas, matching grid, word bank or speech exercise must retain enough space to work.

## Common visible layout

- In-session exercise cards **do not display the exercise type name as their header**. Names remain appropriate in setup, profiles and detailed results.
- Show a short, accessible action instruction with a `yew_icons` icon near the input. Retain task-specific Chinese sentences, vocabulary meanings and local progress labels as actual exercise content, not redundant exercise-type titles. The standalone Speaking route may keep its page heading; in-session Speaking uses the shared microphone instruction instead. Resumable Character Hunt uses the shared search instruction.
- Retain the existing themed `CreatureProgress` animal and animated reveal at the top of the session. The animal remains outside the transitioning exercise subtree and does not get remounted when advancing.
- Transition the exercise workspace between steps with the already-pinned `animato` crate. Respect `prefers-reduced-motion`, keep progression and persistence immediate, and avoid duplicate action invocation during transition.
- Centre the animal progress horizontally within the shared toolbar. Keep the exercise workspace top-anchored at a consistent width; do not recenter it vertically as exercise content changes height. Allow natural document scrolling for taller activities.
- Display session position, such as `Exercise 2 of 5`, consistently. Distinguish it from exercise-local `3 of 8 pairs matched` or `Stroke 4 of 7`.
- Display instructions close to the activity; show mistake counts only when meaningful and comprehensible.
- The shared session toolbar provides one leave dialog with save-and-leave, eligible early finish and immediate discard choices; completed learning history is retained.
- Use shared rules for selected, incorrect, partial, correct, assisted, waiting, completed and disabled states. Each state needs text or shape signals in addition to color.
- Preserve current Zipeek dark-violet visual identity and scenic immersive Practice layout; responsive and reduced-motion modes must remain operable.

## Fixed and open-ended session modes

The session domain now distinguishes `SessionMode::Fixed` from `SessionMode::Endless`; this mode belongs to the session, not to any concrete exercise component. The session host owns advancement and persistent completion. The shared `ExerciseFrame` offers the explicit **Finish session** control for an active Endless session after at least one completed step, with a confirmation before recording completion. **Pause** remains a different, resumable navigation action.

The session now schedules up to three active/future steps and queues AI preparation ahead of the current answer. A single generation job runs at a time; the window is replenished after completion or skip, so the next Sentence Translation can already be ready when the learner continues. This prefetch buffer is a best-effort target, not a guarantee of two ready results under slow or failed AI generation. It is also used by fixed sessions where upcoming generation is required. The existing per-step generation attempt limits and stale-result guards continue to apply.

The established implementation enables Endless only for Sentence Translation. The current schedule generator and validation remain bounded to 1,000 stored steps, so it must **not** be described as an unlimited stream. Broadening Endless to mixed exercise sets requires a scheduling and bounded-storage/history policy that can append deterministically without rebalancing prior rounds, prematurely completing, or growing the browser record without bound. A truly open-ended session needs that separate follow-up before general availability. The existing creature remains anchored above the session; its Endless presentation announces count completed without inventing a finite progress percentage. Fixed sessions retain progressive artwork reveal. Endless sessions derive persistent artwork opacity from committed completed slots: zero at 0, 20% at 1–2, 40% at 3–4, 65% at 5–9, 85% at 10–24 and 100% at 25 or more. These values represent illumination only, not progress towards a total. CSS pulses acknowledge completed slots (including initial restoration of a nonzero count), with stronger milestones at 10, 25, 50 and 100. The theme accent provides glow; reduced motion disables pulses and transitions without removing persistent illumination.

Session view snapshots use a Yew reducer. Local confirmation state is a separate reducer. `ExerciseFrame` receives explicit typed props and callbacks rather than using a broad context solely for one child; use session contexts only when multiple descendants genuinely consume a common session service or state.

## Shared exercise surface migration
The registered exercise families now compose `ExerciseSurface` (`pages/practice/surface.rs`), a common responsive card with a single icon/action instruction and shared outer spacing. It is used by every currently registered exercise ID: Vocabulary (Type Pinyin, Character Builder, Word Mosaics), authored Fill Blank/Audio Dictation, Sentence Builder/Transformation, Spot Mistake, Local Quiz (Matching/Multiple Choice), Listening Choice, Write Hanzi, generated Translation/Image/Narrative, Speaking and Character Hunt. Individual DOM test markers stay on the exercise's outer wrapper. The standalone Speaking page retains its page heading and only mounts the shared surface in a hosted session.

This is a presentation-shell migration, **not** a new grading or persisted evidence model. Existing `ExerciseFeedback`, `ContinueExercise`, `ExercisePrimaryAction`, form-submit controls, gameplay reducers, progress counters, retry semantics and typed registry callback adapters retain their current responsibilities. The hosting `ExerciseFrame` continues to own session position and Endless Finish, while the separate `CreatureProgress` and `animato` boundary remain outside the exercise surface. Specific grading/feedback components must still be integrated into the richer attempt-evidence lifecycle, with WASM compilation and browser acceptance pending.

## Lifecycle and evidence contracts

The common lifecycle distinguishes preparing, active input, submitted feedback, completed and skipped/replaced. Each type may have additional internal states but must not bypass the host's durability and outcomes contract.

A submitted attempt retains its evidence, even when a later attempt is successful. Outcomes use **Correct**, **Partially correct** and **Incorrect** where semantically valid. Skip and Replace generates a new item of the same type/configuration within the same session slot, records the skipped attempt separately and does not award mastery. Successful completion alone is not sufficient for acquisition evidence.

Feedback should explain the actual error when determinable, avoiding invented grammar or unsupported certainty. Do not produce an immediate full solution where correction and progressively helpful hints are pedagogically appropriate. Keyboard users and screen readers must be able to understand selection, feedback and next actions without color or motion.

## Exercise registration and rendering

Exercise type identifiers remain stable string IDs in scheduled Practice steps. The session host delegates ready-step rendering to an immutable registry of `ExerciseDefinition` trait implementations in `crates/zipeek-web/src/practice/session_ui/local_session/registry/mod.rs`. Each definition declares one or more supported IDs and renders the appropriate existing Yew component using a session-provided context. Closely related exercise IDs may share one definition. Exercise-family adapters now live in separate files under `local_session/registry/`, while `registry.rs` retains the trait, render context, explicit registration list and unsupported-ID handling. This is a transitional adapter boundary, not yet exercise-owned registration at each gameplay module. The registry rejects duplicate IDs in a unit test. Unsupported identifiers display the existing non-scoring fallback instead of selecting an arbitrary component.

A new exercise adds its own `ExerciseDefinition` and a single entry in the explicit registry. No global `ExerciseKind` enum, dynamic loading, new registration dependency, or central string `match` is required. The registry does not own state, hooks, persistence, the animal or transitions. Yew hooks remain inside the mounted exercise components. The host retains readiness, generation errors, session progress and transition ownership.

The session also mounts a lightweight `ExerciseFrame` that gives active exercises a consistent session-position label and an accessible region without adding a second visual card. Vocabulary exercise name headings and redundant Exit links are hidden when that activity is hosted inside a session, while standalone navigation is retained. These are incremental presentation changes and do not yet establish common feedback or action ownership.

The shared feedback/action component now serves Spot the Mistake, Sentence Transformation, Fill Blank, Audio Dictation, Sentence Builder and Local Quiz (Multiple Choice and Matching). It renders an announced correct, partial or incorrect status, themed container and consistent Continue control while retaining exercise-specific explanation content and test selectors. The verdict is a **presentation state**, not a persisted mastery or learning-outcome record. Authored exercises also present action instructions instead of exercise-type headings. Sentence Builder retains its retry policy and solution/explanation content, and Matching keeps its local pair-progress and disabled Continue policy. Generated Image Vocabulary, generated Sentence Translation, Type Pinyin, Word Mosaics, Character Builder and Listening Choice now also use the shared feedback/Continue presentation; generated image and translation prompts use shared icon instructions. Listening Choice preserves audio preparation, answer visibility and its existing Continue selector. Write Hanzi now uses a shared writing instruction while leaving the canvas, character prompt and per-character completion gating in place. Their grading and game-specific controls remain local. Other exercises still retain specialized feedback and navigation and require incremental migration. The session transition now advances its existing `animato` tween with measured timer intervals rather than assumed fixed 16 ms ticks; the exercise transition region now receives keyboard focus on step swaps, including reduced-motion swaps; interruption and focus behavior still need browser acceptance.

This registry change is a first migration stage, **not** evidence that the shared `ExerciseFrame`, typed outcome adapters and action/feedback regions have been implemented for every exercise. Further migration must preserve gameplay and follow the acceptance criteria below.

## Exercise-specific adapters

- Word mosaics: two-tile selection visibility, red/green pair feedback, deselection and progressive semantic hints; see [outcomes](practice-outcomes.md).
- Character builder: indicate misplaced or wrong characters, allow correction where permitted and distinguish assisted final outcomes.
- Multiple Choice: balanced variants, pinyin visible by default only when non-revealing, automatic pronunciation enabled by default where a Chinese pronunciation target exists, manual replay whenever supported. Respect autoplay restrictions.
- Write Hanzi: maintain canvas transforms, cancellation, assisted-stroke evidence and playback reliability; see [writing activity](../hanzi/write-hanzi-activity.md).
- Matching and Listening: unify equivalent configuration controls and error/selection semantics without conflating their exercise-specific progress metrics.

## Acceptance and migration

Migrate existing exercises incrementally; each migrated type must retain its prior working gameplay and gain the shared shell, typed outcomes, input accessibility and persistence integration. Avoid an all-at-once replacement. E2E scenarios must assert session position, no duplicated titles/exit buttons, correct attempt accounting, focus transitions, mobile usability and resume behavior. Link concrete tests in the [E2E matrix](../../testing-quality/e2e/e2e-requirements-matrix.md); do not mark them passing without a browser run.

## Generated narrative control migration

Story Builder, Reading Comprehension and Conversation Practice now share the action/instruction presentation primitives. Their Check, Reply and Finish actions are not session-level Continue actions: they still call the existing exercise scoring callbacks. Conversation Practice uses a local Yew reducer to keep turn position, answer selection and correct-turn count coherent. This migration does not implement the planned typed outcome-evidence adapter, adaptive AI dialogue or common feedback ownership for the narrative exercise family.

## Shared primary actions migration
The shared action presentation now covers Check controls in generated Image Vocabulary, Sentence Translation, Spot the Mistake, Sentence Transformation, authored Fill Blank and Audio Dictation, Character Builder, and Type Pinyin. Click actions use `ExercisePrimaryAction`; forms retain native Enter-key submission through `ExerciseSubmitAction`, which renders a submit button without replacing form submission handlers. Existing check availability rules, exercise-specific selectors and grading callbacks remain local.

This consolidation is presentation-only and does not imply that every activity uses a unified typed attempt or outcome contract. The standalone Picture Vocabulary workflow and the separate Speaking and Character Hunt feature components still require targeted integration review. The existing animal progress and the `animato` transition boundary remain outside these action controls.

## Typed registry outcome boundary
The session page now supplies one `Callback<ExerciseOutcome>` to the exercise registry. Definition adapters convert existing `Callback<()>` completion and `Callback<bool>` score interfaces into the current persisted `ExerciseOutcome::Completed` or `ExerciseOutcome::Scored { earned, possible }` forms. This removes outcome-shape translation from the session page and makes the registry boundary typed while retaining current gameplay semantics. A focused test checks both conversions.

This does not yet implement the approved three-verdict result model, partial credit, per-attempt evidence, or a unified retry/hint journal. Those contracts require an explicit model and persistence change before rollout to the remaining gameplay components. The creature progress component, its top placement and the `animato` transition are unchanged.

## Compact session controls (approved 2026-11-28)

The session toolbar shares the exercise workspace width. Back is an icon control at its left, beside centered animal progress, rather than fixed to the window corner. Animal artwork retains its aspect ratio, themed reveal and stable mounting across steps. The exercise follows directly below the toolbar; taller content scrolls naturally.

Shared Continue actions use a right-aligned Play icon with an accessible name, tooltip, visible keyboard focus and the exercise's existing completion gating. Check, Reply, Finish and other gameplay actions retain their specific semantics. Hosted Character Hunt uses the same Continue component. Matching retains progress and mistake accounting for accessible announcements and results, with no visible numeric counter below the board.

Matching columns share row geometry while keeping independently shuffled answer order. Selected tiles use a single thin outline, restrained theme fill and a selection symbol. Matching and Word Mosaics matched tiles use the shared theme-aware success glow and settle to muted readable text with disabled semantics and an accessible matched description. Matching retains its existing selection and error symbols; Word Mosaics uses tile-local outline, glow, shake and muted disabled appearance without additional state icons. Accessible state descriptions and announcements remain.

Browser acceptance checks toolbar proximity, responsive overflow, matching row geometry, selected/matched semantics, hidden counters, icon-only actions and completion on both root and Pages paths. Shared layout applies across registered exercise types; representative browser runs do not establish full acceptance of every exercise family.

## Local quiz implementation boundary

Matching and Multiple Choice are mounted by `local_session/registry/quiz.rs` through `local_quiz_session/mod.rs`. The former belongs to the saved session host; the latter re-exports the single-exercise quiz component. `zipeek-exercises::local_quiz` owns round generation, selection transitions, pair validation, readiness, verdict and per-item evidence. The web `local_quiz_session/` retains a thin Yew reducer adapter, round loading, audio, presentation timers and typed views. Session scheduling, persistence, transitions and final results remain under `local_session/`. See [UI ownership](../../architecture/ui-architecture.md#practice-host-and-quiz-exercise-ownership). The refactor does not change exercise outcomes or introduce a second session lifecycle.

## Build Hanzi (approved 2026-12-01)

Build Hanzi is distinct from Character Builder (whole-word sequencing) and Write Hanzi (stroke tracing). In Quick or Advanced Practice, the Characters category exposes a fixed-session local exercise. It uses the selected eligible dictionary vocabulary and the validated database-backed CJK Decomposition catalogue; words without a supported component layout are not selected. Empty results remain unscored and may be skipped. Each instance chooses a word and target position deterministically from the step seed and shuffles four separately indexed component tiles, including distractors. Repeated components retain distinct tile identities. The active spatial slot is highlighted. Selecting a board slot activates that slot and returns only its own tile to the bank, preserving all other placements; choosing a bank tile fills the active slot. Without an explicit selection, the first empty slot is active. Reset clears the entire board. Check becomes available only after all slots are filled. A single deterministic verdict is reviewed before Continue commits it through the ordinary session assessment boundary. No mastery evidence is inferred from this exercise. Mouse, touch and native keyboard button activation use the same selection rules. The existing pronunciation service is optional for gameplay. The prompt displays spaced Hanzi followed by the audio action, with pinyin beneath. Reset and Check are accessible icon buttons. Review uses theme-neutral borders, a text/icon verdict, the correct spatial arrangement, completed word and pinyin. Theme tokens and shared Practice controls remain authoritative; the reference screenshot's external hearts and branding are not replicated.

## Shared sentence presentation
Translate Sentence and Transform Sentence share SentencePrompt, SentenceWordBank, and SentenceActions. The word bank owns draggable presentation, click selection, keyboard reordering and optional pinyin annotations. Sentence Builder retains its specialized domain and tile presentation but uses shared actions and the same exercise typography preference. Each feature retains its evaluator and reducer. Transformation supports distractors, alternative accepted orders and typed answers; pinyin is authored, not guessed from individual characters. Settings > Exercises stores four Hanzi sizes independently of dictionary appearance. The preference is read by mounted exercise components and affects Hanzi only. Existing translation direction, source audio, boundary hints and evaluation cancellation remain independent.

## Translation, Transformation and Sentence Builder share the sentence prompt, word bank/drop zone, movement controls and actions. Their reducers and grading remain independent. See [AI capability audit](ai-capability-audit.md).

Global exercise typography uses the size and character spacing preferences in Settings > Exercises. The paused-session reminder uses a compact bottom-left layout and separates its progress counter from the fill. Dismissal distinguishes a saved session identity, invalid records and an inventory failure; a dismissed inventory failure does not suppress a subsequent invalid-record warning. Both the shell reminder and setup recovery controller await the locked invalid-session cleanup, refresh inventory on success, and display the existing contextual error on failure.

Listening uses one generic instruction, provider-resolved playback and an optional genuine waveform. Quiz and Listening answer tiles share semantic theme tokens for correct, incorrect and inactive choices. Completion actions are compact and accessible; replay uses the saved session configuration rather than returning to setup. The initial preparation surface uses the shared spinner and pending exchanges retain the outgoing exercise.

Word Mosaics uses compact shuffled tiles, a concise first dictionary gloss when distinct, and a permanently allocated meaning inspector (right on desktop, below on narrow screens). Selecting an unmatched English tile discloses only English glosses; clicking matched tiles reveals full vocabulary details. No tile inspection icons. Selecting another tile of the same language replaces selection without a mistake; only opposite-language mismatches count. The inspector has no close action, verdict icon or nested card; meanings are listed separately and overflow scrolls internally. Match status is communicated on tiles and through accessible announcements, without visible pair-count or pair-matched labels. The session creature remains the only session progress indicator.

Word Mosaics uses tile-local success glow, mismatch shake and persistent semantic states rather than a separate verdict panel. Only the right-aligned Continue action appears after all pairs are matched. Reduced motion retains static feedback.

## Authored and narrative engine boundaries

`zipeek-exercises::authored` owns AuthoredOptions with the same field names, defaults and validation, deterministic tile/repair mode decisions, Fill Blank/Audio Dictation answer transitions, playback admission and strict dictation grading. `spot_mistake` owns selection/repair transitions and assessment construction; `ai_narrative` owns conversation transitions and story answer comparison. Web reducers adapt these states to Yew and retain input events, playback execution, rendering and host callbacks. Authored practice still emits no item-level mastery evidence; no new assistance or proficiency claims are introduced.

`zipeek-ui::layout::ActivityFrame` owns the existing responsive section, widths, background and spacing, with a supplied heading, optional stimulus slot and composable content. Translate Sentence and Sentence Builder now pass their existing prompt through that slot, retaining prompt/answer order and selectors. The slot accepts rendered content, so a future host can compose media with a prompt without changing the frame. No image generation, media capability declaration or new assessment meaning is enabled. Practice supplies its accessible instruction, stimuli, answer controls and feedback through its feature adapter and retains the existing diagnostic attribute. The same shared frame is demonstrated in the UI gallery. Optional generated media and Tutor hosting are not activated by this extraction.

Sentence Builder, Listening Choice and Sentence Translation now own their options/configuration in Exercises, with Application composing the existing fields. Sentence Builder and Sentence Transformation construct completed evidence in their domain state; existing reducer/feedback adapters forward that result. Application owns the shared seeded vocabulary preparation and local saved-sentence translation selection. These are portable preparation/evaluation boundaries, not a replacement exercise catalogue or a complete independently hosted multimodal activity contract.
