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
