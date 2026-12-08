# Native DuckDB for Tauri

The Yew dictionary service chooses its backend before any browser DuckDB module, Worker, or dictionary download is started. Browser builds use DuckDB/WASM; Tauri uses `database_open` and `database_query` via a Rust-owned IPC bridge. Shared web query methods continue to deserialize into existing typed vocabulary models.

The app registers `NativeDatabase` with `.manage()` during setup. A dedicated worker thread owns two separate DuckDB connections. The dictionary connection attaches only the native dictionary, read-write in debug and read-only in release and handles the generic dictionary-query IPC command. The personal connection attaches only the writable desktop Practice-history file and is accessible solely through the dedicated history commands. No dictionary IPC SQL can query personal tables because those tables are not attached to its connection. The worker serializes requests and never passes connection handles across threads. It uses `ZIPEEK_NATIVE_DICTIONARY` when set, a packaged resource `dictionary/hanzi.duckdb` for installers, and `binaries/dictionary/hanzi.duckdb` staged from the installed dictionary manifest while developing.

Install a verified dictionary before `cargo make desktop-build`; reuse the current installation, or explicitly regenerate/install with `cargo make db-full` when required. `desktop-sidecars` selects exactly one uncompressed dictionary from `static/hanzi.manifest.json`, verifies engine/storage compatibility, size and SHA-256, then stages it as `binaries/dictionary/hanzi.duckdb`. It does not require a compressed browser copy or regenerate the dictionary. Tauri bundles its native database bytes and the pinned DuckDB runtime DLL in `bundle.resources`; the desktop frontend must not load the browser WASM database engine.

## Scope and outstanding work

Dictionary lookup and Practice learning-history commit/read/erase now route through native IPC. The native Practice evidence file is in Tauri's application-local data directory, and duplicate session IDs are checked against existing evidence. **Other storage remains browser-based**: word sets, exclusions, backups, recognition history, and personal-data snapshots still need a native data adapter. Debug's browser OPFS compatibility probe is skipped in Tauri. Do not interpret dictionary and Practice history IPC as complete desktop storage integration. Browser and desktop data are independent; no migration or fallback is implemented. Native read-only SQL must not be exposed to untrusted web content beyond the locally bundled frontend; the guard is defense in depth, not a SQL sandbox.

## Frontend and contract separation

Application composition detects Tauri once through ServiceFactory and injects DatabaseService. Dictionary and Practice-history services use that runtime selection; a native IPC failure never selects the browser engine. Generated desktop HTML declares its platform and fails startup when Tauri IPC is missing. Browser HTML retains its existing preloads.

`zipeek-db::contracts` owns serializable `DatabaseInfo` and `HistoryRow`. `zipeek-db::PracticeOutcomeSummary` and `EvidenceError` are pure Rust and run in native tests. Native handlers and the frontend IPC adapter share these contracts. Browser evidence-validation errors adapt into the WASM transport error type. The native driver types are exposed through the existing `zipeek-db::native` facade; no dependency is added to the desktop shell.

The shared frontend still compiles Rust browser-adapter code. Its desktop asset output contains no DuckDB-WASM engine, Arrow module or database worker. This is runtime backend selection plus separate frontend assets, not a replacement of the Yew/WASM UI or completion of every browser-storage operation.

## Personal reset command

The user-approved Settings reset adds `personal_data_reset(confirmed: bool)`. It never accepts a filesystem path or deletes the dictionary. The existing serialized native worker closes its current connections before removing the known personal file and WAL. A subsequent dictionary open recreates empty personal storage through the normal path. Errors propagate as structured database failures and keep the frontend reset runner in its retry state. The frontend also clears owned WebView data in an isolated bootstrap, guarded by an exclusive application-session lock. This destructive reset boundary does not implement the remaining native Word Set, recognition or snapshot adapters. Full behavior is owned by [personal storage](../../dictionary-data/personal/personal-data-storage.md#confirmed-app-reset-2026-11-26).

## Injected dictionary capability
The application environment initializes `AppServices` once; the Yew dictionary provider passes that registry into `Database::open`. Native mode binds a cloneable `DatabaseService` directly to the `DatabaseHandle::Native` variant, ensuring that later dictionary queries use the same factory-created IPC client rather than requesting the global factory again. Hosted mode continues to use the existing DuckDB/WASM handle. Native storage debug UI also obtains its database capability through the app environment. AI and native database service methods return `ServiceError` internally; unmigrated free-function callers still convert errors to user-facing strings. The global database backend selector has been removed. Personal history and Word Set database operations dispatch through DatabaseService. Browser personal database availability is distinct from learner recording consent. Other global service adapters outside this database scope are unchanged.

## Native refactoring checkpoint

The database actor uses a bounded Tokio request queue with one-shot responses. Its client, connections, query execution, worker, reset and debug refinement contracts are separated into private modules. Generic dictionary SQL binds values using native parameters; the read-only statement guard remains defense in depth, not a security sandbox. Debug refinement writes directly to the native dictionary. The staging task may overwrite generated refinement results on a new desktop launch.

Remaining verification: Rustfmt, debug/release builds, Clippy, native and browser tests, runtime model downloads, shutdown and live refinement. HTTP transport consolidation and complete asynchronous task ownership are not finished.

## Required search extension

The native worker explicitly loads the signed, engine- and platform-matched `extensions/fts.duckdb_extension` packaged resource (or staged development resource) before attaching the dictionary and disabling external access. Automatic extension installation and loading are disabled and configuration is locked. Schema and persisted BM25 probes must pass before readiness. An installed extension binary is not stored in the dictionary file. Missing or incompatible binaries are startup failures, not deferred query failures.

Debug-only FTS maintenance is serialized by the database actor. Explicit index rebuild validates the replacement index before clearing `lexical_search_updates` in the same transaction. No automatic rebuild is performed. Transactional rebuild and packaged loading require native acceptance testing.
