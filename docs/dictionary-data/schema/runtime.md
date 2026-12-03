# DuckDB runtime and artifact compatibility

The generator uses native DuckDB through `zipeek-db`; `policy.rs` specifies engine and storage compatibility. The browser uses the pinned DuckDB-WASM package and worker assets. Inspect `crates/zipeek-web/package.json`, its lockfile and the generator policy for exact configured versions. Do not infer the running WASM engine from the native engine or storage metadata.

The browser opens the packaged dictionary read-only. Generation, compression and installation are explicit tasks. The locally installed manifest identifies actual artifact filenames, hashes, sizes and table counts; a source snapshot may carry stale generated metadata and omit the binaries. Regenerate and verify the artifact before browser acceptance. Personal learning storage is separate.

The desktop runtime attaches the dictionary read-only and disables external access. Its IPC query guard accepts SELECT/CTE queries and rejects statement separators outside ordinary SQL string literals. Literal gloss delimiters such as `'; '` are permitted; ambiguous quoting or comment syntax in semicolon-containing queries is rejected. The same restriction is checked after parameter binding. A dictionary startup failure reporting "Only read-only dictionary SELECT queries are accepted" indicates an IPC query rejection, not proof of database corruption. Rebuild the native app after guard changes.

See [regeneration](regeneration.md), [database schema](schema.md) and [browser tests](../../testing-quality/e2e/browser-db.md).
