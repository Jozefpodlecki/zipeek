# Current state

R852 implementation WIP; bounded crate and std qualified path cleanup (uncompiled); coding standards split into technology-specific documents; R850 import audit removed adjacent duplicate globs; compiler resolution remains pending; 1252 Rust files received internal wildcard import cleanup (uncompiled); framework prelude wildcard imports restored across the workspace (uncompiled); 30 additional diagnostics, simulator, Sentence Bank and translation modules received markup cleanup (uncompiled); 30 additional application UI modules received markup cleanup (uncompiled); prior native workspace and WASM compilation passed. MSI verifier migration and 30 shared UI source formatting edits are uncompiled. Windows MSI verification, frontend compilation and full runtime acceptance remain open.

Compiler editorial metadata synchronized with the 700-category catalogue; static comparison passed, db-compile acceptance pending.

## Active priorities
- Sentence difficulty is unassessed; independent labels removed. ZDF sentence methodology and integration remain open (TODO-04).

- **Sentence Bank:** active relational annotations, language-tagged primary text, separate pronunciation, translation and proficiency rows; Generic ordered written forms and registry-driven editor implemented, with optional explicit Mandarin assessment. Database-generated numeric identities and scalar occurrence spans implemented. Next: generic pronunciation/translation collections, proficiency provenance and canonical occurrence references; coordinate native/WASM plans, AI and UI. No parallel schema. Explicit development personal-store reset required; no reset performed.
- **Linguistic architecture:** E5-A1 next after Sentence Bank; E1–E4 source WIP, E6–E9 outstanding. See [roadmap](linguistic-architecture-roadmap.md).
- **Practice catalogue:** P18/P19 source WIP; specialized Matching, Type and Multiple Choice controls, exact material suitability, presentation metadata, live admission and aliases remain open.
- **Presentation and plugins:** DP7 partial, remaining declarative presentation and product composition/capability isolation pending. See [presentation roadmap](presentation-roadmap.md) and [plugin policy](decisions/plugin-policy.md).
- **Handwriting:** W8/W9 acceptance and remaining extraction pending.
- **Taxonomy:** 700 definitions, 66 roots, routine expansion closed. Assignment coverage and overlap audit remain open. Run `db-compile`, regenerate and install dictionary; physical schema version remains 1.

Detailed next work: [active implementation queue](../todo/README.md).

## Remaining engineering work

- Practice cross-store transactions, bounded journal, cross-tab/reset races, OPFS failure paths; simulator fencing and worker lifecycle.
- Recording and speech resource ownership, native updater/shutdown, service isolation, shared UI/accessibility and remaining exercise orchestration.
- Sentence Bank maintenance, backup/restore, persistent bookmark reconciliation and transformation cache.
- Editorial reconciliation, lossless export, numeric Pinyin protocol, alternative character forms, sense-specific Practice selection, database-backed course content.
- Generator diagnostics, offline test isolation, native unpack safety and Windows sidecar access recovery.
- AI Tutor deferred pending prerequisites and explicit implementation approval.
- See [technical debt](technical-debt.md), owning specifications and root `RELEASE_NOTES.md` for detailed inherited unresolved checkpoints.

## Acceptance gates

- Rebuild native and WASM, run formatting, Clippy, relevant unit and DuckDB tests, and browser/desktop E2E at both base paths.
- Verify dictionary installation, Browse/FTS, Practice, personal storage, optional services, and Docs generation/search/navigation.
- Source changes are not runtime acceptance. No dependency changes or personal data deletion in this checkpoint.
