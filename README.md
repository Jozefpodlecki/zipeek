# Zipeek

[![Rust + Yew](https://img.shields.io/badge/Rust-Yew-17736b?logo=rust&logoColor=white)](crates/zipeek-web/Cargo.toml)
[![WebAssembly](https://img.shields.io/badge/target-WebAssembly-654ff0?logo=webassembly&logoColor=white)](crates/zipeek-web/Cargo.toml)
[![Trunk](https://img.shields.io/badge/build-Trunk-146e61)](crates/zipeek-web/Trunk.toml)
[![Deployment](https://github.com/Jozefpodlecki/zipeek/actions/workflows/deploy-gh.yml/badge.svg)](https://github.com/Jozefpodlecki/zipeek/actions/workflows/deploy-gh.yml)

A Mandarin Chinese dictionary and learning application for the browser and desktop, built with Rust, Yew, WebAssembly, DuckDB and Tauri.

## What you can do

- Find Chinese words using Hanzi, Pinyin or English meanings and hear pronunciation.
- Organise personal vocabulary, build Practice sessions and play learning games.
- Explore courses, grammar and handwriting; optionally connect local AI, speech and image services.

The packaged dictionary is read-only in normal browser and release builds. Personal learning data is stored separately. Dictionary coverage and some features are still in development.

## Get started

**Using Zipeek?** Follow the [learner guide](docs/getting-started/README.md). Open **Docs** in the application to browse or search the same documentation.

**Running from source?** Follow the [local development guide](docs/getting-started/local-development.md) to install the prerequisites, prepare local assets and start the browser or desktop app. The guide includes Windows HTTPS and sidecar setup. The browser development URL is `https://localhost:1420`.

```powershell
git clone https://github.com/Jozefpodlecki/zipeek.git
cd zipeek
```

## Project documentation

[Documentation index](docs/README.md) · [Development commands](docs/build-deployment/commands.md) · [Architecture and crate ownership](docs/architecture/crate-responsibilities.md) · [Engineering standards](docs/engineering/coding-standards/README.md) · [Testing](docs/testing-quality/acceptance/testing.md)

For automated contributors, begin with [AGENTS.md](AGENTS.md). See [current state](docs/project-management/current.md) for outstanding work and root [RELEASE_NOTES.md](RELEASE_NOTES.md) for the current source checkpoint.

## License

Zipeek application code is licensed under [PolyForm Noncommercial 1.0.0](LICENSE). Commercial use outside its permissions requires a separate agreement; see [commercial licensing](COMMERCIAL-LICENSING.md). Previously distributed MIT-licensed versions retain their original grants. Third-party data, fonts and artwork retain their own licenses and attribution obligations; see [Credits](docs/CREDITS.md) and [source provenance](docs/dictionary-data/schema/sources.md).
