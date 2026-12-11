# Practice setup and session execution


The saved-session recovery workspace uses a full-width responsive ordered exercise grid and outcome-coloured segmented timeline, without a visible percentage or completed/total counter. Cards use catalogue icons and titles, persisted verdicts, scores and available assessment metrics/timestamps; upcoming exercises never expose answers. Current slot is highlighted independently of preparation status. Endless sessions show the existing queue and infinity icon, not a fixed completion fraction. Resume and discard are icon-only; discard uses themed confirmation. Recovery routing, storage and invalid-record handling remain unchanged.

The unavailable-session screen uses a compact, content-height, theme-integrated card with one semantic warning icon, a sentence-case heading and a concise cause. Back to Practice setup and, for retryable errors only, Retry session recovery are icon-only controls with accessible names, tooltips, visible keyboard focus and 44px targets. Omit the repeated Practice session label and generic saved-data disclaimer; retain meaningful Word Set separation information for invalid saved sessions. Recovery does not automatically start a new session or change existing storage behavior.

The setup reducer coordinates the editable draft, exercise options and `SetupNavigation`. Navigation owns current/furthest step, exercise stage, path mode and active configuration tab; the Continue affordance and reducer use the same navigation admission rule. Route source parsing is owned by `setup_flow/vocabulary.rs` and shared by URL admission and initial draft construction. The existing `SessionLaunchSpec` remains the validated launch boundary. Narrative count coupling, retry-policy selection and Type prompt compatibility are handled by their owning option types. Acquired-set selector eligibility uses one shared predicate for initial selection and disabled options. These are structural changes; stored profile configuration and launch validation rules are unchanged.

## Four-step setup

The learner follows **Path -> Exercises -> Material -> Summary**. The setup remains a coherent wizard; Back and Continue never discard configured settings inadvertently. Continue requires the current step to be valid. Selected and unselected controls must be visibly and accessibly distinct.

Approved 2026-11-27: the path widget owns the setup navigation controls. An icon-only Back button sits on its left; an icon-only Continue arrow sits on its right during Exercises and Vocabulary, becoming a Play button labeled Start practice on Summary. The first-step controls are disabled while choosing a path. Preserve the existing reducer transitions, including Back from Configure returning to exercise selection, and preserve configuration when navigating. Buttons have accessible names, tooltips, visible keyboard focus and at least 44px targets. Do not repeat these actions in a separate footer or inside the summary card.

### Path

Present the supported Practice paths without empty spacer panels. A route that cannot create a valid session explains the reason before launch.

### Exercises

The Exercises navigation groups choices by Vocabulary, Characters, Sentences & grammar, Reading, and Listening & speaking, with All as the unfiltered option. Configure remains the separate settings view. Switching category does not modify selected exercise IDs. Sentence Translation configuration offers a Show pinyin flag, rendered only beneath Chinese source sentences; pinyin is not shown when Chinese is the learner's target answer.

Quick Practice includes the local unscored Pronunciation exercise with its existing built-in sentence targets; fixed sessions only. Bulk selection uses a circled check and X, disabled when the current category has no applicable change. The selection count has no redundant progress bar.

Start without implicitly preselecting exercise types. Provide **Select all** and **Clear all** actions with accessible icon labels. Select all only includes supported, currently available activities; AI-dependent exercises are disabled when their required service is unavailable. Preserve exercise configuration while temporarily deselected. The Configure tab exposes each supported exercise's applicable settings; exercises with none have a truthful no-settings state, not an unexplained blank panel.

Use the same visual controls for equivalent option types: segmented controls for short exclusive options, radio cards for descriptive alternatives, switches for independent flags, and clearly marked multi-selection cards. Exercise-specific differences in available settings are permitted. See [shared exercise foundation](shared-exercise-foundation.md).

### Configuration navigation and grammar selection
Configure uses a categorised vertical list of selected exercises, with shared panel, choice and switch treatments. Sentence Transformation supports selecting individual or multiple entries from the 543-entry grammar catalogue or using the entire catalogue. Search includes Hanzi, English and pattern pinyin (with or without tone marks). Topic filtering does not change the effective selection. Each question selects a pattern deterministically from the effective set using its instance seed; only that pattern and its explanation are supplied to AI. Saved generated questions are validated against the same selection. The installed DuckDB catalogue supplies the 543 grammar patterns and their curriculum topics. Arrow keys, Enter and Escape operate the picker. A single interaction reducer owns the query, visibility and highlighted grammar ID; pagination derives from the highlighted ID in the ordered matching results. Query edits reset highlighting, and clicking a suggestion restores search focus. Selection remains owned by the exercise configuration. HSK alignment is outside this scope.

