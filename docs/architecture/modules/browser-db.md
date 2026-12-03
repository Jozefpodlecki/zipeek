# Browser dictionary adapter and query ownership

## Implemented boundaries

- [`zipeek-db/src/wasm/`](../../../crates/zipeek-db/src/wasm) owns the DuckDB-WASM bridge, local worker asset resolution, manifest validation, transport and connection lifetime. It is not a separate `zipeek-db-wasm` crate.
- [`zipeek-web/src/platform/database/queries/`](../../../crates/zipeek-web/src/platform/database/queries) owns application-facing typed read-only queries, result projection and metadata. Its runtime SQL remains private; Debug uses `Database::storage_statistics()`.
- [`zipeek-web/src/dictionary/browse/`](../../../crates/zipeek-web/src/dictionary/browse) drives Browse searches and pagination; [`services/database/browse_queries.rs`](../../../crates/zipeek-web/src/platform/database/queries/browse_queries.rs) implements the active normalized Browse query. This is **not** an unconnected future query proposal.
- [`zipeek-db/src/wasm/probe.rs`](../../../crates/zipeek-db/src/wasm/probe.rs) is a separate writable personal-data **probe**, not a production learner-history database.

## Runtime and query behavior

The database provider owns readiness and exposes retry on failure. Local worker, Arrow and dictionary assets are prepared explicitly. The installed manifest and the live database establish artifact/runtime facts; do not rely on a historical row count.

Browse uses the normalized lexical schema, exact result counts, ten-row pagination and English FTS with written-form/pinyin matching. See [queries](../../dictionary-data/schema/queries.md). Browser compatibility and current query behavior require acceptance at root and `/zipeek/`.

## Personal Practice learning-history boundary
`PersonalLearningHistory::new(document)` owns the browser document and provides instance operations. `HistoryRows` is a validated collection of persisted history evidence. The `HistoryLock` adapter executes the DuckDB future inside an exclusive Web Locks callback and holds the operation result in Rust rather than encoding domain state through JavaScript tuples. SQL resides in `personal_history/queries.rs`. Each DuckDB session's connection is borrowed while active; no parallel connection is implied by cloning JavaScript handles. Recognition history and persistence simulation now share this typed lock path through constructor-owned `Document` dependencies. Typed errors and results remain in Rust rather than being round-tripped through JavaScript serialization.

## WASM DuckDB error boundaries
The public `DbError` facade retains the browser database API boundary. `JsInteropError` captures JavaScript exception context, `duckdb_api::PreparedError` differentiates statement preparation, execution, row conversion and cleanup, and `duckdb_api::TransactionError` distinguishes transaction lifecycle failures. Both execution-plus-cleanup and operation-plus-rollback failures retain both typed causes. Dictionary HTTP, byte-size and checksum failures use `DictionaryTransportError`. `DbConnection::execute_prepared` owns the prepared statement lifecycle. Existing generic row and persisted evidence decoding remains `DbError::Decode`, with a separately scoped future review before changing consumer contracts. No schema, persistence, dependency or transaction-state semantics were intentionally changed. Native/WASM compilation and browser acceptance remain unverified.
