# Native dictionary generator

`zipeek-db-gen` owns native artifact construction and its internal `check` and `generate` subprocess operations. The general CLI owns public `db-check` and `db-generate` argument parsing; the generator accepts only the operation and required path arguments and initializes its own tracing subscriber. It depends on `zipeek-assets` for pinned input verification, stroke acquisition and decomposition parsing, and on `zipeek-db` for native SQL. The separate `zipeek-data-compiler` remains the JSONL-to-Protobuf compiler. `zipeek-cli` invokes the generator as a subprocess for candidate validation and installation workflows; it never links native DuckDB.

1. Verify pinned nonlexical sources and notices.
2. Create the current schema using the native database boundary in `zipeek-db`.
3. Decode the compiled dictionary and import reference data and grammar.
4. Validate catalogue compatibility and persist the normalized lexical aggregate through `lexical/source.rs`, `importer.rs` and `repository.rs`, including character projections.
5. Import Unicode, stroke geometry and decomposition layouts, then prepare search documents/keys.
6. Copy tables into the artifact, construct the English FTS index, compare logical snapshots, checkpoint and reopen read-only.

The lexical repository uses bounded bulk insertion; no separate raw CC-CEDICT, HSK, proverb or AI classification importer is used. The generated database is separate from personal learning storage.

See [schema](../../dictionary-data/schema/schema.md) and [regeneration](../../dictionary-data/schema/regeneration.md).