### Shared configuration controls
`zipeek-ui::config` owns reusable section, labelled field and segmented/card group layout primitives. The Practice configuration widgets in `exercise_settings/widgets.rs` bind these primitives to typed callbacks and preserve the existing browser test hooks. Every exercise settings panel uses the shared panel, and the matching panel combines its hints and formats rather than stacking separate panel shells. Shared switches, radio choices, rich option cards, numeric pickers, multi-select cards, constrained numeric fields, selects and the autocomplete input are reused across exercise families. Grammar catalogue loading, filtering, multi-selection and AI generation remain separate from the generic input chrome. No new persisted options, grading rules, dependencies or database schema changes are introduced in this follow-up. Browser behavior remains subject to local verification.

### Material

Translate Sentence and Transform Sentence accept AI-generated material, a personal Sentence Set or all saved sentences. The capability planner decides whether vocabulary is additionally required; sentence-only sessions hide the dictionary and Word Set controls. Mixed sessions can retain both sources. The launch controller queries an ordered, validated snapshot of saved sentences (maximum 1,000 entries and 1 MiB serialized), preserved across resume and replay. Empty, oversized or incompatible translation sources cannot launch. Translation prepares from the stored bilingual sentence without a generation call; the existing AI assessment still requires a configured text model. Transformation requests are anchored to the exact sentence and selected grammar pattern, with at most four sentence candidates per generation attempt. Incompatibility is a preparation failure, not a scored mistake. Transformation caching, complete Sentence Bank management and backup restoration are not yet implemented.


Select HSK/dictionary filters or personal Word Sets, honoring exact-entry exclusions for every exercise and replacement. Display the global excluded count and a link to Word Sets > Excluded. Eligibility counting is a separate cancellable, nonblocking operation, not a synchronous filter triggered by every keystroke. Do not interpret a calculation failure as zero eligible words. The global pool-exhaustion policy is configured in Settings, not in this wizard. See [vocabulary selection](../../dictionary-data/vocabulary/vocabulary-selection.md) and [counting](../../dictionary-data/vocabulary/eligibility-counting.md).

### Summary

Show selected exercise types, source filters, count and effective global policy. Save a named configuration as a Practice profile without including learner results or credentials. Profile management and versioned JSON export/import belong in Saved Practice profiles; see [profile portability](practice-profile-portability.md). Validate the session's eligible source before starting without blocking the UI thread.

### Picture vocabulary prerequisites

Picture vocabulary uses a selected and saved text AI model to compose the scene, then the image generation backend to render it. Starting the image service alone does not satisfy the text-model requirement. Before launch, distinguish missing text configuration from an image backend that is checking, unreachable, preview-only or otherwise unavailable. Use typed missing-service state to select AI settings or Image Generation settings links. Provide Retry image service after a failed check. Text-only generated exercises retain their existing model requirement; local exercises do not require these services.

Image preflight uses the existing backend validation through native IPC in Tauri and through HTTP in the browser. A running process alone does not establish generation readiness. Bound checks to five seconds, cancel obsolete work, reject stale results after selection or endpoint changes, and recheck after retry, service-state changes or reselection. Never invoke inference or send learner data as part of this health check. This preflight does not prove that a saved text model is reachable or that model-backed image inference will succeed.

## Execution contract

### Session persistence concurrency

`PracticeSessionStore::create` acquires the existing asynchronous browser repository lock before invoking Application's `SessionStoragePort` creation workflow. Inventory admission and snapshot writing remain inside that protected operation. Session save, discard, removal and invalid-record cleanup use their existing locked workflows. Launch and replay prepare portable session values before entering storage; Application does not acquire browser locks. See [Practice persistence and lifecycle](../../architecture/modules/practice-session-storage.md) for current launch, replay, consent and storage ownership.

Observation recording and session persistence remain separate writes. Crash atomicity, reset/import interactions and browser failure-path acceptance remain outstanding. Retain coverage for simultaneous create, same-revision competing saves, stale discard, interrupted completion and quota errors. This refinement introduces no storage schema or destructive recovery change.

