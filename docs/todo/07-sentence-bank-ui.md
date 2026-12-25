# Sentence Bank and Practice presentation

Status: partial source implementation; acceptance pending.

`sentence_bank/views/editor.rs` provides registry-driven primary and alternate orthography controls and an unassessed save path for unsupported languages. `sentence_bank/details.rs` renders written forms, pronunciation, translations and form-owned annotations. Full presentation and Practice integration remain unverified.

Sentence Bank now edits ordered written-form lists with add/remove/reorder controls, preserves all forms when accepting a correction and exposes saved-sentence editing. Reassessment uses the next revision; replacement retains original provenance and uses the expected stored revision. Pronunciations, vocabulary and grammar render beneath their owning form, with registry labels for notation, variety and proficiency. Browser interaction, focus and both-base-path acceptance remain open.

## Dependencies

02–06

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-web/src/sentence_bank/`, translation pages, `zipeek-application/src/practice/sentence_material.rs`, shared UI and presentation registries.

## Implementation

Audit and complete shared presentation for generic evidence, optional pronunciation and language-labelled translations, including translation pages and Practice material selection. Verify editor support for ordered forms, capability gating, revision fencing, diagnostic hooks and shared controls. Preserve Tailwind and shared UI contracts.

## Acceptance criteria

No empty mandatory pronunciation display; language-specific exercises gated; collection selection and edit/save work at both base paths; no custom CSS.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Detailed remaining-work contract

**Objective:** Present generic Sentence Bank evidence and admit only supported Practice material.

### Owning specifications

- [ui-architecture.md](../architecture/ui-architecture.md)
- [presentation-roadmap.md](../project-management/presentation-roadmap.md)
- [README.md](../architecture/presentation/README.md)

### Verified source entry paths

- `crates/zipeek-web/src/sentence_bank/views/editor.rs`
- `crates/zipeek-web/src/sentence_bank/details.rs`
- `crates/zipeek-web/src/sentence_bank/controller.rs`
- `crates/zipeek-application/src/practice/sentence_material.rs`

### Implementation sequence and requirements

1. Trace editor create/edit/save, primary and alternate form ordering and registry choices; preserve unassessed save when assessment is unavailable.
2. Render evidence by owning form and language/kind; omit absent pronunciation rather than rendering a mandatory empty field; reuse shared controls and presentation policy.
3. Fence asynchronous assessment results against the current revision and preserve user edits on failure.
4. Audit translation and Practice consumers for implicit Mandarin/English assumptions; gate unavailable exercises before launch.

### Acceptance test matrix

- [ ] Create/edit with alternate forms.
- [ ] unsupported assessment but valid save.
- [ ] empty evidence.
- [ ] multiple translations.
- [ ] stale response after edit.
- [ ] failed save.
- [ ] collection selection.
- [ ] keyboard interaction at root and /zipeek/.

### Scope, decisions and closure

Do not redesign screens or introduce custom CSS; use existing UX and diagnostic selectors. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.


## Practice session overview: pagination, progress and exercise cards

Status: approved documentation backlog; implementation and acceptance pending.

**Objective:** Keep Continue practice and session overview readable and bounded for long fixed and endless sessions without changing stored learning evidence.

### Source entry points

- `crates/zipeek-web/src/practice/session_ui/session_overview/grid.rs`: currently renders every step.
- `crates/zipeek-web/src/practice/session_ui/session_overview/timeline.rs`: currently renders one segment per step, including endless sessions.
- `crates/zipeek-web/src/practice/session_ui/session_overview/tile.rs` and `status.rs`: card metrics and outcome/readiness presentation.
- [UI architecture](../architecture/ui-architecture.md) and [Practice overview](../learning-practice/practice/practice-overview.md).

### Requirements

1. Add bounded, responsive pagination using shared UI controls; show visible range and total records, previous/next and accessible page navigation. Preserve chronological order and stable step identity. Initially expose the current exercise (or latest history for a finished session); preserve explicit page selection during updates and clamp invalid pages. Keep resume/delete actions independent of pagination. Choose page size after responsive layout review.
2. Replace the unbounded segmented timeline with compact determinate progress for fixed sessions, with explicit counts and verified completion semantics. For endless sessions show completed exercise count and current activity without a percentage, artificial denominator or ever-growing bar. Distinguish skipped, unavailable and assessed outcomes; do not equate a cursor position with successful assessment.
3. Refine cards into compact, aligned layouts with exercise type, distinct outcome icon and compact icon-based duration, attempts, mistakes and applicable score/hints; no visible exercise ordinal or redundant metric/outcome text labels. The existing minus icon denotes partially correct, not pending. Replace the bare dash with a distinct, recognizable partial-outcome icon (proposed circled minus); use distinct correct/incorrect icons and accessible names/tooltips for every metric and status. Pagination uses icon-based navigation with accessible page context; no visible numbered page buttons. Retain numeric metric values. Preserve all status distinctions, omit unavailable metrics rather than inventing zeroes, and retain actionable preparation errors. Use shared theme tokens and controls, no custom CSS; keep keyboard and screen-reader access and diagnostic selectors.
4. Keep pagination and presentation state local to the overview; preserve session storage, generation, deterministic ordering, resume/replay and assessment contracts. Do not truncate persisted history. Inspect shared pagination patterns and all overview consumers before implementation.

### Acceptance matrix

- [ ] Empty, single-page, exact-boundary and multi-page sessions; long endless history renders only a bounded page of cards.
- [ ] Page navigation, current exercise visibility, appended steps, session changes and page clamping; no missing or duplicated steps.
- [ ] Fixed progress at start, mid-session and completion; endless mode has no misleading completion percentage or growing timeline.
- [ ] Correct, partial, incorrect, scored, unassessed, skipped, preparing, unavailable and current states remain distinguishable; metrics reflect stored outcomes.
- [ ] Compact responsive layout, light/dark themes, keyboard navigation, accessible labels and no horizontal overflow at root and /zipeek/.
- [ ] Resume/delete and persisted history unchanged; applicable native/WASM and browser acceptance recorded in root handoff.

- [ ] No visible exercise ordinals or numbered pagination buttons; icon-only controls and outcome/metric indicators have accessible names and tooltips; partial outcome cannot be mistaken for minimize or pending.

## R921 implementation checkpoint

Recovery now renders twelve exercise cards per page through shared icon pagination, reports the visible range and total, initially follows the current/latest exercise, preserves an explicitly selected page, and resets/clamps by session identity and page count. Fixed progress counts committed outcomes and separates assessment/scoring, unassessed completion and skips. Endless history uses counts/activity without a percentage, including after finishing. Partial outcomes use a circled-minus icon; cards retain numeric metrics, screen-reader labels, tooltips and preparation/error states.

Sentence Bank assessment responses carry the originating draft and edited-record snapshot; the reducer accepts only a matching active assessment. Failed saves retain the editor. Saved previews now label translation language and kind. Existing ordered-form and optional pronunciation presentation remains.

Browser acceptance for recovery pagination/mobile layout and Sentence Bank at both base paths is being executed; use the root handoff for actual results. Generic-language fixture coverage, alternate-form editing/revision conflicts, unsupported assessment saves and shared translation/Practice consumer acceptance remain open. Do not delete this task on the strength of recovery pagination alone.
