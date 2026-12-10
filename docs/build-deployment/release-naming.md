# Release archive naming and installation

## Numbered source handoffs

The current native `zipeek-cli` unpack discovery accepts two timestamped forms:

```text
zipeek-R<number>-<description>-YYYYMMDD-HHMMSS.zip
zipeek-R<number>-WIP-<description>-YYYYMMDD-HHMMSS.zip
```

Only the current canonical forms are recognized; historical lowercase release prefixes and trailing WIP markers are not supported. A WIP checkpoint is not an accepted major release. Use a real UTC packaging timestamp, a positive decimal release number and a lowercase hyphen-separated description. Check the latest established release before incrementing the number.

The filename patterns above are illustrative; obtain the actual sequence and timestamp from the release process.

`cargo make unpack` searches Downloads for the highest numbered native release or checkpoint. When both a completed release and a WIP checkpoint have the same number, the completed release has priority. An explicit archive path avoids relying on Downloads selection:

```powershell
cargo run -p zipeek-cli -- unpack C:\path\to\archive.zip
```

Before delivering an archive, validate that its filename is recognized by the actual parser in `crates/zipeek-cli/src/archive/discovery.rs`. Check the ZIP structure for `Cargo.toml`, `Cargo.lock`, `AGENTS.md`, the `crates/` and `docs/` trees at the ZIP root, with no wrapper directory. The CLI also validates required source files before modifying the checkout. Preserve local edits and backups before unpacking.

ZIP entries with non-ASCII paths must use UTF-8 filename bytes and set general-purpose bit 11 in both local and central headers. Validate decoded entry names against the actual source inventory; a CRC-only integrity check does not validate filename encoding. The current idiom source is `crates/zipeek-db-gen/data/chinese_idioms_and_sayings.json`, matching the compiler source manifest. Do not rename it to a historical non-ASCII name.

After packing, run the native handoff acceptance test with `ZIPEEK_SOURCE_ARCHIVE` set to the archive's absolute path:

```powershell
cargo test --locked -p zipeek-cli full_handoff_matches_source_after_native_unpack -- --ignored --nocapture
```

This checks the actual release filename parser and discovery, extracts through the native CRC/path/size guards into an isolated directory under `target/`, and compares restored source bytes with the packer's current source inventory. It does not restore over the working checkout.

The legacy `unpack.ps1` expects an older date-only naming format. The current time-stamped handoff contract is authoritative for `cargo make unpack`; do not assume legacy PowerShell acceptance. Do not silently rename an old archive to a higher release number.

## Web asset installation

The only web asset root is `crates/zipeek-web/static/`. Source illustrations, including `landing/panorama.webp`, belong in the archive. The CLI uses a single generated-asset classification for packing, extraction and installation. Preserve installed dictionary bundles, generated vendor/worker/Docs assets, geography, stroke and audio outputs. Source-owned asset directories present in the archive are restored; mixed directories are copied file by file. Generated assets must be rebuilt through their owning tasks, not added to source ZIPs. Rebuild the CLI before unpacking a checkpoint that depends on an updated unpacker; when the prebuilt CLI is older, first install its source, rebuild it, then unpack the same archive again.

Private WIP source handoffs retain the exact supplied CC-CEDICT and idiom snapshots even though Git ignores them; they are not authorisation for public redistribution. Optional Kaikki, acquisition staging, transient lexical identity locks and redundant extracted Unihan members are excluded. HSK and Unicode have pinned acquisition in the aggregate dictionary task and dataset-specific Git exclusions; private WIP handoffs retain their already verified bytes for offline source transfer. See [dictionary sources](../dictionary-data/schema/sources.md).

DuckDB spill directories named `.tmp` and entries beginning with `duckdb_temp_` are transient runtime data, excluded from Git and native source archive traversal/extraction. They are not persistent dictionary or personal databases. Do not delete active spill files.

## Native source snapshots

`cargo make pack` produces a different archive under `target/`:

```text
zipeek-source-<workspace-version>-YYYYMMDD-HHMMSS.zip
```

A source snapshot does not use the numbered handoff naming convention. To restore it, supply the path explicitly to the CLI. Review excluded generated assets and source completeness before using any archive as a release handoff.

## Numbered major-release acceptance

The following **major-release-only** gate does not apply to routine tasks, WIP checkpoints, documentation-only changes or native `cargo make pack` snapshots. A numbered major release requires purposeful improvements to at least **20 distinct `.rs` paths**, compared against the agreed baseline. Count each qualifying path once from the final diff; generated code, placeholders, wrappers without meaningful behavior, renames, formatting-only edits, comments and non-Rust files do not qualify.

Do not inflate the count by splitting modules, adding hypothetical features or modifying unrelated code without approval. If the planned work reaches fewer than 20 qualified files, report the shortfall and propose additional valuable changes with risks, validation and expected affected paths **before** expanding scope. If not approved, retain an incomplete or unverified candidate rather than calling the major release accepted.

Before delivering an accepted numbered major release, provide a file-by-file qualifying Rust inventory, separate non-Rust/filtered counts, the actual final diff baseline, applicable test commands and results, unresolved verification, known failures, data-loss implications and archive layout validation. With unavailable build/browser tooling label the output **unverified release candidate**, not a tested release.

## Execution-profile handoffs

Follow [agent execution profiles](../engineering/agent-execution-profiles.md). Limited-toolchain source sessions deliver numbered WIP archives, with static archive checks distinguished from native unpack acceptance. Record the actual profile, baseline, executed checks, unavailable checks and inherited unresolved gates in root `RELEASE_NOTES.md`. Toolchain-enabled receiving sessions perform applicable outstanding acceptance checks; do not silently promote a WIP or inherit temporary source-session exclusions.

## Delivery format

Provide one complete source ZIP per numbered delivery, including the canonical root RELEASE_NOTES.md. Do not attach individual Rust files, patches or separate notes unless explicitly requested.
