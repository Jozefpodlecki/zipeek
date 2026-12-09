# Native dictionary generator

`zipeek-db-gen` owns native artifact construction and its internal `check` and `generate` subprocess operations. The general CLI owns public `db-check` and `db-generate` argument parsing; the generator accepts only the operation and required path arguments and initializes its own tracing subscriber. It depends on `zipeek-assets` for pinned input verification, stroke acquisition and decomposition parsing, and on `zipeek-db` for native SQL. The separate `zipeek-data-compiler` remains the JSONL-to-Protobuf compiler. `zipeek-cli` invokes the generator as a subprocess for candidate validation and installation workflows; it never links native DuckDB.

1. Verify pinned nonlexical sources and notices.
2. Create the current schema using the native database boundary in `zipeek-db`.
3. Decode the compiled dictionary and import reference data and grammar.
4. Validate catalogue compatibility and persist the normalized lexical aggregate through `lexical/source.rs`, `importer.rs` and the private `repository/` modules, including character projections. The repository loads its shared SQL from `lexical/projections.sql`; difficulty insertion uses the shared 2,048-row bulk limit. World import and its fixture tests live under `world/`.
5. Import Unicode, stroke geometry and decomposition layouts, then prepare search documents/keys.
6. Copy tables into the artifact, construct the English FTS index, compare logical snapshots, checkpoint and reopen read-only.

The lexical repository uses bounded bulk insertion; no separate raw CC-CEDICT, HSK, proverb or AI classification importer is used. The generated database is separate from personal learning storage.

The lexical repository root contains declarations and deliberate exports. `writer.rs` coordinates metadata, entries, sentences and derived projections. `metadata.rs`, `sources.rs` and `sentences.rs` own their row assembly; `entries/rows.rs` owns canonical entry, sense, form, relationship and provenance rows. `entries/writer.rs` retains the dependency-ordered table sequence. `value.rs` owns checked integer/text/NULL conversion and textual enum serialization, including difficulty enums. `batch/writer.rs` owns bounded buffering, prepared-statement reuse, tail batches and table progress logging. `projections.rs` executes the existing shared projection SQL; `tables.rs` retains the artifact-copy inventory. Difficulty row assembly remains in `difficulty.rs`.

`lexical/importer.rs` remains the transaction owner, including rollback and transparent original/rollback errors. The refactor preserves table/row/parameter order, the shared 2,048-row limit, source-before-resolution insertion and existing projection SQL. It does not change dictionary inputs, generated schema or logical output contracts. The existing batch regression moved to `repository/batch/tests.rs`; it was not executed for this source cleanup.

The generator has no crate-wide warning suppressions. Imports used only by internal regressions live in their test modules. Production catalogue parsing retains all structural, semantic and hierarchy checks and computes insertion levels; prompt definitions and slug collections used only by test callers are built only for test compilation. This avoids retaining prompt-only allocations in ordinary generator runs. This checkpoint was compiler-checked without executing tests, generation or runtime acceptance.

The standalone generator rejects malformed `RUST_LOG` configuration before importing or writing artifacts; an absent filter defaults to `info`. CLI argument and failure regressions live in `zipeek-db-gen/tests/cli.rs`, targeting the actual generator binary. Artifact test staging copies source files before filtering them, so fixture edits cannot modify authoritative inputs through hard links. The artifact integration fixture still needs current lexical source staging before its export scenarios can pass.

Shared example sentences, explicit entry/sense links, sentence source references and the sentence identity ledger are imported from lexical protocol version 2. Dependency-ordered artifact copying includes all three sentence tables. Logical snapshots include their complete ordered rows and schema; runtime checks require the new version-3 table and column contract. The corpus may contain no examples. Tests verify shared content, sense ownership, nullable association uniqueness, deterministic three-example projection, source retention and read-only reopening. Test sentences are synthetic fixtures, never accepted corpus content.

See [schema](../../dictionary-data/schema/schema.md) and [regeneration](../../dictionary-data/schema/regeneration.md).
