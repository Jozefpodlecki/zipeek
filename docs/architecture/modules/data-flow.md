# Application data flow and ownership

Zipeek has two distinct durable data authorities: an installed read-only dictionary and learner-owned personal storage. Browser storage additionally carries preferences and transient recoverable sessions. Provider responses are neither dictionary truth nor accepted learning evidence merely because generation succeeded.

## Dictionary preparation and query

1. Pinned lexical sources and manually curated JSONL feed `zipeek-data-compiler`. The validated Protobuf representation belongs to `zipeek-data-protocol`.
2. `zipeek-db-gen` builds normalized DuckDB and generated distribution metadata/assets. Generation and installation are explicit tasks, not automatic Trunk build steps. The physical dictionary schema version remains 1 in development.
3. Browser runtime opens verified installed assets with DuckDB-WASM; desktop routes typed operations to the native read-only dictionary adapter. Debug refinement is an explicit exception, not a general write API.
4. `zipeek-db` owns typed query plans/SQL; `zipeek-services::database` dispatches to the selected runtime. Application/use-case contracts and Web consumers receive typed results, not arbitrary SQL. Loading and failed readiness are distinct from a mounted page.

See [compiler](data-compiler.md), [database schema](../../dictionary-data/schema/db.md), [browser DB](browser-db.md), [native database](tauri-native-database.md) and [regeneration](../../dictionary-data/schema/regeneration.md).

## Practice and personal data

The setup controller validates catalogue identity, selected material, capabilities and settings. Application owns the portable session workflow and persistence decisions; Exercises owns preparation and grading. Web composes the renderer and per-step resource lifecycle. A resumable UUID snapshot is stored separately from durable history. Optional history recording, assistance-aware learning evidence and consent are distinct. Successful completion must follow the owning commit/readback and cleanup order; Web Locks do not make multiple browser stores transactional.

Word Sets, Sentence Bank, material ownership and learning history use the personal repository capability. Browser OPFS/DuckDB and desktop native repositories use shared typed database contracts; operation-scoped acquisition, transaction validation and cleanup remain platform responsibilities. Preferences and exclusions have their own browser keys and backup boundaries.

See [Practice session storage](practice-session-storage.md), [application services](application-services.md), [personal repository lifecycle](../../dictionary-data/schema/personal-repository-lifecycle.md) and [personal data](../../dictionary-data/personal/personal-data-storage.md).

## External services and assets

Web composes services and provider preferences; Browser owns platform handles, cancellation and cleanup. AI Protocol declares output constraints, AI Client transports requests, AI Server owns local inference; validated results return through application admission before being persisted or shown. Speech and image availability are distinct capabilities. Stale responses are fenced by owning workflow and identity; a dropped future does not guarantee provider cancellation.

Static page, Trunk and the source asset root `crates/zipeek-web/static/` serve local root and hosted `/zipeek/`. Generated Docs and dictionary assets follow independent installation tasks. Never place private learner records or provider secrets in public assets.

See [AI client](ai-client.md), [AI server](ai-server.md), [browser speech](browser-speech.md), [web assets](web-assets.md) and [capability ownership](../crate-responsibilities.md). Runtime acceptance must cover both bases and the configured desktop runtime; this is a source-level ownership description.
