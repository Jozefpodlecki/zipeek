# Dictionary regeneration

Run from the repository root after installing the project prerequisites; the native preparation task acquires the pinned Windows or GNU Linux libraries. The first acquisition of missing stroke and decomposition source objects may need Git and network access. Preserve pinned source caches for offline reuse.

The pinned `duckdb-neo` dependency disables default build-time features; native libraries must be supplied explicitly. Windows and GNU Linux preparation is owned by the independent CLI. Native builds must use the matching library through `DUCKDB_LIB_DIR`; see [Linux desktop](../../build-deployment/linux-desktop.md) for Linux shell setup. On other native platforms provide the pinned library and configure the runtime loader. The generator child receives the prepared DLL/shared-library directory in its platform loader environment.

## Compile curated data

```powershell
cargo run --release -p zipeek-data-compiler -- validate
cargo run --release -p zipeek-data-compiler -- audit
cargo run --release -p zipeek-data-compiler -- compile target/dictionary-wip.pb --wip
```

Compilation validates current inputs and compares canonical encoded bytes with existing output. Identical bytes are reused without rewriting the file. Changed output is decoded and validated, then replaces the existing Protobuf artifact only after the new bytes have been written and synchronized to a temporary sibling file. WIP compilation allows incomplete editorial coverage and is not permission to redistribute unlicensed sources.

## Generate and install

The lexical importer streams bounded batches of up to 2,048 rows, reusing a prepared statement for full batches and preparing a separate statement for a final partial batch. Authored identities, raw source records and resolutions use the same writer; raw records precede their dependent resolutions. The enclosing lexical transaction remains atomic. Progress logs identify the table, known expected row counts, cumulative inserted rows (approximately every 10,000 rows or five seconds at a completed batch boundary), elapsed time and throughput. DEBUG adds preparation and batch timings. Counts before commit describe uncommitted work, not a published dictionary. Lexical projections, world sources, reverse membership, material fingerprints, artifact table copies, transaction commits and full-text index construction have explicit phase logs. A single long SQL operation may still be silent until it completes.

```powershell
cargo make prepare-native-duckdb
$env:DUCKDB_LIB_DIR = Join-Path $PWD "target/native/duckdb"
$env:PATH = "$env:DUCKDB_LIB_DIR;$env:PATH"
cargo run --release -p zipeek-db-gen -- generate --dictionary target/dictionary-wip.pb --output target/dictionary-bundle
```

Choose a new bundle directory. The generator acquires missing Hanzi Writer objects automatically and validates checksums while importing. `cargo make prepare-decompositions` explicitly acquires the pinned decomposition corpus if required. The `db-generate` Makefile task prepares the decomposition source and uses the default compiled dictionary path.

For the complete standard Makefile workflow:

```powershell
cargo make db-full
cargo make db-browse-check
```

`db-generate` and `db-check` depend on `db-compile`; the initial `install` task also reaches it through `db-generate`. No manual Protobuf prerequisite is necessary. Compilation always validates and encodes the current authored inputs before checking byte equality; it does not skip validation based on timestamps. A failed compilation prevents generation. A failed generation does not install a new bundle.

The current retrieval read model adds generated `word_summaries` and `word_english_glosses` tables in place under the fixed development schema version 1. Regeneration and installation are required before running the new host/frontend; an artifact with a different version or without these tables fails validation. Generation checks their exact derived contents and preserves the canonical lexical identity ledger. No personal storage migration or reset is needed.

The separate stages remain available:

```powershell
cargo make db-generate
cargo make db-compress
cargo make db-install
cargo make db-browse-check
```

Do not manually edit the generated DuckDB file. A successful generation verifies the artifact, not all browser queries. Test Browse and Practice with the installed artifact at both root and `/zipeek/` routes.

## Browser entry point

`db-install` publishes the verified dictionary bundle and renders `crates/zipeek-web/index.web.html` in the same installation transaction. The canonical `index.html` retains its empty dictionary preload placeholder. `cargo make web-frontend` regenerates the browser entry using the installed `static/hanzi.manifest.json` and verifies the referenced artifacts. The desktop entry omits both dictionary preload links.

If generation and compression succeeded but installation failed, fix the cause and rerun `cargo make db-install`; generation need not be repeated. The reported entry count is the number imported from the compiled Protobuf, not the number currently in JSONL. `cargo make db-full` automatically compiles the current editorial inputs.
