# Local development

Start here if you want to run a source checkout, including a restored WIP archive. Learners using an already deployed app can skip this guide. A source archive does not include every generated asset.

## Prerequisites and installation
The first Linux desktop development launch succeeded under WSL2 on 10 December 2026; production Linux packaging is not yet accepted. Follow the [Linux and WSL desktop guide](../build-deployment/linux-desktop.md) for the host-only path, native dependencies, manual CA trust and outstanding verification. Use a separate Linux filesystem checkout.


Install [Rustup](https://rustup.rs/), [Node.js](https://nodejs.org/), [cargo-make](https://github.com/sagiegurari/cargo-make), [Trunk](https://trunkrs.dev/), Git and a 7-Zip command-line extractor. The repository selects its Rust toolchain and WASM target through `rust-toolchain.toml`. Native database tasks require DuckDB v2.0.0; see the [database guide](../dictionary-data/schema/regeneration.md). On Windows and GNU Linux, `cargo make prepare-native-duckdb` prepares the pinned libraries under `target/native/<target-triple>/duckdb/` and native builds use the `DUCKDB_LIB_DIR` supplied by your environment. The general CLI does not need them.

If you restored a source ZIP, skip the clone and enter the extracted workspace root. Install `cargo-make` and Trunk as instructed by their upstream guides before running the setup commands.

```powershell
git clone https://github.com/Jozefpodlecki/zipeek.git
cd zipeek
cargo make release-cli-build
cargo make prepare-dictionary-sources
cargo make install
cargo make trust-certificates
cargo make web-dev
```

Open <https://localhost:1420>. Before first installation, provision the exact pinned CC-CEDICT and authorised private idiom source (see [dictionary sources](../dictionary-data/schema/sources.md)). Always bootstrap `cargo make release-cli-build` as the first repository command after cloning or restoring source. The aggregate preparation command includes optional Kaikki evidence; use `cargo make prepare-dictionary-sources-required` instead if only building the dictionary. The first installation prepares vendor assets, verifies the required source inputs, generates the dictionary, builds the pedagogy worker and prepares local geography and documentation assets. It requires network access and may download substantial source data. WIP dictionary coverage is incomplete; local geography and some lexical sources have unresolved redistribution rights.

The command sequence above targets Windows. On other platforms, omit `cargo make trust-certificates` and follow the manual CA trust procedure below. On Windows, `cargo make trust-certificates` explicitly installs the local development CA in the current user’s trusted roots. `web-dev` and `desktop-dev` prepare and renew the localhost certificate without modifying trust. No mkcert installation is needed. See [local HTTPS development](../build-deployment/ci.md#local-https-development) for private key storage, renewal, removal and origin isolation. Other platforms can prepare certificates with the CLI and trust the printed CA using their platform certificate store.

For optional recorded Mandarin pronunciation, run `cargo make audio-install` once after setup. This acquires and packs the two upstream MP3 collections, then installs `audio.data`, `audio-lookup.json` and the source notice under the web static assets. The first acquisition records the resolved Git revision in `target/audio-cmn/revision.txt`; subsequent runs reuse the cached revision and blobs. Without these assets, the application retains speech synthesis. See [recorded audio assets](../architecture/modules/web-assets.md#recorded-mandarin-audio) for the local-only WIP status and licence constraints.

For desktop development, install the Tauri platform prerequisites and its Cargo CLI. Use `cargo make desktop-dev` on either Windows or Linux after installing a verified dictionary. It starts the host without compiling inference engines. Build optimised services explicitly with `cargo make desktop-servers-build-release`, or use `cargo make desktop-dev-with-services` to build them before launching the debug host. Installed service downloads are not yet implemented. See [deployment and services documentation](../build-deployment/ci.md) and the [Linux guide](../build-deployment/linux-desktop.md).

When updating a checkpoint with new frontend font dependencies, refresh the npm lockfile from the repository root before the next `cargo make setup`:

```powershell
npm --prefix crates/zipeek-web install --package-lock-only --ignore-scripts
cargo make setup
```

## Normal development after setup

Run `cargo make web-dev` from the repository root for browser development. Ordinary frontend edits do not regenerate the dictionary. For database maintenance, local services, packaging and diagnostics, use the [development command reference](../build-deployment/commands.md). For build prerequisites and Windows native libraries consult [CI and deployment](../build-deployment/ci.md).

Stop the running application before regenerating or restaging its dictionary or sidecars. Preserve personal data with the [backup guide](../dictionary-data/personal/personal-data-storage.md). For source checkpoint installation see [release naming and unpack](../build-deployment/release-naming.md). For Windows sidecar access errors see [handoff and recovery](../build-deployment/handoff.md).

## Next steps

- [Architecture overview](../architecture/architecture.md) and [crate responsibility register](../architecture/crate-responsibilities.md): where code belongs.
- [Engineering standards](../engineering/coding-standards/README.md): implementation rules.
- [Testing guide](../testing-quality/acceptance/testing.md): acceptance and verification.
- [Documentation index](../README.md): learner, developer, operator and curator guides, also available in the app.

For symptom-based recovery, see [local troubleshooting](troubleshooting.md).