A dedicated Practice session workspace persists unfinished progress and can be resumed. The top-right leave control is the sole leave action. It opens an icon-first choice of saving and leaving, early finish (available for endless sessions with at least one completed exercise), or discard. The discard choice immediately discards the unfinished session and retains completed learning history; the leave dialog is the only confirmation. Cancellation leaves the session unchanged. The previous Pause control was a save-and-leave command, not an in-place pause; it is now represented by the save choice. The segmented timeline is used only in the recovery overview; active Practice uses the theme creature as its sole visual progress indicator. Recovery tiles have compact horizontal headers, distinct outcome icons, no visible ordinal and omit unused hints. Active exercise cards do not repeat exercise names. Session progress counts completed slots, while exercise-local metrics and long-term learning evidence remain distinct. Skip and Replace preserves the configured slot and past submitted mistakes; results use three verdicts rather than a universal percentage.

Sentence Translation uses the shared word-bank component in a minimal presentation without redundant word-bank labels, start/end tokens or explanatory drag text. Tiles support pointer drag/drop, click removal and addition, and keyboard left/right reordering. Reset and submit are accessible icon-only buttons. The card's exit control remains anchored within the outer card for preparing, ready and failed states. Ink's horizontal progress scene includes a flying crane with plum-blossom accents, using an appropriately dimmed unfilled silhouette.

The [outcome contract](practice-outcomes.md), [shared foundation](shared-exercise-foundation.md) and [acceptance checklist](../../testing-quality/acceptance/approved-behavior-acceptance.md) own those behaviors. The source's translation-specific session host must not be assumed to support all heterogeneous activities merely because the same setup wizard exposes them.

## Implementation and verification pointers

Inspect `crates/zipeek-web/src/practice/session_ui/setup/`, `crates/zipeek-web/src/practice/components/setup/`, `crates/zipeek-exercises/src/practice_draft/` and session persistence services before changing code. This specification is the target behavior, not proof of current implementation.

Earlier implementation snapshots and checkpoint details are preserved in archived setup source.

### Sentence Translation component ownership
Generated Practice Sentence Translation keeps one reducer for selected tile identity, evaluation status, and request revision. The shared `SentenceWordBank` delegates answer and available tile rendering to separate components and owns only transient drag state. Tile moves use the same pure `zipeek_core::sentence_tiles::apply_tile_move` operation as standalone Translation, including invalid-index rejection and repeated-word identity. The compact Practice presentation omits instructional labels; the guided standalone presentation retains its existing guidance. Optional first/last-word assistance is computed by Practice from its answer key and passed only as two tile identities. The word bank never receives the complete solution order and does not expose it through DOM attributes. Async evaluation, abortion and stale-result protection belong to a dedicated local Yew hook. Pinyin and boundary assistance remain configured exclusively in Practice setup; no global provider is introduced. Runtime WASM and browser acceptance remain outstanding.

## Recall review (R816 WIP)

The Recall review vocabulary source selects currently analyzed vocabulary with unresolved recall mistakes. It requires enabled learning recording, fresh committed checkpoints, valid saved exclusions and at least ten eligible dictionary entries. Multiple Choice and dictionary-based Matching are supported. The launch snapshots eligible word identities using the existing session vocabulary contract; saved profiles retain the source intent, not the evidence-derived identities. Home may link to the source using `source=recall-review`. This is not a scheduled review queue.

Grammar pattern selection uses the feature-local `grammar_picker/` module. The picker composes catalogue results and parent-owned selection; `state.rs` owns interaction transitions, `interaction.rs` owns focus, keyboard and outside-click lifecycle, and badge, suggestion and pagination modules own their respective presentation.

Matching uses canonical local dictionary vocabulary for every source, including acquired collections, saved Word Sets and recall review. No model configuration, AI prompt or generated instance is required. Other exercises retain their own preparation requirements. Old AI-generated Matching sessions are unsupported; discard such sessions explicitly before starting a new one.

## Multiple Choice formats and counts

The Multiple Choice configuration tab exposes a question-to-answer matrix using the existing shared Checkbox. Select any of the twenty directional pairs between Hanzi, English, Pinyin, Image and Audio; matching a modality to itself is not offered. Select nonempty sets of allowed counts (2–6) separately for text, image and audio answer options. Defaults: four text choices, two/three image choices, two/three audio choices. The existing fixed/endless seeded schedule selects a permitted format per round, and the step seed chooses a count from the saved policy. Image or audio variants require the corresponding service to be ready at launch/replay; the selected vocabulary must contain enough distinct eligible words. No hidden switch to another format when media preparation fails.
