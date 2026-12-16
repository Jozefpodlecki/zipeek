# Data coding standards

## Database generator (`crates/zipeek-db-gen`)

- Standalone native generator with its own library and executable; invoke through the CLI and `cargo make db-check` or `cargo make db-generate`. Database-independent acquisition and source verification belong in `zipeek-assets`; the general CLI must not link the generator or native DuckDB. Never generate the dictionary as part of an app build.
- DuckDB native driver ownership, session and transaction lifecycle live in `zipeek-db`; the generator depends on `zipeek-db`, never directly on `duckdb-neo`.
- Reads pinned inputs only - no network calls. Source fetching is a separate
  shell script (see DB.md).
- Verifies SHA-256 of every input file against `MANIFEST.toml` before parsing;
  aborts on mismatch.
- Logs every dropped word, unknown PoS code, level conflict, and gloss-pipe
  replacement.
- D22 requires deterministic logical output: identical verified inputs and
  pinned tooling produce the same ordered rows, IDs, schema/index definitions,
  and import/drop diagnostics. Record SHA-256 for each final `hanzi.duckdb`
  artifact as an integrity check; different runs need not have identical file
  bytes. Do not patch or mask database headers to force a matching checksum.
- Before generation, query `SELECT version()` against the native
  engine, log the returned version, and fail unless it is exactly `v2.0.0`
  (D23 supersedes D21's earlier v1.4.3 condition). Configure and verify
  `storage_compatibility_version = v2.0.0` before creating output; check the actual installed runtime and artifact format rather than relying on an older compatibility claim. Future artifact creation
  must use this configured connection and explicitly compatible storage.
  This is a generator invocation check, not a Cargo build script or an
  automatic application-build generation step.

