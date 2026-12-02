# Current WIP source handoff

Archive: `zipeek-R750-WIP-current-docs-lexical-batch-001-20261202-234228.zip`. Baseline: R749.

## Scope

- Documentation is maintained for learners, developers and coding agents. Removed `docs/archive-history/`, the six explicitly requested paths and superseded audit/plan placeholders. Current editorial state and essential outstanding work live in `docs/project-management/current.md`; the manual procedure is in `docs/dictionary-data/editorial-workflow.md`. Retain source licensing, approved requirements and issue evidence.
- Updated dictionary architecture, schema, generation, search, parts of speech, source ownership and user-facing Browse guides against current code. Updated Docs section registration, metadata/order tests and E2E deep links. Regenerated the search index to match the final documentation tree.
- Added 14 manually reviewed or explicitly pending canonical records and 26 senses; previous 201 JSONL lines are byte-identical. The batch has 215 entries, 346 senses, 209 reviewed, 6 pending, 814 distinct referenced source records. Next entry ID 216, sense ID 347, CC-CEDICT ordinal 192 (㞙). Rare readings of 宿, 冥, 最, 碍 and 得 are reconciled; 得 (de2) remains pending.
- No dictionary schema, dependency, compiler implementation or original lexical source changes. Runtime Rust changes are limited to Docs navigation and its tests. No new dependency or module.

## Verification

Python checks passed: all five lexical SHA-256 pins and record counts, category and grammar checksums, entry/sense IDs, reference bounds and relationships, preservation of previous JSONL bytes, relative Markdown link targets and exact Docs index path/content equality. 329 previous Docs files, 200 current Docs files, 130 removed Docs files. Native Cargo/Rustfmt, WASM, Chrome and generated database execution have not been run. The documentation cleanup is not a complete audit of every specialist module; retain current approved policies and open issue evidence, and review remaining specialist descriptions against code when touched.

## Local acceptance

```powershell
cargo make docs
cargo make docs-validate
cargo test -p zipeek-docs
cargo check -p zipeek-web --target wasm32-unknown-unknown
cargo test -p zipeek-e2e --test docs_reader
cargo run -p zipeek-data-compiler -- validate
cargo run --release -p zipeek-data-compiler -- compile target/dictionary-r750.pb --wip
```

The native unpacker may retain obsolete files in an existing checkout. Ensure the removed Docs paths are absent before rebuilding the index. A fresh extraction contains only current paths. Preserve user-owned assets and Git caches.

## Explicitly removed documentation paths

