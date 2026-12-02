# Current state

The curated lexical pipeline is implemented: JSONL to Protobuf to normalized DuckDB. The user has successfully run the native compiler, the full pinned Hanzi Writer test, and a 50-entry database generation with artifact snapshot and read-only reopen verification. That evidence does not establish browser acceptance or successful compilation of subsequent editorial batches.

## Editorial checkpoint

| Property | Value |
| --- | --- |
| Current batch | `001.jsonl` |
| Entries | 215 / 1,000 |
| Senses | 346 |
| Reviewed | 209 |
| Pending | 6 |
| Next entry ID | 216 |
| Next sense ID | 347 |
| First unaccounted CC-CEDICT ordinal | 192 (㞙) |

Follow [manual editorial workflow](../dictionary-data/editorial-workflow.md). Pending entries include previous unresolved readings/OCR and 得 (dé), where rare lexical senses and reading-specific HSK evidence require further review. Source redistribution rights remain unresolved for the idiom and historical classification inputs.

## Current outstanding work

- Continue the [manual editorial workflow](../dictionary-data/editorial-workflow.md), resolving pending source discrepancies, coverage and redistribution rights. Validate and compile each increment. Complete source reconciliation and verify lossless export before deleting editorial JSONL.
- Test the current generated dictionary, Browse, full-text search, pagination and Practice under both web base paths. Practice still uses an entry-level payload; sense-specific selection remains unfinished. Do not add new SQL views without approval.
- Extend the character inventory to traditional and alternative forms. Preserve one-to-many variant relationships and eliminate lossy reading aggregation; keep character composition distinct from expression meaning.
- Reduce generator logging, capture Git diagnostics, and separate remote-dataset integration tests from ordinary offline tests.
- Correct native unpack deletion semantics without removing unmanaged files or personal data.
- Run current native/WASM builds, relevant unit tests and Chrome E2E; verify Docs search, navigation, heading links and issue images. Verify optional local services and desktop features against their own current contracts; actual signed update, model inference and browser evidence acceptance remain separate requirements.

Specific user-reported issues remain in the [issue library](../issues/OPEN.md). This page tracks current work rather than release history. The existence of tests is not evidence of a passing run.
