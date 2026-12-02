# Manual lexical editorial workflow

This is the continuing data refinement task for agents. The goal is one authoritative canonical dictionary, manually reconciled across the five pinned source datasets. The compiler performs structural checks and serialization only.

## Sources and authority

Read [source inventory](schema/sources.md) and [lexical protocol](schema/lexical-protocol.md). Inspect all relevant records from CC-CEDICT, proverbs, idioms, historical gloss classifications and HSK. Do not treat October classification ordinals as current CC-CEDICT line numbers. Preserve original source bytes and locations. The manually reviewed JSONL takes precedence over source disagreements; Protobuf is its compiled representation and DuckDB its generated read model.

## Review procedure

1. Read `AGENTS.md`, the compiler model and validator, and the current checkpoint in [Current state](../project-management/current.md). Run `cargo run -p zipeek-data-compiler -- audit` when tooling is available.
2. Start at the first unaccounted source record. Retrieve related headwords, alternate readings and variants from all five sources. Check already curated entries to prevent duplicates. Exact lookup and structural counting are permitted; automated semantic classification and merging are not.
3. Decide each canonical entry, distinguish unrelated readings and homographs, group equivalent glosses by sense, and attach genuine abbreviations and variants. Preserve context-specific sense restrictions. Do not infer idiom meanings from constituent Hanzi.
4. Manually assign POS, category IDs, HSK levels, qualifiers, classifiers and grammar references where supported. Use the actual `categories.csv` and grammar catalogue; do not invent IDs. Use `pending` when a linguistic decision is unresolved. Do not invent source records or unverified provenance.
5. Append one complete entry per JSONL line. Each numbered file holds at most 1,000 entries; do not open the next file until the current one is full. Allocate stable positive IDs from the metadata high-water marks. Existing IDs are never reassigned. Preserve source references, and document explicit omissions using the compiler contract.
6. Update metadata high-water marks and the single current checkpoint. Validate source checksums, identifiers and relationships. Run compiler validation and audit, then WIP compile and generator verification where available. Report actual checks and blockers. Do not claim manual review of records not inspected.

The final deliverable is a Protobuf dictionary. Temporary JSONL files can be removed only after complete source reconciliation, licensing clearance and verified lossless export/recompile. The compiler's export command restores editable batches.

## Commands

```powershell
cargo run -p zipeek-data-compiler -- validate
cargo run -p zipeek-data-compiler -- audit
cargo run --release -p zipeek-data-compiler -- compile target/dictionary-wip.pb --wip
```

See [regeneration](schema/regeneration.md) for DuckDB generation. Use a fresh output path for each compilation.
