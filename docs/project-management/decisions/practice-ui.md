# Practice interface and session decisions

Part of the [Web and UI](web-and-ui.md) contract. See [current product policy](current-product-policy.md) for superseding current requirements; dated entries are approval provenance, not implementation or acceptance claims.

## D35 Fixed summary and chart packaging

**Status:** Approved 2026-10-29 during A10 implementation.
**Owner:** UX,
[PRODUCT](../../product-ux/product.md#user-journeys),
[agent workflow](../../engineering/agent-workflow.md).
**Index row:** [D35](index.md#current-approved-policies).

Apply the previously approved UX-SUM01 summary: after the last Fixed Continue/
Next round only, show Session complete, a doughnut ring and four real DOM stats:
First-attempt, Mistakes, Time, Highest streak. No summary in Endless. Matching's
approved expanded label is First-attempt correct pairs: a pair counts only if
matched on its first attempt, with denominator rounds × 4. During A10 the user
explicitly approved MCQ's compact First-attempt label: correct first selections /
total questions (5/10/20). One locked wrong selection is one MCQ mistake.

Time runs from first round render to final Continue/Next round, never pauses on
hidden tabs, freezes at completion and is not persisted. Keep the maximum
consecutive-correct streak. Play again retains mode/count/filter/exclusions but
starts a fresh session at a random in-pool offset, replacing the earlier D13/
product reset-to-zero restart behavior. Back to setup returns to the default
setup, without preselection. Leaving/reloading loses session progress and scores;
ordinary reload still honors its URL offset. Wrapping does not reset progress.

The user approved exact chart.js@4.6.1 and build-only esbuild@0.28.2 after npm
metadata confirmed those releases. Chart.js is restricted to the summary ring;
import/register only DoughnutController and ArcElement with Chart, never auto,
scales, tooltips or legend. esbuild emits a local tree-shaken ESM bundle; no CDN,
runtime bundler or general charting scope. Retain Chart.js, its color dependency
and build-tool licenses alongside packaged assets. Preserve unrelated locks.
**R110 amendment (2026-11-04):** The user explicitly approved expanding the already
pinned Chart.js usage to a Courses progress ring. The only new chart visualizes
persisted, manually acknowledged Pinyin lesson completion out of the three
currently authored lessons, using the same local bundle and `DoughnutController`
/ `ArcElement` imports. It is not a study-time, pronunciation, streak or quiz-score
measurement. Numeric progress must remain available as DOM text; chart failure
must not block navigation. No additional npm dependencies or DB changes.

Use opaque wasm-bindgen handles, mount in an effect and destroy on unmount,
including late async creation. Failure keeps all numeric text and actions usable.
Count and arc fill animate for 300 ms; reduced motion makes both instant and
an active preference change finishes them immediately. A09 reuses this summary
infrastructure when matching is implemented. No persisted chart/session data.


## D39 Matching first-attempt pair accounting

Approved explicitly during A09 on 2026-10-29. A wrong attempt using a card for
word A and a card for word B disqualifies BOTH represented pairs from the
First-attempt correct pairs numerator. Later correct matches still increase
live correct and consecutive-correct/streak counts. Every wrong attempt adds
one Fixed mistake, regardless of whether either pair was already disqualified.
Per-round disqualification resets on the next round. Summary denominator remains
four required pairs per matching round. This clarifies D35 without changing
WordIds, label comparisons, layout, canonical inputs or the round RNG stream.


## D41 Practice board readability and pinyin

Approved 2026-10-29 under A49. Center the practice board at a 56rem maximum
width with an opaque theme-aware surface. Matching uses two equal columns
including phones, aligned card heights, contained separate audio controls and
readable matched cards instead of whole-card opacity. Keep feedback timing,
keyboard behavior, shuffled positions and persistent progression actions.
Show display pinyin beneath hanzi/traditional and above Listen for Hanzi-to-
English matching and Hanzi-to-meaning MCQ. Existing comparison keys, canonical
round input, RNG stream, DB and dependencies remain unchanged. This supersedes
the earlier full-width/stacked-on-mobile exercise presentation in UX.

The user's additional drawer-icon/width and setup exercise-help dialog requests
are recorded as A50/A51 follow-ups, with accessible interaction requirements in
UX. They are documentation-only in A49, not implemented by this decision.


D41 amendment, A52 (user-directed 2026-10-29): make matching cards smaller and
place Listen at the right edge alongside the text, removing the audio footer.
Pinyin stays under hanzi/traditional; MCQ's pinyin-above-audio layout is unchanged.
Keep full-page matching free of vertical scroll at representative desktop sizes,
while allowing natural scrolling for long content or small/short viewports.
Maintain native independent audio and a minimum 44px target.


## D44 Practice setup category and PoS filtering

Approved by the user 2026-10-29: add richer Practice setup filters for categories
and parts of speech. Multiple choices combine with OR inside each group and
AND across groups and the current HSK filter. For example, (medical OR technical)
AND (noun OR verb) AND the selected HSK level. An empty group is unrestricted.
The same session filter should remain effective across selected exercise types,
with existing per-variant eligibility still applied.

A61 owns the future setup UI. Searchable multi-select controls, chips, clearing
and pool counts are proposals for its implementation review. Category support
depends on A56's taxonomy/data/schema design; current PoS query support can be
used by a separately scoped setup picker. No category URL encoding, schema,
replay change, library or final UI layout is approved by this decision.
See future setup filters.

---

## D49 Shared cross-route quiz session

**Status:** Approved 2026-11-04 by direct user answer.
**Owner:** [ARCHITECTURE](../../architecture/architecture.md), [PRODUCT](../../product-ux/product.md).

Practice across Matching, Multiple Choice, Sentence Translation and future
exercises belongs to **one shared session** with a unified final result, rather
than separate cumulative sessions per route. Specialized exercise-specific
reducers remain independent; only finalized results enter the shared session.
Unscored capture does not imply speaking proficiency. R68 delivers app-scoped
completed-result aggregation; unified sequencing and durable persistence remain
future work, not claims of this release.

---

## D50 Abandon unfinished exercises on navigation

**Status:** Approved 2026-11-04 by direct user answer.
**Owner:** [ARCHITECTURE](../../architecture/architecture.md), [Current state](../current.md).

Leaving an unfinished question, changing exercise type, or replacing the question
abandons that instance. Returning to the exercise type creates a fresh question.
Abandonment does not count as a wrong answer or provide proficiency evidence.
The shared session records an abandoned identity as terminal; delayed AI responses
and duplicate finalized submissions may not turn an abandoned instance into a
completed one. Specialized exercise reducers retain their interaction state.
R70 implements in-memory identity/tombstone safeguards; it does not implement a
persistent session plan or an acknowledged submission protocol.

---

## D51 Exercise-first setup and dictionary curation

**Status:** Approved 2026-11-04 by direct user instructions following the
Practice and Dictionary mockups.
**Owner:** Practice setup history,
[Dictionary Browse](../../dictionary-data/dictionary-browse.md).

Practice setup starts with exercise-type multi-selection; selected definitions
unlock relevant specialized configuration tabs. Vocabulary comes either from an
explicit personal Word Set (no further HSK/category/PoS filtering) **or** from
multi-select HSK levels and category/PoS filters, with searchable category
suggestions and removable chips. Device-local saved configuration profiles are
approved in principle but need a separate versioned storage contract and tests
before implementation; they contain no answers, scores or recordings. The
shared session rules from D49/D50 remain authoritative.

Browse is an intentionally small search/curation surface: five-row pages,
inline hanzi/pinyin, pronunciation playback via the existing Web Speech API,
Add/Remove from a selected Word Set, and an explicit nonempty selected-set
handoff to Practice. Remove ambiguous one-word Practice and “Translate selected
vocabulary” shortcuts. Use Lucide icon controls for navigation and refresh.
This **amends D45's card-first visual requirement** in favour of a compact list;
its URL-state/advanced-chip plans remain separately unimplemented. R79
implements the Browse slice and selected-set handoff, not the full setup builder.

## Practice setup controls and Picture vocabulary feedback
Approved by the user: make Back an icon button and place it at the left of the setup path widget, with the forward action on the right and a Play icon for Start on Summary. Remove duplicate setup navigation controls, preserve the existing reducer transitions and provide accessible names and keyboard behavior. Also distinguish Picture vocabulary's missing text-model configuration from image backend readiness, with typed Settings links, bounded backend checks and image retry. Preserve the current text-AI scene composition and image-rendering requirements, with no dependency or personal-data format change. The [Practice setup specification](../../learning-practice/practice/practice-session-builder.md) owns the detailed behavior.

## Compact Practice workspace and matching states
Approved by the user after the source-backed proposal, with explicit additional approval to improve selected and matched tiles. Remove viewport-centering whitespace below animal progress, move Back to the workspace toolbar, hide the matching numeric pair/mistake label and use a right-aligned Play icon for shared session Continue actions. Retain accessible names, tooltips, focus, completion gating, progress announcements and save-and-leave behavior. Match column row heights and use restrained selected/matched styles with non-color symbols and readable text. Apply the shared controls across exercise families and add representative root/Pages and narrow-screen regression coverage. No dependency, schema, scoring or stored-data change is authorized by this presentation scope.

## Compact session results and matched-icon removal
The user approved a single compact summary card with one completion count, cumulative reported mistakes and the final verdict breakdown. Remove redundant Practice complete/congratulation labels, repeated completion totals and the extra completion progress bar. Keep save/retry states and existing navigation accessible below results. Read existing assessment mistake counts without changing scoring or storage; show partial coverage or unavailable evidence honestly. Verify retries, mixed evidence and root/Pages desktop/mobile layouts. The user explicitly rejected the newly introduced check icons on matched tiles: remove them from Matching and Word Mosaics while retaining readable styling and accessible matched/disabled semantics. This amendment supersedes the earlier matched-check-symbol presentation. No dependency or schema change is approved.

## Build Hanzi exercise
Approved implementation of a separate spatial component assembly exercise in Practice, with deterministic generation, local vocabulary, existing session assessment and theme-aware controls, no new dependencies or AI requirement. See [shared exercise foundation](../../learning-practice/practice/shared-exercise-foundation.md#build-hanzi--approved-2026-12-01). Initial authored coverage is limited and browser acceptance remains pending.

## Diagnostics, handwriting and Build Hanzi UX
Approved R715 scope: group development diagnostics and consolidate personal files and storage estimates under Storage; replace text refresh with labelled icon controls. Use shared palette-derived rounded stroke progress without persistent numeric counters. Build Hanzi displays spaced Hanzi, trailing audio, pinyin below, icon reset/check, theme-consistent review and independently replaceable component slots. Preserve grading, database schema, dependencies and learner data.

## Practice results and shared sentence presentation
Approved R716: use Practice complete!, vertically centre the completed session composition where feasible, and replace the stacked verdict bar with theme-derived individually labelled bars. Reuse existing translation sentence presentation for transformation with icon actions, draggable assembly, optional authored pinyin and unchanged grading. Global exercise Hanzi size belongs under a separate Settings > Exercises section, not Appearance. See the maintained UX and shared exercise foundation specifications.
