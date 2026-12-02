# Dictionary regeneration

Run from the repository root after installing the project prerequisites and native DuckDB library. The first acquisition of missing stroke and decomposition source objects may need Git and network access. Preserve pinned source caches for offline reuse.

## Compile curated data

```powershell
cargo run --release -p zipeek-data-compiler -- validate
cargo run --release -p zipeek-data-compiler -- audit
cargo run --release -p zipeek-data-compiler -- compile target/dictionary-wip.pb --wip
```

Choose a new output path if the file already exists. WIP compilation allows incomplete editorial coverage and is not permission to redistribute unlicensed sources.

## Generate and install

```powershell
cargo run --release -p zipeek-cli -- db-gen generate --dictionary target/dictionary-wip.pb --output target/dictionary-bundle
```

Choose a new bundle directory. The generator acquires missing Hanzi Writer objects automatically and validates checksums while importing. `cargo make prepare-decompositions` explicitly acquires the pinned decomposition corpus if required. The `db-generate` Makefile task prepares the decomposition source and uses the default compiled dictionary path.

For the standard Makefile workflow, once `target/dictionary-wip.pb` is available:

```powershell
cargo make db-generate
cargo make db-compress
cargo make db-install
cargo make db-browse-check
```

Do not manually edit the generated DuckDB file. A successful generation verifies the artifact, not all browser queries. Test Browse and Practice with the installed artifact at both root and `/zipeek/` routes.
