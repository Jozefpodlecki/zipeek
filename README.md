# Zipeek

[![Rust + Yew](https://img.shields.io/badge/Rust-Yew-17736b?logo=rust&logoColor=white)](crates/zipeek-web/Cargo.toml)
[![WebAssembly](https://img.shields.io/badge/target-WebAssembly-654ff0?logo=webassembly&logoColor=white)](crates/zipeek-web/Cargo.toml)
[![Trunk](https://img.shields.io/badge/build-Trunk-146e61)](crates/zipeek-web/Trunk.toml)
[![Deployment](https://github.com/Jozefpodlecki/zipeek/actions/workflows/deploy.yml/badge.svg)](https://github.com/Jozefpodlecki/zipeek/actions/workflows/deploy.yml)

A Mandarin Chinese dictionary and learning application for the browser and desktop. Built with Rust, Yew, WebAssembly, Tailwind CSS, DuckDB and Tauri.

[Documentation](docs/README.md) · [Architecture](docs/architecture/architecture.md) · [CI](https://github.com/Jozefpodlecki/zipeek/actions/workflows/ci.yml)

## Features

- Search Chinese vocabulary by Hanzi, pinyin and English meanings.
- Organize vocabulary into personal word sets and practise with interactive exercises.
- Explore Pinyin lessons, grammar, writing and vocabulary games.
- Use optional local AI, speech and image services.

The dictionary is read-only in browser and release builds. Debug Tauri opens the native dictionary directly in read-write mode for development refinement. Personal learning data is managed separately.

## Getting started

Install [Rustup](https://rustup.rs/), [Node.js](https://nodejs.org/), [cargo-make](https://github.com/sagiegurari/cargo-make), [Trunk](https://trunkrs.dev/), Git and a 7-Zip command-line extractor. The repository selects its Rust toolchain and WASM target through `rust-toolchain.toml`. Native database tasks require DuckDB v2.0.0; see the [database guide](docs/dictionary-data/schema/regeneration.md). On Windows, `cargo make prepare-native-duckdb` prepares the pinned libraries under `target/native/duckdb/` and native builds use the `DUCKDB_LIB_DIR` supplied by your environment. The general CLI does not need them.

```powershell
git clone https://github.com/Jozefpodlecki/zipeek.git
cd zipeek
cargo make install
cargo make trust-certificates
cargo make web-dev
```

Open <https://localhost:1420>. The first installation prepares vendor assets, generates the dictionary, builds the pedagogy worker and prepares local geography and documentation assets. It requires network access and may download substantial source data. WIP dictionary coverage is incomplete; local geography and some lexical sources have unresolved redistribution rights.

On Windows, `cargo make trust-certificates` explicitly installs the local development CA in the current user’s trusted roots. `web-dev` and `desktop-dev` prepare and renew the localhost certificate without modifying trust. No mkcert installation is needed. See [local HTTPS development](docs/build-deployment/ci.md#local-https-development) for private key storage, renewal, removal and origin isolation. Other platforms can prepare certificates with the CLI and trust the printed CA using their platform certificate store.

For optional recorded Mandarin pronunciation, run `cargo make audio-install` once after setup. This acquires and packs the two upstream MP3 collections, then installs `audio.data`, `audio-lookup.json` and the source notice under the web static assets. The first acquisition records the resolved Git revision in `target/audio-cmn/revision.txt`; subsequent runs reuse the cached revision and blobs. Without these assets, the application retains speech synthesis. See [recorded audio assets](docs/architecture/modules/web-assets.md#recorded-mandarin-audio) for the local-only WIP status and licence constraints.

For desktop development, after the initial setup and installation, run `cargo make desktop-dev`. See the [deployment and services documentation](docs/build-deployment/ci.md) for platform-specific details.

When updating a checkpoint with new frontend font dependencies, refresh the npm lockfile from the repository root before the next `cargo make setup`:

```powershell
npm --prefix crates/zipeek-web install --package-lock-only --ignore-scripts
cargo make setup
```

## Development commands

| Command | Purpose |
| --- | --- |
| `cargo make web-dev` | Prepare the localhost TLS certificate, generate the browser entry and run Trunk over HTTPS. |
| `cargo make prepare-certificates` | Generate or reuse development certificates without changing trust. |
| `cargo make trust-certificates` | Explicitly trust the local CA for the current Windows user. |
| `cargo make remove-certificate-trust` | Remove the exact local CA from the current Windows user’s trusted roots. |
| `cargo make desktop-dev` | Run the Tauri desktop development workflow. |
| `cargo make web-frontend` | Render `index.web.html` from the template and installed dictionary manifest. |
| `cargo make db-compile` | Validate curated data and compile or reuse the canonical WIP Protobuf. |
| `cargo make db-full` | Compile, generate, compress and install the dictionary. |
| `cargo make audio-install` | Fetch, pack and install optional recorded Mandarin audio. |
| `cargo make audio-build` | Acquire missing recordings and build the indexed archive. |
| `cargo make docs` | Generate the documentation index. |
| `cargo make pedagogy-worker` | Build the standalone WASM pedagogy worker. |
| `cargo make verify-assets` | Validate prepared web vendor assets. |
| `cargo make e2e-full` | Run the managed browser integration suites. |
| `cargo make pack` | Package source files for handoff. |

`db-full`, `db-generate`, `db-check` and the initial installation automatically invoke `db-compile`. The compiler validates current authored data on every invocation and reuses byte-identical output; changed output replaces the old artifact through a synchronized temporary sibling. Normal frontend development does not regenerate the dictionary.

For a clean development dictionary, stop the app and run `cargo make db-full`, then `cargo make desktop-dev`. Generated dictionary and refinement results are disposable; there is no separate operational copy. A full desktop launch can restage the native dictionary from the generated bundle.

## Project structure

| Package | Responsibility |
| --- | --- |
| `zipeek-web` | Yew web application |
| `zipeek-games` | Standalone game feature components, engines and catalogues |
| `zipeek-app` | Tauri desktop host |
| `zipeek-db` | Dictionary query and transport layer |
| `zipeek-db-gen` | Native DuckDB generation |
| `zipeek-data-compiler` | Curated lexical JSONL to Protobuf |
| `zipeek-pedagogy` / `zipeek-pedagogy-worker` | Learning logic and isolated WASM worker |
| `zipeek-cli` | Build, data and packaging workflows |
| `zipeek-e2e` | Browser integration tests |

See the [architecture guide](docs/architecture/architecture.md) for the complete workspace map.

## Testing

```powershell
cargo fmt --all -- --check
cargo test
cargo check --target wasm32-unknown-unknown -p zipeek-web
cargo make e2e-full
```

Chrome is the default browser for E2E. For prerequisites, optional live-service tests and test evidence, see the [testing guide](docs/testing-quality/acceptance/testing.md) and [E2E architecture](docs/testing-quality/e2e/e2e-architecture.md).

## License

Zipeek application code is licensed under [PolyForm Noncommercial 1.0.0](LICENSE). Commercial use outside its permissions requires a separate agreement; see [commercial licensing](COMMERCIAL-LICENSING.md). Previously distributed MIT-licensed versions retain their original grants. Third-party data, fonts and artwork retain their own licenses and attribution obligations; see [Credits](docs/CREDITS.md) and [source provenance](docs/dictionary-data/schema/sources.md).
