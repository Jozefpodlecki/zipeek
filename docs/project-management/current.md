# Current state

R901 WIP: Pronunciation now prepares a seeded selected-vocabulary prompt with a local synthesized reference. Fixed/endless hosts, compact live microphone feedback, local recorded-audio transcript checking and unscored continuation share the regular session lifecycle. Removed the generic Catalogue presets panel while retaining typed defaults and saved configurations. Catalogue regeneration and native/WASM/browser acceptance pending.

R900 WIP: generated speech persistence saves recovery WAV before compression and publishes FLAC without write-time verification; normal disk playback uses a dedicated decoder and can reuse recovery audio. Removed redundant filename prefix while preserving existing digests, added native folder opener and compact paginated memory/disk inspector. New protocol requires coordinated service and host rebuild. Actual Qwen codec reproduction and runtime acceptance pending.

R899 WIP: vocabulary category catalogue now consumes the selected manifest-verified filesystem source without a compiled copy or global cached catalogue. Artifact export derives hierarchy order from imported rows. Existing taxonomy version, lexical-source checksum validation and physical schema retained; compile and DuckDB acceptance pending.

R898 WIP: grammar catalogue, functions, realizations, typed feature/slot constraints, examples and candidate markers are dictionary-owned. Removed pedagogy grammar build script and all generated arrays; Practice and translator use sparse stable IDs and DB targets. Regenerate/install dictionary; no personal reset performed. Existing Mandarin generation remains capability-specific; full linguistic validation, localized presentation and workflow acceptance pending.

R897 WIP: Matching uses seven theme-derived categorical tints, shared by both cards of each pair, with readable text and disabled selection/audio. Existing layout and continuation retained; visual and runtime acceptance pending.

R896 WIP: shared automatic continuation hook and persisted exercise settings; enabled for completed Matching and correct Multiple Choice only. Exit confirmation and transition suspension; existing assessment ticket reused. Other exercise integrations and runtime acceptance pending.

R895 WIP: explicit pronunciation and expressive synthesis profiles through client, HTTP, coordinator, worker, Qwen sampling and cache identity. Experimental presets; existing callers default to pronunciation. Live quality benchmark, content verification and bounded retry remain outstanding. No compilation or model execution.

R890 WIP: configurable Multiple Choice Pinyin, manual pronunciation and prompt autoplay; scoped speech cancellation and conservative recognition evidence; Matching reading-aware playback and cue suppression. Source-only, acceptance pending.

R889 partial WIP: vocabulary-generated Sentence Builder. Added selectable generated source, vocabulary planning, conditional AI admission, generated challenge persistence and local rendering using the existing validated Translation sentence generator. Built-in and saved paths remain. Dictionary reference catalogue adds a vocabulary preparation and AI service row; regenerate/install dictionary before use. No DDL or dependency changes. Grammar-only/combined generation, unified source selector and lexical/grammar evidence remain outstanding. No Rust compilation, live AI, browser, dictionary generation, Docs generation or native unpack acceptance performed.

Write Hanzi Practice now selects one eligible character occurrence per word and rotates the session-seeded vocabulary pool per configuration. Continue submits only that character; standalone Studio is unchanged. Source WIP; compilation and browser acceptance pending.

Approved native visual scheduling and assessed-image cutover remain incomplete. Current implementation removes unconditional lexical Kaikki retrieval, requires evidence-gap tool arguments, adds bounded successful-result reuse and separates transport timeout from session deadline. Same-outcome visual reassessment is fixed; outcome-changing reassessment reproduces a DuckDB foreign-key limitation under the required unchanged schema and atomic transaction. TODO-11 retains the failing regression and remaining coordinated implementation; no task accepted.

R886 documentation-only WIP: deployment target runbooks, browser/Pages workflow distinction and Linux CI packaging correction; platform acceptance remains open. R885: reconciled Browse, Word Sets, motion and database provider ownership against current Rust source; removed obsolete Browse paths, debounce and provider-scope descriptions. R884: all 41 workspace member names and dependency-name sets checked, missing TLS feature declaration documented, Docs route and transport contracts corrected; static inline link/heading scan passed. R883 introduced explicit component/state/provider decisions, icon-first information density and evidence-based documentation quality gate added. Targeted provider source inspection completed; exhaustive claim-level audit and numerical quality certification remain outstanding. Prior R882 article inventory and explicit source-reference scan completed, with targeted recording, E2E, provenance and AI timeout corrections. Exhaustive claim-level review remains open; source remains the R859 implementation. Reconciled Practice registry/coverage, game catalogue, 27 open issues, coding standards, architecture data flows and documentation navigation. Split large editorial, crate, decision and future contracts into owning modules. No task accepted or removed. Runtime and publication gates remain open.

The earlier source checkpoints include ranked Type/Character Builder/Word Mosaics selection, language-aware evidence and assessment contracts, registry/service dispatch, relational projections and extensive import/markup cleanup. These remain uncompiled in this handoff; prior native/WASM build evidence does not establish current acceptance. Inherited MSI, native/WASM, dictionary and full runtime gates are preserved in the root handoff.

Compiler editorial metadata synchronized with the 700-category catalogue; static comparison passed, db-compile acceptance pending.

## Active priorities
- Sentence difficulty is unassessed; independent labels removed. ZDF sentence methodology and integration remain open (TODO-04).

- **Sentence Bank:** active relational annotations, language-tagged primary text, separate pronunciation, translation and proficiency rows; Generic ordered written forms and registry-driven editor implemented, with optional explicit Mandarin assessment. Database-generated numeric identities and scalar occurrence spans implemented. Generic pronunciation/translation and proficiency collections, revision-bound provenance fields, form-owned occurrences and fingerprint-scoped lexical references are present in core and relational storage. Next: verify registry and repository boundaries, complete provenance lifecycle, alternate-form provider annotations, presentation and stable identity reconciliation; coordinate native/WASM plans, AI and UI. No parallel schema. Explicit development personal-store reset required; no reset performed.
- **Linguistic architecture:** E5-A1 inventory coordinates with Sentence Bank reference work; E1–E4 source WIP, E6–E9 outstanding. See [roadmap](linguistic-architecture-roadmap.md).
- **Practice catalogue:** R859 assessment-aware ranked vocabulary selection source WIP; session cache and cross-session exposure remain open; P18/P19 source WIP; specialized Matching, Type and Multiple Choice controls, exact material suitability, presentation metadata, live admission and aliases remain open.
- **Presentation and plugins:** DP7 partial, remaining declarative presentation and product composition/capability isolation pending. See [presentation roadmap](presentation-roadmap.md) and [plugin policy](decisions/plugin-policy.md).
- **Handwriting:** W8/W9 acceptance and remaining extraction pending.
- **Taxonomy:** 700 definitions, 66 roots, routine expansion closed. Assignment coverage and overlap audit remain open. Run `db-compile`, regenerate and install dictionary; physical schema version remains 1.

- **Refinement diagnostics:** approved compact main header with aggregate queue totals, retaining worker/report controls; task 11, not yet implemented. Also queued primary-source-first evidence admission, duplicate lookup/provenance prevention, category retrieval investigation and transport timeout versus session deadline diagnostics.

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
