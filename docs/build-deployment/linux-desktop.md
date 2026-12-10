# Linux and WSL desktop development

Status: source-level porting candidate, **not an accepted Linux target**. The hosted browser application and portable Rust crates are distinct from a complete installed Linux Tauri application. Begin with x86_64 GNU Linux on a declared Ubuntu or Debian baseline, including WSL2 with WSLg for development. A successful WSL launch does not establish native Linux distribution acceptance. See [managed services](../architecture/modules/tauri-managed-services.md) and [local development](../getting-started/local-development.md).

## Current implementation

The desktop host's native AI server and image server dependency edges now disable their default local-inference features. Native model discovery and image protocol types remain available. The existing standalone AI, image and speech service build defaults are unchanged and still require their inference toolchains. The explicit host-only development path avoids requesting those binaries from Tauri; it does not disable external providers or implement CPU image generation.

The native CLI prepares DuckDB v2.0.0 and signed FTS on Windows and GNU Linux. Its platform selector maps x86_64 and aarch64 to matching glibc release and extension names; musl and other unsupported Linux configurations fail explicitly. Preparation uses the existing bounded download, regular-file validation, recorded SHA-256 fingerprints and cache reuse. A recorded digest establishes cache integrity, not an independent publisher signature; DuckDB verifies the extension signature when loading it. The library and FTS artifact must match the target engine and architecture. The database generator gets the platform loader directory on its child environment. Native schema and personal database contracts are unchanged.

The common Tauri configuration retains shared application metadata, frontend URL, dictionary/FTS resources and normal sidecar basenames. Windows adds its existing `.exe` hooks, DLL and NSIS target; Linux adds native hooks, `libduckdb.so` and candidate deb/AppImage targets. The app build script adds a relative Linux runpath for the expected private installed library directory, and a debug runpath for the prepared source-tree library. Verify the actual ELF loader and bundle layout before release. Unix sidecar staging preserves executable permissions, including unchanged-byte copies. Linux cargo-make overrides select the prebuilt CLI without `.exe` for desktop staging and source pack/unpack. The developer-specific Windows GGUF path is no longer injected by `desktop-dev`; existing Settings/model discovery and explicit environment overrides remain authoritative.

## First WSL development run

Use a Linux-native checkout, for example under `~/src/zipeek`, rather than sharing Windows' checkout, `target/`, node_modules or generated native libraries under `/mnt/c`. Windows and Linux executables and FTS libraries are not interchangeable. Keep backups of any personal database and curated/refined dictionary outside the source staging directory. Extract the source archive into the Linux workspace; it does not contain installed generated assets.

On an Ubuntu/Debian WSL distribution, Tauri's [Linux prerequisites](https://v2.tauri.app/start/prerequisites/) include the WebKitGTK 4.1 development package, C/C++ tools and TLS/desktop libraries. Example setup (adjust package names for the distribution):

```bash
sudo apt update
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev \
  libssl-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev \
  curl wget file git unzip ca-certificates
sudo apt install p7zip-full fonts-noto-cjk xdg-utils
```

Install Linux Rustup, the repository-selected toolchain/wasm32 target, cargo-make, Trunk, the Tauri v2 Cargo CLI and a compatible Node.js/npm installation (CI uses Node 22). Install any additional native build tools required by actual dependency diagnostics. Use Linux versions of these executables rather than Windows tools forwarded through WSL. WSLg or an appropriate native Linux display session is required for the Tauri window; file dialogs may require a working user DBus/desktop portal. CUDA is not a prerequisite of the intended host-only profile. eSpeak NG is optional for speech services; it is not required for the first host launch.

The R818 WIP lockfile does not yet include the approved exact process-wrap 11.1.0 dependency. Before running the locked Makefile tasks, resolve it with Cargo on the toolchain-enabled checkout (e.g. `cargo check -p zipeek-cli` without `--locked`), review the lockfile diff and retain all unrelated pins. Stop if resolution fails; do not downgrade the requested dependency or regenerate every dependency version to bypass the failure.

From the Linux workspace root:

