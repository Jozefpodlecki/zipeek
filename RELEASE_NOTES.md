# R742 WIP: canonical lexical schema consolidation

Archive: `zipeek-R742-WIP-lexical-schema-consolidation-20261202-223422.zip`

Baseline: R741. Source checkpoint, not a verified release. R742 WIP consolidates 48 physical tables to 40, merges lexical entry metadata, removes stored flattened English/POS and redundant lexical membership/display/proverb tables, retains search indexes, and extends batch 001 to 50 entries / 92 senses (162 unique source references). No new views or dependency changes.

## Implementation

- `lexical_entries` owns entry metadata, HSK levels, frequency rank and derived Han/scalar counts. Canonical sense/gloss/POS/category/qualifier tables replace redundant storage. Numeric and display pinyin are retained for current query contracts. IDs use UINTEGER where mapped from the protocol; existing application signed WordId range is still enforced.
- Explicit per-table row mapping functions replace string-dispatched mapping. The existing bounded prepared bulk insertion and single import transaction remain; Appender API is not verified. No extra SQL views.
- Browse, practice, sentence/simulator and character query consumers, search documents, publication, snapshot queries, diagnostics and fixtures use the consolidated schema. Existing Word DTOs receive query-time gloss/POS projections; practice still uses an entry-level payload and first-meaning selection, not a fully sense-specific exercise contract. FTS runtime and performance remain unverified.
- Mixed-script character indexing excludes non-Han code points. Counts derive from the canonical simplified spelling, and character positions retain their original scalar positions.
- Batch `001.jsonl`: 18 additional manually authored entries, 48 reviewed and two pending (盘 and the historical proverb). Previously allocated IDs and records preserved. Next lexical ID 51, sense ID 93; first unaccounted CC-CEDICT ordinal 27. Source files preserved at original locations. Unverified source licensing remains unresolved.

## Verification

Python structural checks: JSONL parsing, unique entry/sense IDs, source/category/grammar reference ranges, existing records unchanged, five source SHA-256 checksums, schema/publication table parity and foreign-key ordering, unchanged dependency manifests and lockfile, module declaration. ZIP integrity and root structure checked. These are not native runtime tests. Cargo, rustfmt, DuckDB and browser tooling unavailable; Rust compilation, Rust tests, actual Protobuf validation, DuckDB generation/reopening, FTS/WASM and E2E not run. Full-corpus E2E fixtures may require additional curated vocabulary. No generated binary is supplied.

## Local acceptance

```powershell
cargo fmt --all
cargo check --locked -p zipeek-db-gen -p zipeek-cli
cargo check --locked -p zipeek-web --target wasm32-unknown-unknown
cargo test --locked -p zipeek-db-gen
cargo run --release --locked -p zipeek-data-compiler -- validate
cargo run --release --locked -p zipeek-data-compiler -- compile target/dictionary-r742.pb --wip
cargo run --release --locked -p zipeek-cli -- db-gen generate --dictionary target/dictionary-r742.pb --output target/dictionary-r742-bundle
```

The output paths must not already exist. Prepare nonlexical inputs using the existing Makefile tasks if needed. Verify the generated 50-entry bundle before compress/install. For standard `cargo make db-generate`, use the updated binary at `target/dictionary-wip.pb` instead of the stale R740 binary. Old DB bundles are incompatible with this schema; regenerate rather than migrate.
