# Dictionary database

The canonical lexical dataset is compiled from authored JSONL to Protobuf. The clean baseline permits no authored entries and starts entry and sense allocation at 1. `zipeek-db-gen` reconciles canonical entries with deterministic CC-CEDICT ingestion into the same lexical tables. Authored definitions take precedence. Imported entries remain pending review, and absent optional categories or grammar links do not prevent dictionary availability. Character geometry, Unicode, decomposition, categories and grammar retain their pinned import paths. Courses material and world sources follow the [unified world contract](../../learning-practice/courses/unified-world.md).

`lexical_raw_records` retains the exact dictionary record text, physical file line, logical record ordinal, snapshot and SHA-256. `lexical_source_resolutions` records imported, merged, variant, abbreviation, ambiguous, invalid or unresolved outcomes. Source references connect derived entries, forms and senses to snapshot ordinals. Original source records are never mutation targets.

`data/lexical-identities.json` in the generator owns persistent automatic entry and sense allocation. Its exclusive OS lock prevents simultaneous cooperating generators. Keep this ledger with source backups; deleting it after learning or refinement starts can reassign identities. Removed keys remain reserved. Canonical high-water marks and retired IDs are checked for collisions. Dictionary rebuilds reuse existing identity keys.

Phase 1 generation and read-only artifact verification passed with 121,433 entries, 194,356 senses and 125,568 raw records. That generation check does not establish the correctness of subsequent operational mutation and background refinement work.

The source archive does not establish the contents of the locally installed database. Regenerate after editorial changes and inspect the generated manifest. The database generator validates the in-memory and published logical snapshots and reopens the artifact read-only before accepting it.

## Native development refinement (R816 WIP)

Debug Tauri builds manage an idle native refinement service. The Dictionary refinement diagnostics tab starts and stops processing, reports queue and provider status, prioritizes an entry by ID, and reads bounded persisted queue, history and error pages. Event retention guards unsigned ID subtraction below the 10,000-ID cutoff. Release command registration and provider services exclude the development worker. Interactive native completion requests can preempt background research. The scheduler uses the existing native database actor and a dedicated current-thread Tokio runtime for non-Send tool futures; no additional writable database connection is opened.

Debug Tauri opens the native dictionary directly in read-write mode; release and browser access remain read-only. Generated dictionaries and refinement results are disposable during development. No operational copy, fingerprint or backup is maintained. Stop desktop development before running `cargo make db-full`, then restart with `cargo make desktop-dev`. Landing and onboarding require a validated dictionary session.

One job is processed at a time. Each existing-entry job retrieves attached immutable source records, attempts local Kaikki prefetch, and exposes registered dictionary and supplementary-source research tools to the configured model. Baidu remote lookup defaults enabled, with optional local caching controlled separately through persisted desktop settings. Provider rights remain a separate concern. Proposals are restricted to existing entry and sense identities, revision checked and committed atomically. Unresolved source-only records and proposals requiring new senses are not resolved by this contract. Source-only jobs are seeded as blocked, excluded from claim and retry admission, and do not consume attempts. Initialization reclassifies previously pending, running, retry-scheduled or deferred source-only jobs as blocked, retaining attempt history. Blocked jobs remain visible in diagnostics pending a future source-reconciliation or entry-creation contract. Existing-entry deferrals remain unchanged. No table layout change is required. Stop and preemption requeue interrupted claims; restart recovers abandoned claims. Successful mutation attribution includes supplementary source metadata. No externally sourced prose should be copied into the dictionary. Runtime compilation and end-to-end validation remain outstanding for this checkpoint.

## References

- [Physical schema](schema.md)
- [Lexical protocol](lexical-protocol.md)
- [Editorial workflow](../editorial-workflow.md)
- [Source provenance](sources.md)
- [Regeneration and installation](regeneration.md)
- [Browser runtime](runtime.md)
- [Queries](queries.md)

## Native query resources and performance

Native application DuckDB connections configure their own temporary spill directories before attaching databases. The default is `<system temp>/zipeek/duckdb/<pid>-<connection sequence>`. `ZIPEEK_DUCKDB_TEMP_DIR` overrides the absolute root; `ZIPEEK_DUCKDB_SPILL_MIB` defaults to 4096 MiB per connection (zero disables spill); `ZIPEEK_DUCKDB_MEMORY_MIB` optionally overrides the memory budget per connection. With no memory override, DuckDB retains its engine default. These are application runtime controls, not generator or browser settings. Exceeding the spill budget may fail an expensive query; it is not a query optimiser.

Native dictionary JSON queries and personal learning reads/writes emit warnings above 500 ms with an operation label, SQL fingerprint, elapsed time and result row count where available. Set `ZIPEEK_DUCKDB_QUERY_TRACE=1` to log query starts. SQL text and bound personal values are not printed. Detailed execution plans, operator cardinalities, and peak-memory/disk profiling are still outstanding.

Hanzi and Pinyin substring filters use uncorrelated membership subqueries. HSK filtering uses the selected indexed level column directly. Pure-Hanzi Write Hanzi queries use the Hanzi search path, avoiding irrelevant English full-text scoring; mixed and English searches retain their existing modes. Runtime effects remain unbenchmarked.
