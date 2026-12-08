# R816 WIP - FTS readiness and theme-aware feedback

Archive: `zipeek-R816-WIP-fts-readiness-feedback-20261208-174710.zip`

Base: `zipeek-R816-WIP-themed-window-chrome-20261208-172923.zip`

- Native dictionary initialization explicitly loads the version-matched signed FTS resource before attaching the dictionary and restricting external access. Automatic extension installation and loading are disabled; configuration is locked. Schema and BM25 probes gate readiness. Browser readiness also probes BM25.
- Windows native preparation stages FTS alongside the existing pinned DuckDB engine; Tauri packages the resource. No runtime download or user-home extension cache dependency. Non-Windows builds need a compatible resource supplied explicitly.
- Structured database startup failures cross the Tauri boundary; shared feedback uses semantic theme tokens, expandable details and retry controls. Write Hanzi preserves its selected exercise and retries the failed search. Operational error colors migrated across affected screens; full conversion of legacy raw messages remains outstanding.
- Debug DuckDB diagnostics expose extension state, security settings and stale-entry counts. Explicit confirmed rebuild runs on the database actor in a transaction; dirty markers clear only after successful index validation. No automatic rebuild or dictionary replacement.
- Regression test covers packaged FTS on reopening, disabled external access and explicit index rebuild. Test authored but not executed.

Verification: static source and configuration checks, archive inventory/CRC and UTF-8 names only. Rust toolchain unavailable; compilation, Rustfmt, actual extension acquisition and loading, transactional rebuild, browser E2E, offline native startup and desktop acceptance remain unverified. No dependency pins or database data changed. Existing desktop staging can replace the staged dictionary; use ZIPEEK_NATIVE_DICTIONARY pointing to your existing operational file outside the staging directory when preserving development refinements.

Local: `cargo make prepare-native-duckdb`, `cargo fmt --all`, `cargo check -p zipeek-app`, `cargo check -p zipeek-web --target wasm32-unknown-unknown`, `cargo test -p zipeek-app packaged_fts_works_after_dictionary_reopen_with_external_access_disabled -- --ignored --nocapture`, `cargo make desktop-dev`. Run the integration test offline after preparation. Verify English search, failed startup without FTS, both themes, and explicit index maintenance.
