# Lexical identity and ingestion boundaries

## Ownership and current representation

`crates/zipeek-core/src/canonical_identity.rs` owns positive nonzero u32 entry, sense, example, category, snapshot and record identity wrappers. `GrammarPatternId` permits zero. `zipeek-data-protocol/src/identity.rs` re-exports these types. The protocol's `model.rs` embeds simplified, traditional and pinyin fields in entries and alternative forms. `LexicalForm` has kind, spelling, reading, optional HSK membership, source references and a list of sense IDs; it has no independent form ID. The planned E5 representation must not be described as already installed. See the [linguistic roadmap](../../project-management/linguistic-architecture-roadmap.md).

## Separate allocation paths

Editorial high-water and retirement rules belong to the [lexical protocol](lexical-protocol.md). The generator additionally allocates ingestion identities in `crates/zipeek-db-gen/src/lexical/ingestion.rs`. Its entry lookup key is simplified text, traditional text and normalized pronunciation separated by tabs. The ledger `lexical-identities.json` contains separate entry and sense maps. The generator opens `lexical-identities.lock` and attempts an exclusive lock; failure aborts ingestion. Missing ledger starts with empty maps. Existing IDs must be unique within each map, greater than the corresponding reserved editorial high-water and no greater than signed i32 maximum. Allocation reuses an existing key or increments the high-water with range checking. This is not a proof of semantic equivalence or stability across arbitrary source changes, ledger loss or editorial replacement.

## Compiler versus generator validation

| Boundary | Actual check |
| --- | --- |
| Protocol | Interchange version 2; typed identities, dictionary validation and canonical codec. |
| Compiler `sources.rs` | Source inventory and record counts, parsed category definitions and sorted grammar ID inventory. The source verification function does not compare raw source SHA-256 values. |
| Generator `lexical/source.rs` | Decodes compiled bytes, verifies visual fingerprints when present, rejects entry IDs above i32 maximum, computes compiled byte digest; verifies category checksum and taxonomy version. |
| Generator `lexical/ingestion.rs` | Explicit CC-CEDICT snapshot SHA-256 and record-count checks before ingestion. |

The physical dictionary schema version remains 1. The interchange version is independent. A matching compiled digest alone does not establish identity equivalence across rebuilt artifacts.

## Runtime ingestion and persistence

`generator.rs` calls lexical ingestion on the compiled dictionary. Ingestion preserves raw record ordinal, physical line, text, status and optional entry ID. Invalid records are counted rather than silently treated as reviewed. Recognized variant and abbreviation prefixes and standalone classifier glosses are excluded from independent meaning glosses. Reference resolution iterates; ambiguous targets and cycles may remain unresolved. Supplementary ingestion is owned by `lexical/supplementary.rs`. These generated records are distinct from manually reviewed canonical editorial records.

`lexical/importer.rs::import_reconciled` checks catalogues and inserts the dictionary, authored identity inventory and raw records in one database transaction. Errors trigger rollback; rollback failure retains both errors. Difficulty import uses a separate transaction when difficulty data exists. This does not establish atomicity of the entire artifact generation pipeline.

## Verification and remaining scope

Existing ingestion tests cover chained references, cycles, mixed glosses, ambiguous targets, pinned CC-CEDICT parsing and ledger reuse. These tests were inspected, not executed. TODO-09 remains the bounded E5-A1 inventory and replacement-map task; this article is not its acceptance deliverable. Independent form identity, sense normalization and cross-build reference reconciliation remain roadmap work. Preserve personal references and do not treat generated IDs as approved remapping instructions.
