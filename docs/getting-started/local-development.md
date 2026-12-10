# Local development

Start here if you want to run a source checkout, including a restored WIP archive. Learners using an already deployed app can skip this guide. A source archive does not include every generated asset.

## Prerequisites and installation
Linux desktop is not yet an accepted build target. The [Linux and WSL desktop guide](../build-deployment/linux-desktop.md) describes the new host-only development path, native library setup and outstanding verification. Use a separate Linux filesystem checkout and resolve the current lockfile before locked builds.


Install [Rustup](https://rustup.rs/), [Node.js](https://nodejs.org/), [cargo-make](https://github.com/sagiegurari/cargo-make), [Trunk](https://trunkrs.dev/), Git and a 7-Zip command-line extractor. The repository selects its Rust toolchain and WASM target through `rust-toolchain.toml`. Native database tasks require DuckDB v2.0.0; see the [database guide](../dictionary-data/schema/regeneration.md). On Windows and GNU Linux, `cargo make prepare-native-duckdb` prepares the pinned libraries under `target/native/duckdb/` and native builds use the `DUCKDB_LIB_DIR` supplied by your environment. The general CLI does not need them.

If you restored a source ZIP, skip the clone and enter the extracted workspace root. Install `cargo-make` and Trunk as instructed by their upstream guides before running the setup commands.

```powershell
git clone https://github.com/Jozefpodlecki/zipeek.git
cd zipeek
cargo make install
cargo make trust-certificates
cargo make web-dev
```

Open <https://localhost:1420>. The first installation prepares vendor assets, generates the dictionary, builds the pedagogy worker and prepares local geography and documentation assets. It requires network access and may download substantial source data. WIP dictionary coverage is incomplete; local geography and some lexical sources have unresolved redistribution rights.

The command sequence above targets Windows. On other platforms, omit `cargo make trust-certificates` and follow the manual CA trust procedure below. On Windows, `cargo make trust-certificates` explicitly installs the local development CA in the current user’s trusted roots. `web-dev` and `desktop-dev` prepare and renew the localhost certificate without modifying trust. No mkcert installation is needed. See [local HTTPS development](../build-deployment/ci.md#local-https-development) for private key storage, renewal, removal and origin isolation. Other platforms can prepare certificates with the CLI and trust the printed CA using their platform certificate store.

For optional recorded Mandarin pronunciation, run `cargo make audio-install` once after setup. This acquires and packs the two upstream MP3 collections, then installs `audio.data`, `audio-lookup.json` and the source notice under the web static assets. The first acquisition records the resolved Git revision in `target/audio-cmn/revision.txt`; subsequent runs reuse the cached revision and blobs. Without these assets, the application retains speech synthesis. See [recorded audio assets](../architecture/modules/web-assets.md#recorded-mandarin-audio) for the local-only WIP status and licence constraints.

For desktop development, install the Tauri platform prerequisites and its Cargo CLI. On Linux, use `cargo make desktop-dev-linux-host` first if local CUDA services are not built; complete the shell and asset preparation in the Linux guide. Build and stage the native sidecars with `cargo make desktop-sidecars-rebuild`, then run `cargo make desktop-dev`. The development task stages prebuilt sidecars; it does not implicitly rebuild them. See the [deployment and services documentation](../build-deployment/ci.md) for platform-specific details.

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
- [Engineering standards](../engineering/coding-standards.md): implementation rules.
- [Testing guide](../testing-quality/acceptance/testing.md): acceptance and verification.
- [Documentation index](../README.md): learner, developer, operator and curator guides, also available in the app.
