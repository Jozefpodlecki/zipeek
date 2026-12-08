# Dictionary database

The canonical lexical dataset is compiled from authored JSONL to Protobuf. The clean baseline permits no authored entries and starts entry and sense allocation at 1. `zipeek-db-gen` reconciles canonical entries with deterministic CC-CEDICT ingestion into the same lexical tables. Authored definitions take precedence. Imported entries remain pending review, and absent optional categories or grammar links do not prevent dictionary availability. Character geometry, Unicode, decomposition, categories, grammar and courses retain their pinned import paths.

`lexical_raw_records` retains the exact dictionary record text, physical file line, logical record ordinal, snapshot and SHA-256. `lexical_source_resolutions` records imported, merged, variant, abbreviation, ambiguous, invalid or unresolved outcomes. Source references connect derived entries, forms and senses to snapshot ordinals. Original source records are never mutation targets.

`data/lexical-identities.json` in the generator owns persistent automatic entry and sense allocation. Its exclusive OS lock prevents simultaneous cooperating generators. Keep this ledger with source backups; deleting it after learning or refinement starts can reassign identities. Removed keys remain reserved. Canonical high-water marks and retired IDs are checked for collisions. Dictionary rebuilds reuse existing identity keys.

Phase 1 generation and read-only artifact verification passed with 121,433 entries, 194,356 senses and 125,568 raw records. That generation check does not establish the correctness of subsequent operational mutation and background refinement work.

The source archive does not establish the contents of the locally installed database. Regenerate after editorial changes and inspect the generated manifest. The database generator validates the in-memory and published logical snapshots and reopens the artifact read-only before accepting it.

## Native development refinement (R816 WIP)

Debug Tauri builds manage an idle native refinement service. The Dictionary refinement diagnostics tab starts and stops processing, reports queue and provider status, prioritizes an entry by ID, and reads persisted history. Release command registration and provider services exclude the development worker. Interactive native completion requests can preempt background research. The scheduler uses the existing native database actor and a dedicated current-thread Tokio runtime for non-Send tool futures; no additional writable database connection is opened.

The debug database opens a writable operational copy by default when the baseline passes schema validation. Set `ZIPEEK_REFINEMENT_ENABLED=0` to disable the writable refinement path. Existing incompatible copies are preserved. The baseline, canonical dataset and identity ledger are not mutation targets. Rebuild and install a compatible dictionary with `cargo make db-full` before starting the desktop application. Landing and onboarding progression require a validated dictionary session; failed initialization or schema validation displays recovery information.

One job is processed at a time. Each existing-entry job retrieves attached immutable source records, attempts local Kaikki prefetch, and exposes registered dictionary and supplementary-source research tools to the configured model. Baidu is disabled by default and remains permission-controlled. Proposals are restricted to existing entry and sense identities, revision checked and committed atomically. Unresolved source-only records and proposals requiring new senses are not resolved by this contract. Stop and preemption requeue interrupted claims; restart recovers abandoned claims. Successful mutation attribution includes supplementary source metadata. No externally sourced prose should be copied into the dictionary. Runtime compilation and end-to-end validation remain outstanding for this checkpoint.

## References

- [Physical schema](schema.md)
- [Lexical protocol](lexical-protocol.md)
- [Editorial workflow](../editorial-workflow.md)
- [Source provenance](sources.md)
- [Regeneration and installation](regeneration.md)
- [Browser runtime](runtime.md)
- [Queries](queries.md)