```bash
cargo make prepare-native-duckdb
export DUCKDB_LIB_DIR="$PWD/target/native/duckdb"
export LD_LIBRARY_PATH="$DUCKDB_LIB_DIR${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

The preparation task owns `target/native/duckdb`; use that absolute directory in the current shell for linking and runtime. The generated dictionary subprocess also configures its own loader environment. Do not replace the pinned engine with an arbitrary distro package.

If the verified dictionary installation and required generated assets are absent, run `cargo make install` from the root with the above environment. It explicitly generates and installs the current dictionary, geography, vendor, worker and Docs assets; this can require substantial network, storage and processing time. Do not regenerate a refined operational dictionary merely to change platforms. Where reusing a verified existing dictionary, follow [dictionary regeneration and installation](../dictionary-data/schema/regeneration.md) and prepare the missing assets without replacing it. The desktop staging task requires a valid manifest and its uncompressed native database file.

Prepare the development certificate with `cargo make prepare-certificates`. Trust only the printed local CA using the Linux distribution/WebKit trust procedure; never install its private key into a trust store or disable TLS validation. See [local HTTPS development](ci.md#local-https-development).

```bash
cargo check --locked -p zipeek-native --no-default-features --features downloads,image,sidecars
cargo make desktop-dev-linux-host
```

The new task prepares native resources, worker/Docs assets and the frontend, then invokes `cargo tauri dev --config tauri.linux-host-only.conf.json` inside `crates/zipeek-app`. The explicit override has an empty external binary list and disables bundling; it is a development profile, not a new distributable product. `desktop-resources-linux` calls the existing CLI's `desktop-sidecars --resources-only` mode. It checks the FTS provenance, stages the verified dictionary and shared library, and does not inspect or compile the inference executables. Ordinary host commands without the override retain the normal full sidecar resource contract. Managed service controls and configured external provider access remain available; missing managed executables produce the existing errors. An already built executable near the host can still be launched by the normal registry.

## Remaining porting work

| Priority | Owner | Outstanding work |
| --- | --- | --- |
| P0 | Cargo / native host | Resolve process-wrap lockfile; compile CLI, native library and Tauri host with the host-only override. Inspect the resolved feature graph for unwanted CUDA closure. A full workspace build still includes standalone CUDA inference packages. |
| P0 | Native resource preparation | Verify actual pinned GNU Linux archive contents, headers, linking, FTS signatures and dictionary/personal database readiness. Confirm no incorrect shared-library/extension reuse across platforms. |
| P0 | Desktop build | Verify Tauri config merging, resource staging, Linux GUI launch and installed library loading. Confirm the expected `usr/lib/zipeek` layout and ELF runpath for candidate deb/AppImage bundles. No Linux package or updater artifact is yet accepted. |
| P1 | AI/image/speech servers | Separate CPU/GPU build profiles where implemented, provision GPU/toolkit/driver for CUDA-backed services, and verify model inference. SDXL currently creates a CUDA device; a CPU host is not a CPU SDXL backend. For speech, resolve eSpeak executable and data paths via `ZIPEEK_ESPEAK_BIN` / `ZIPEEK_ESPEAK_DATA` or packaged resources; PATH alone is insufficient for the current implementation. |
| P1 | Native service registry | Verify Windows Job Object regression, Unix group stop and Linux direct-child parent-death behaviour including dedicated lifetime threads. Guaranteed descendant cleanup after host SIGKILL needs further supervision design if required. External listeners remain unowned. |
| P1 | CI and WebView | Add Linux host build and basic existing smoke jobs after the build path is accepted. Test the native WebKitGTK UI, storage and media; Chrome smoke alone cannot validate it. |
| P2 | Distribution | Verify installed resources, executable modes, desktop portals, icons, dependencies, model acquisition and a signed updater/package-manager strategy. Keep checkpoint-before-update and owned-service shutdown. |

## Full service development

After the relevant inference tools and model assets are provisioned, use `cargo make desktop-sidecars-rebuild` followed by `cargo make desktop-dev`. The normal task expects all three sidecars. The existing absolute executable overrides (`ZIPEEK_TAURI_AI_SERVER_EXE`, `ZIPEEK_TAURI_IMAGE_SERVER_EXE`, `ZIPEEK_TAURI_SPEECH_SERVER_EXE`) remain available; the registry must not claim or stop independently owned listeners. See [managed services](../architecture/modules/tauri-managed-services.md) and [image service](services/image-server.md). GPU acceleration on WSL depends on the actual Windows host driver and Linux CUDA toolchain; do not infer availability from WSL installation alone.

## Acceptance

- Verify WebKitGTK rather than only Chromium: WASM workers, native IPC, loopback HTTP/WebSocket and origin policy, OPFS, Web Locks, BroadcastChannel, AudioWorklet, microphone permissions, playback and recording. Missing browser capabilities must not silently select a different database backend.
- Verify the signed FTS resource, native dictionary, personal data backup/restore, file dialogs and reveal with desktop portals/DBus, Mandarin fonts, accessibility and window layout. Test from outside the source cwd.
- Verify normal close, forced host termination, independent restart, startup failures, and external listeners. Linux parent death alone covers only direct children; full descendant cleanup requires an approved watchdog or delegated cgroup/systemd design if needed. Do not claim whole-tree crash cleanup from process groups plus death signals alone.
- Regress the Windows configuration and builds. Verify executable staging and loader resolution on GNU Linux. Run only the currently authorised compile and basic existing E2E gates; broader installation and abrupt-death acceptance require the relevant verification scope.
- Choose a supported glibc baseline before distributing AppImages ([Tauri AppImage guidance](https://v2.tauri.app/distribute/appimage/)); review third-party redistribution notices and actual package contents. Update CI and signing/updater strategy separately.

No compilation, library download, Linux GUI launch, package generation, process death verification or WebKitGTK acceptance was performed for this source checkpoint. Earlier Codex Windows/WASM results do not verify these changes. The native dependency lockfile, full service builds and all inherited verification debt remain outstanding.
