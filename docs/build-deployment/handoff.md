# Engineering handoff

Read root `AGENTS.md`, [current state](../project-management/current.md) and the relevant current source and tests before editing. Follow [architecture](../architecture/architecture.md), [coding standards](../engineering/coding-standards.md) and [verification](../testing-quality/acceptance/testing.md). The root `RELEASE_NOTES.md` is the current archive handoff, not a published history.

## Native CLI on Windows

The CLI uses the pinned native DuckDB library. Cargo Make's `duckdb-env` task checks the required library and DLL and sets the process environment. Build the CLI with `cargo make release-cli-build` before invoking pack/unpack tasks when its executable is missing or stale. Exit code `0xC0000135` indicates a missing DLL dependency; do not substitute an arbitrary library version.

Compile the curated dictionary, generate and install its artifact through [regeneration](../dictionary-data/schema/regeneration.md). Source archives do not prove the installed database is current. See [packaging and installation](release-naming.md) for the current source archive contract.
