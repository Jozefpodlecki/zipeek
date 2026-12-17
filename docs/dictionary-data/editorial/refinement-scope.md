# Refinement scope and source authority

Part of the [Zipeek — Canonical lexical dataset refinement](../../DATASET_REFINEMENT.md) contract.

## 1. Objective

Continue building Zipeek's canonical Chinese lexical dataset through manual linguistic refinement, reconciliation and enrichment of the original dictionary sources.

The objective is not simply to convert CC-CEDICT into JSONL. The objective is to create a comprehensive, semantically classified, linguistically accurate and structurally normalized lexical dataset suitable for:

- Dictionary browsing and search.
- Thematic vocabulary exploration.
- HSK preparation.
- Vocabulary acquisition.
- Grammar learning.
- Course content.
- Contextual exercises.
- Reading and writing exercises.
- Semantic vocabulary relationships.
- Targeted learning activities.

The canonical data pipeline is:

JSONL → Protobuf → DuckDB → Application

JSONL is the authoritative authored lexical representation. Protobuf and DuckDB are generated artifacts.

Accuracy, semantic completeness and consistency take precedence over throughput.

## 2. Establish the current state

Before making changes:

- Read `AGENTS.md`.
- Read `docs/project-management/current.md`.
- Read `docs/dictionary-data/editorial-workflow.md`.
- Read the current lexical protocol documentation.
- Inspect `crates/zipeek-data-compiler/data/metadata.json`.
- Inspect the existing numbered JSONL batches.
- Inspect the Rust lexical protocol definitions.
- Inspect the Protobuf schema.
- Inspect the compiler validation and auditing implementation.
- Inspect the semantic category taxonomy.
- Inspect the part-of-speech taxonomy.
- Inspect the available grammar pattern identities.
- Inspect the existing source snapshot registry.

Run:

```powershell
cargo run --release -p zipeek-data-compiler -- audit
```

Use the actual repository state and audit output to determine:

- Existing canonical entry count.
- Existing sense count.
- Reviewed and pending entry counts.
- Lexical identity high-water mark.
- Sense identity high-water mark.
- Current JSONL batch.
- Remaining batch capacity.
- First unaccounted CC-CEDICT record.
- Outstanding source coverage.
- Existing classification coverage.

Do not assume that previously documented checkpoints are accurate.

The canonical JSONL, metadata and compiler audit are authoritative.

## 3. Original source datasets

Cross-reference the following five pinned source datasets under `crates/zipeek-db-gen/data/`:

1. `cedict_ts.u8`
2. `chinese_proverbs.csv`
3. `成语及俗语词典.json`
5. `hsk-complete-a66fd30.json`

Use the snapshot identities, checksums and record identity conventions defined in `metadata.json`.

These datasets are reference evidence, not the canonical application dataset.

Do not modify, relocate, regenerate, reformat or delete the original source files.

Verify source checksums and record counts before commencing editorial work.

Do not silently replace a pinned source with a newer version.

Do not change source licensing status without verified licensing evidence.