- `docs/architecture/architecture-refactor-opportunities.md`
- `docs/architecture/modules/target-architecture.md`
- `docs/architecture/yew-state-composition-audit.md`
- `docs/archive-history/LEGACY_ACCEPTANCE_LEDGER.md`
- `docs/archive-history/R318_SERVER_ARCHITECTURE.md`
- `docs/archive-history/R451_UI_AUDIT.md`
- `docs/archive-history/RELEASE_HISTORY.md`
- `docs/archive-history/audits/BASELINE.md`
- `docs/archive-history/audits/FUTURE.md`
- `docs/archive-history/audits/PRODUCT_PRACTICE.md`
- `docs/archive-history/audits/SOURCE_RECONCILIATION.md`
- `docs/archive-history/audits/UX.md`
- `docs/archive-history/audits/e2e.md`
- `docs/archive-history/audits/maintained-source-snapshots/architecture-architecture.md`
- `docs/archive-history/audits/maintained-source-snapshots/architecture-audio-recording.md`
- `docs/archive-history/audits/maintained-source-snapshots/architecture-modules-ai-client.md`
- `docs/archive-history/audits/maintained-source-snapshots/architecture-modules-browser-db.md`
- `docs/archive-history/audits/maintained-source-snapshots/architecture-modules-hanzi-stroke-references.md`
- `docs/archive-history/audits/maintained-source-snapshots/architecture-modules-hanzi-writing.md`
- `docs/archive-history/audits/maintained-source-snapshots/architecture-modules-target-architecture.md`
- `docs/archive-history/audits/maintained-source-snapshots/architecture-ui-browse-state.md`
- `docs/archive-history/audits/maintained-source-snapshots/build-deployment-ci-targets.md`
- `docs/archive-history/audits/maintained-source-snapshots/build-deployment-ci.md`
- `docs/archive-history/audits/maintained-source-snapshots/build-deployment-handoff.md`
- `docs/archive-history/audits/maintained-source-snapshots/build-deployment-release-naming.md`
- `docs/archive-history/audits/maintained-source-snapshots/build-deployment-services-image-server.md`
- `docs/archive-history/audits/maintained-source-snapshots/build-deployment-services-sdxl-image-server.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-dictionary-browse.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-personal-personal-data-storage.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-schema-artifacts.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-schema-db.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-schema-learning-evidence-phase0.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-schema-pedagogy.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-schema-personal-data.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-schema-r259-lexical-learning.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-schema-regeneration.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-schema-review.md`
- `docs/archive-history/audits/maintained-source-snapshots/dictionary-data-vocabulary-translate-dictionary-verification.md`
- `docs/archive-history/audits/maintained-source-snapshots/engineering-coding-standards.md`
- `docs/archive-history/audits/maintained-source-snapshots/engineering-courses-authoring.md`
- `docs/archive-history/audits/maintained-source-snapshots/engineering-docs-markdown-renderer.md`
- `docs/archive-history/audits/maintained-source-snapshots/games-character-hunt.md`
- `docs/archive-history/audits/maintained-source-snapshots/games-games-source-audit.md`
- `docs/archive-history/audits/maintained-source-snapshots/learning-practice-courses-courses-curriculum-registry.md`
- `docs/archive-history/audits/maintained-source-snapshots/learning-practice-courses-hsk-grammar-alignment.md`
- `docs/archive-history/audits/maintained-source-snapshots/learning-practice-courses-themes-and-courses.md`
- `docs/archive-history/audits/maintained-source-snapshots/learning-practice-practice-learning-evidence.md`
- `docs/archive-history/audits/maintained-source-snapshots/learning-practice-practice-settings-workspace.md`
- `docs/archive-history/audits/maintained-source-snapshots/learning-practice-translation-translate-analysis.md`
- `docs/archive-history/audits/maintained-source-snapshots/learning-practice-translation-translate-sentence.md`
- `docs/archive-history/audits/maintained-source-snapshots/learning-practice-translation-word-discovery-ai-examples.md`
- `docs/archive-history/audits/maintained-source-snapshots/product-ux-pages-landing-page.md`
- `docs/archive-history/audits/maintained-source-snapshots/product-ux-pages-ux-browse.md`
- `docs/archive-history/audits/maintained-source-snapshots/project-management-plans-e2e-module-refactor-wip.md`
- `docs/archive-history/audits/maintained-source-snapshots/project-management-technical-debt.md`
- `docs/archive-history/audits/maintained-source-snapshots/project-management-user-reported-issues.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-acceptance-ai-classification.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-acceptance-grammar-assessment-content-review.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-acceptance-learner-scenarios.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-acceptance-testing.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-acceptance-ui-acceptance.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-e2e-browser-db.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-e2e-evidence.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-e2e-learning-evidence-e2e.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-e2e-practice-exercise-matrix.md`
- `docs/archive-history/audits/maintained-source-snapshots/testing-quality-e2e-startup.md`
- `docs/archive-history/audits/practice-url.md`
- `docs/archive-history/audits/release-engineering-review-history.md`
- `docs/archive-history/audits/superseded-maintained/architecture--ui-architecture-source.md`
- `docs/archive-history/audits/superseded-maintained/games--cloud-match-source.md`
- `docs/archive-history/audits/superseded-maintained/learning-practice--courses--courses-mosaic-source.md`
- `docs/archive-history/audits/superseded-maintained/learning-practice--hanzi--write-hanzi-activity-source.md`
- `docs/archive-history/audits/superseded-maintained/learning-practice--practice--practice-session-builder-source.md`
- `docs/archive-history/audits/superseded-maintained/product-ux--foundation--ux-appearance-source.md`
- `docs/archive-history/audits/superseded-maintained/product-ux--practice--ux-mcq-source.md`
- `docs/archive-history/audits/superseded-maintained/product-ux--product-source.md`
- `docs/archive-history/completed/2026-10-26.md`
- `docs/archive-history/completed/2026-10-27.md`
- `docs/archive-history/completed/2026-10-28.md`
- `docs/archive-history/completed/2026-10-29.md`
- `docs/archive-history/completed/2026-11-04.md`
- `docs/archive-history/completed/2026-11-05.md`
- `docs/archive-history/completed/2026-11-06.md`
- `docs/archive-history/completed/2026-11-07.md`
- `docs/archive-history/completed/2026-11-08.md`
- `docs/archive-history/completed/2026-11-09.md`
- `docs/archive-history/completed/2026-11-10-cloud-structure-and-e2e-wip.md`
- `docs/archive-history/completed/2026-11-10.md`
- `docs/archive-history/completed/2026-11-11.md`
- `docs/archive-history/completed/2026-11-12.md`
- `docs/archive-history/completed/2026-11-13.md`
- `docs/archive-history/completed/2026-11-14.md`
- `docs/archive-history/completed/2026-11-15.md`
- `docs/archive-history/completed/2026-11-16.md`
- `docs/archive-history/completed/2026-11-17.md`
- `docs/archive-history/completed/2026-11-19.md`
- `docs/archive-history/completed/2026-11-25.md`
- `docs/archive-history/completed/2026-11-26.md`
- `docs/archive-history/completed/2026-11-27.md`
- `docs/archive-history/completed/2026-11-28.md`
- `docs/archive-history/completed/2026-11-29.md`
- `docs/archive-history/completed/2026-11-30.md`
- `docs/archive-history/completed/2026-12-01.md`
- `docs/archive-history/completed/2026-12-02.md`
- `docs/archive-history/completed/PRACTICE_SETUP_HISTORY.md`
- `docs/archive-history/completed/R184-packaging-notes.md`
- `docs/archive-history/completed/README.md`
- `docs/archive-history/completed/archive.md`
- `docs/archive-history/completed/validation-log.md`
- `docs/dictionary-data/schema/learning-evidence-phase0.md`
- `docs/dictionary-data/vocabulary/translate-dictionary-verification.md`
- `docs/engineering/codebase-content-audit-2026-11-19.md`
- `docs/engineering/component-state-refactor-review.md`
- `docs/engineering/statistics-state-audit-2026-11-19.md`
- `docs/engineering/technical-debt-audit-2026-11-19.md`
- `docs/engineering/zipeek-web-refactor-candidates-20261129.md`
- `docs/games/games-source-audit.md`
- `docs/learning-practice/translation/translate-analysis.md`
- `docs/product-ux/themes-courses-approved-concept.png`
- `docs/product-ux/word-sets-proposal-20261104.png`
- `docs/project-management/editorial-reconciliation.md`
- `docs/project-management/plans/e2e-module-refactor-wip.md`
- `docs/project-management/source-accuracy-audit.md`
- `docs/project-management/tasks.md`
- `docs/project-management/technical-debt.md`
- `docs/project-management/user-reported-issues.md`
- `docs/testing-quality/acceptance/ai-classification.md`
- `docs/testing-quality/acceptance/grammar-assessment-content-review.md`
- `docs/testing-quality/acceptance/learner-scenarios.md`
- `docs/testing-quality/e2e/evidence.md`
