# Engineering handoff

Read root `AGENTS.md`, [current state](../project-management/current.md) and the relevant current source and tests before editing. Follow [architecture](../architecture/architecture.md), [coding standards](../engineering/coding-standards.md) and [verification](../testing-quality/acceptance/testing.md). The root `RELEASE_NOTES.md` is the current archive handoff, not a published history.

## Native CLI on Windows

The general CLI is independent of native DuckDB. `cargo make release-cli-build` builds it before pack/unpack. `cargo make prepare-native-duckdb` acquires the v2.0.0 shared libraries from the release origin pinned by the locked duckdb-rs revision, validates the extracted files and records their SHA-256 fingerprints under `target/native/duckdb/`. It reuses unchanged files. Cargo Make declares `DUCKDB_LIB_DIR` on Windows; the generator subprocess receives the corresponding DLL loader path. Only native generator, native workspace gates and desktop sidecar staging depend on preparation. Exit code `0xC0000135` indicates a missing DLL dependency; do not substitute an arbitrary library version. On non-Windows hosts, the existing upstream Cargo native dependency setup remains in use.

Compile the curated dictionary, generate and install its artifact through [regeneration](../dictionary-data/schema/regeneration.md). Source archives do not prove the installed database is current. See [packaging and installation](release-naming.md) for the current source archive contract.

## Native FTS resource

On Windows `cargo make prepare-native-duckdb` additionally downloads and stages the pinned platform-specific FTS artifact from the official extension repository. Cached artifacts are SHA-256 checked; the engine verifies the signature at LOAD. The Tauri bundle maps `binaries/extensions/fts.duckdb_extension` to `extensions/fts.duckdb_extension`. Runtime startup requires this resource and does not install from the network. Other platforms must supply the matching resource before building. Acquisition and loading require local verification. Preserve any refined operational dictionary by pointing `ZIPEEK_NATIVE_DICTIONARY` at the existing file outside the staging directory; the existing staging workflow can replace its staged copy.

## Windows sidecar access-denied recovery

If `tauri-build` reports Windows OS error 5 while processing an external binary, first stop the running desktop development session and its AI, image and speech sidecars normally. Check for any remaining Zipeek processes and inspect the staged binary and destination permissions; a running executable, security software or filesystem permissions may prevent replacement. The build log alone does not establish which cause applies. Preserve the installed dictionary and personal learning data; do not delete the entire target or staging tree as a first response.

From the workspace root, run `cargo make desktop-sidecars-rebuild` to rebuild and stage the debug services, then `cargo make desktop-dev`. If access is still denied, capture the failing path and backtrace using `$env:RUST_BACKTRACE = '1'` before retrying. Inspect the source and destination with Windows process/permission tools. Do not disable security software or introduce a dependency change to bypass the failure. The existing staging code already avoids rewriting identical binaries; Tauri's later copy is a separate operation. This recovery has not been verified against the reported Windows failure.
