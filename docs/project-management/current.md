# Current work

## Header dragon proportions (approved, WIP)

Generated a new transparent violet-and-gold dragon with a long, shallow silhouette. The header uses a proportion-preserving raster viewport instead of stretching the former artwork with `object-fill`; narrow layouts retain the head and a screen-reader-accessible brand name. The focused header test target compiles. Root/Pages Chrome checks for desktop/mobile geometry, theme contrast, keyboard details and reduced motion are in progress. Evidence state remains unavailable/unassessed.

## Type Hanzi input browser coverage (2026-11-30)

Completed the approved automated Type/Hanzi coverage: all eight Chrome scenarios passed across `/` and `/zipeek/`, with validated MP4s and captured checkpoints. They cover Hanzi entry/correction, composition/Enter guards, paste-input events, retry evidence, reload, focus and next-round reset. Both harness WASM builds passed after a one-line correction to an existing borrow-lifetime error in the Characters page. See the [completed record](../archive-history/completed/2026-11-30.md). Next: Windows Microsoft Pinyin and mobile IME candidate-window checks remain manual; full E2E acceptance is separate, including the known missing Characters route-matrix case.

## Supplied proverb import (2026-11-29)

The approved importer produces 3,035 `proverbs` rows from the supplied CSV, omitting one empty placeholder and removing `Lit.` labels while retaining the translation text. The original CSV is unchanged. Source attribution, manifest checksums, export/read-only reopening and the installer notice requirement are integrated. Passed 77 generator unit tests, 20 schema/preparation integration tests and six installer tests. The final candidate at `target/db-workflow/generated/proverbs-20261129-final` passed full generation/read-only reopening and all nine artifact file checksums, with 120,970 dictionary entries and 3,035 proverbs. See the [completed record](../archive-history/completed/2026-11-29.md). The installed dictionary and personal data are unchanged. Next: retain the separate dictionary installation/browser acceptance work below; this source handoff does not establish browser acceptance.

## R711 dictionary and learning integration (WIP)

The Rust-native Unicode radical importer reads verified Unihan ZIP inputs. The user reported successful native database generation and read-only artifact verification on 2026-11-29 (120,970 dictionary entries, DuckDB v2.0.0). Radical and stroke-table row counts have not yet been separately audited. Classifier associations and curated CC-CEDICT JSONL ingestion remain pending.

The Characters & Radicals page now offers a 100-region acquisition mosaic, with database-backed browsing of all dictionary characters and 214 Kangxi radicals, persisted Character and Radical study sets, and a simple local reveal/review drill. The collection partition is based on the first listed Kangxi radical, with unassigned characters distributed by Unicode scalar; it is not a curated pedagogical sequence. Advanced exercises do not yet consume these study sets. Grammar retains its Classifiers entry point to Classifier Market.

**Verification update:** The focused Type/Hanzi harness builds compiled the current WASM app successfully for both root and Pages. The new Type journeys passed; course mosaic/inventory acceptance remains pending.

**Next:** Run the locked WASM build and address any further diagnostics. Verify the course mosaic, all-inventory partition, local set persistence and review drill at both `/` and `/zipeek/`. Audit generated radical/stroke table contents and connect acquired sets to the established practice engine after native/browser validation.

**Specifications:** [Schema](../dictionary-data/schema/schema.md), [sources](../dictionary-data/schema/sources.md), and [regeneration](../dictionary-data/schema/regeneration.md).


### R711 WASM integration checkpoint

The latest Characters & Radicals mosaic source has compile-error fixes for missing imports, service typing, Yew composition listeners, action props, and diagnostic props. Local WASM compilation and browser interaction tests remain pending.

