# Engineering handoff

Read root `AGENTS.md`, [current state](../project-management/current.md) and the relevant current source and tests before editing. Follow [architecture](../architecture/architecture.md), [coding standards](../engineering/coding-standards.md) and [verification](../testing-quality/acceptance/testing.md). The root `RELEASE_NOTES.md` is the current archive handoff, not a published history.

## Native CLI on Windows

The general CLI is independent of native DuckDB. `cargo make release-cli-build` builds it before pack/unpack. `cargo make prepare-native-duckdb` acquires the v2.0.0 shared libraries from the release origin pinned by the locked duckdb-rs revision, validates the extracted files and records their SHA-256 fingerprints under `target/native/duckdb/`. It reuses unchanged files. Cargo Make declares `DUCKDB_LIB_DIR` on Windows; the generator subprocess receives the corresponding DLL loader path. Only native generator, native workspace gates and desktop sidecar staging depend on preparation. Exit code `0xC0000135` indicates a missing DLL dependency; do not substitute an arbitrary library version. On non-Windows hosts, the existing upstream Cargo native dependency setup remains in use.

Compile the curated dictionary, generate and install its artifact through [regeneration](../dictionary-data/schema/regeneration.md). Source archives do not prove the installed database is current. See [packaging and installation](release-naming.md) for the current source archive contract.
