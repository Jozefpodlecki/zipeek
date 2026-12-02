# DuckDB runtime and artifact compatibility

The generator uses native DuckDB through `zipeek-db`; `policy.rs` specifies engine and storage compatibility. The browser uses the pinned DuckDB-WASM package and worker assets. Inspect `crates/zipeek-web/package.json`, its lockfile and the generator policy for exact configured versions. Do not infer the running WASM engine from the native engine or storage metadata.

The browser opens the packaged dictionary read-only. Generation, compression and installation are explicit tasks. The locally installed manifest identifies actual artifact filenames, hashes, sizes and table counts; a source snapshot may carry stale generated metadata and omit the binaries. Regenerate and verify the artifact before browser acceptance. Personal learning storage is separate.

See [regeneration](regeneration.md), [database schema](schema.md) and [browser tests](../../testing-quality/e2e/browser-db.md).
