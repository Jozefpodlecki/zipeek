# Linux and WSL desktop development

Status: **first successful WSL2 desktop development launch, 10 December 2026**; installed Linux distribution and functional acceptance remain outstanding. The hosted browser application and portable Rust crates are distinct from a complete installed Linux Tauri application. Begin with x86_64 GNU Linux on a declared Ubuntu or Debian baseline, including WSL2 with WSLg for development. A successful WSL launch does not establish native Linux distribution acceptance. See [managed services](../architecture/modules/tauri-managed-services.md) and [local development](../getting-started/local-development.md).

## Current implementation

The desktop host's native AI server and image server dependency edges now disable their default local-inference features. Native model discovery and image protocol types remain available. The existing standalone AI, image and speech service build defaults are unchanged and still require their inference toolchains. The explicit host-only development path avoids requesting those binaries from Tauri; it does not disable external providers or implement CPU image generation.

The native CLI prepares DuckDB v2.0.0 and signed FTS on Windows and GNU Linux. Its platform selector maps x86_64 and aarch64 to matching glibc release and extension names; musl and other unsupported Linux configurations fail explicitly. Preparation uses the existing bounded download, regular-file validation, recorded SHA-256 fingerprints and cache reuse. A recorded digest establishes cache integrity, not an independent publisher signature; DuckDB verifies the extension signature when loading it. The library and FTS artifact must match the target engine and architecture. The database generator gets the platform loader directory on its child environment. Native schema and personal database contracts are unchanged.

The common Tauri configuration retains shared application metadata, frontend URL, dictionary/FTS resources, without mandatory inference sidecar bundling. Windows adds its existing `.exe` hooks, DLL and NSIS target; Linux adds native hooks, `libduckdb.so` and candidate deb/AppImage targets. The app build script adds a relative Linux runpath for the expected private installed library directory, and a debug runpath for the prepared source-tree library. Verify the actual ELF loader and bundle layout before release. Unix sidecar staging preserves executable permissions, including unchanged-byte copies. Linux cargo-make overrides select the prebuilt CLI without `.exe` for desktop staging and source pack/unpack. The developer-specific Windows GGUF path is no longer injected by `desktop-dev`; existing Settings/model discovery and explicit environment overrides remain authoritative.

## First WSL development run

The successful session used Ubuntu WSL2 with WSLg, x86_64 GNU Linux, and a separate checkout at `~/repos/zipeek`. Keep Windows at its own checkout (e.g. `C:/repos/zipeek`). Commit and push source changes before cloning; protect personal data and any refined dictionary separately. Do not share `node_modules`, native libraries, generated FTS resources or `target` across platforms. From the Windows terminal, provision WSL2/Ubuntu if needed; then use its Linux shell:

```bash
mkdir -p ~/repos
cd ~/repos
git clone https://github.com/Jozefpodlecki/zipeek.git
cd zipeek
code -r .
```

Use your existing Git remote if it differs. In VS Code verify the WSL remote indicator and Linux workspace path. If `code` is unavailable, use the VS Code WSL extension and open the Linux folder. A shared `/mnt/c` checkout was initially viable for native CLI and dictionary builds but produced Windows/Linux npm binary collisions and slower observed builds.

### System packages and toolchain

On Ubuntu install native development dependencies (adjust for other distributions):

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libglib2.0-dev libgtk-3-dev \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev \
  libxdo-dev libssl-dev curl wget file git unzip ca-certificates patchelf \
  nodejs npm
```

Git LFS, 7-Zip (`p7zip-full` where available), `fonts-noto-cjk`, `xdg-utils` and desktop portals may be needed for other workflows; use distribution-specific packages. The successful session used Ubuntu's Node 22.22.1 and npm 9.2.0. Ubuntu packages npm separately; a Windows npm on inherited PATH is not a replacement. Use a compatible Node 22 installation if your distribution does not supply it. See [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/).

Install [Rustup](https://rustup.rs/) for Linux, source `$HOME/.cargo/env`, and run from the repository root:

```bash
rustup show
rustup target add wasm32-unknown-unknown
cargo install cargo-make --locked --version 0.37.24
cargo install trunk --locked
cargo install tauri-cli --locked --version 2.13.0
cargo install wasm-bindgen-cli --locked --version \
  "$(grep -A 1 '^name = "wasm-bindgen"$' Cargo.lock | tail -1 | cut -d '"' -f 2)"
```

`rust-toolchain.toml` selects Rust 1.100.1 and the WASM target; the lockfile currently selects wasm-bindgen 0.2.130. Do not change dependency pins to fix absent executables. Trunk version was not recorded during the successful run; match the project/CI selection where applicable. Validate `cargo make --version`, `trunk --version`, `cargo tauri --version` and `wasm-bindgen --version`.

```bash
hash -r
which -a node npm cargo
node -p 'process.platform'
npm --version
npm config get cache
pkg-config --modversion glib-2.0 gobject-2.0 gtk+-3.0 webkit2gtk-4.1
```

Expect native Linux node/npm (e.g. `/usr/bin/node`, `/usr/bin/npm`), `linux`, and a Linux cache such as `$HOME/.npm`. GLib/GObject must meet the compiler's minimum (2.70 during this session). `hash -r` is important after installing npm: Bash had cached the Windows command even when `which npm` found the Linux executable. `cmd.exe`, UNC paths or a Windows npm cache in build logs indicate incorrect executable resolution. Install the missing Linux tool; if necessary disable Windows PATH inheritance via `[interop] appendWindowsPath=false` in `/etc/wsl.conf` and restart WSL from Windows (`wsl --shutdown`), noting this affects Windows command discovery.

### Prepare frontend and dictionary

```bash
cargo make release-cli-build
cargo make setup
cargo make verify-assets
cargo make prepare-dictionary-sources
cargo make prepare-native-duckdb
cargo make db-full
```

If npm previously installed Windows binaries in this Linux checkout, remove only `crates/zipeek-web/node_modules` and rerun setup; keep `package-lock.json`. The DuckDB npm package did not supply a standalone licence; the tracked `vendor-src/DUCKDB-LICENSE.txt` is the required vendor fallback source input (the static native notice is retained separately). Do not ignore that input. Asset preparation verifies DuckDB-WASM, Arrow and summary bundles; unchanged assets are reused.

Cargo-make sets `CARGO_BUILD_TARGET` to `CARGO_MAKE_RUST_TARGET_TRIPLE`, and `DUCKDB_LIB_DIR` to `target/native/<target-triple>/duckdb` with Linux `LD_LIBRARY_PATH` or Windows PATH. Native executables live in `target/<target-triple>/{debug,release}`; explicit WASM compilation still uses `target/wasm32-unknown-unknown/release`. The native DuckDB engine and FTS cache are platform-specific. For direct Cargo invocations outside cargo-make, set the matching target and loader environment when required. Do not reuse Windows DLLs or FTS in Linux. `pack` and `unpack` use prebuilt target-specific release CLI binaries.

Before running the `db-full` line above, restore the exact pinned CC-CEDICT and private idiom source as described in [dictionary sources](../dictionary-data/schema/sources.md). `prepare-dictionary-sources` invokes the Rust CLI once to acquire or verify all available external sources, including Kaikki. CC-CEDICT rejects changed moving upstream exports. To skip optional Kaikki, use `prepare-dictionary-sources-required`; `db-full` already invokes that required-only operation. For an existing verified dictionary, reuse its complete installed bundle instead of regenerating or overwriting a refined operational dictionary. See [regeneration](../dictionary-data/schema/regeneration.md).

### Trust the development CA explicitly

```bash
cargo make prepare-certificates
CA="${XDG_DATA_HOME:-$HOME/.local/share}/zipeek/development-ca/ca.pem"
openssl x509 -in "$CA" -noout -subject -issuer -ext basicConstraints,nameConstraints
openssl verify -CAfile "$CA" target/certificates/localhost.pem
sudo install -m 0644 "$CA" /usr/local/share/ca-certificates/zipeek-dev-ca.crt
sudo update-ca-certificates
openssl verify -CAfile /etc/ssl/certs/ca-certificates.crt target/certificates/localhost.pem
```

Check the printed CA path (absolute XDG_DATA_HOME or HOME fallback), verify identity and loopback constraints, and install only the public CA, never `ca-key.pem` or `localhost-key.pem`. The CA is self-signed, pathlen 0, constrained to localhost and loopback; the leaf has CA:FALSE. The system trust change is explicit and requires sudo. The Windows-only `trust-certificates` task does not yet automate Linux trust. A harmless rehash warning for the multi-certificate bundle can appear. To remove the manually installed CA, first verify the installed certificate is the exact one you intended to remove, then `sudo rm /usr/local/share/ca-certificates/zipeek-dev-ca.crt` and `sudo update-ca-certificates --fresh`. Do not bypass TLS validation or replace the CA to fix a trust-store problem.

### Launch the host

```bash
cargo make desktop-dev
```

This stages native resources, builds the worker and Docs, then invokes Tauri with no mandatory external binary list on either platform. No CUDA toolkit or standalone inference server compilation is required for this profile. If worker preparation reports OS error 2, check `wasm-bindgen --version`; direct isolation command: `cargo build --release --locked --target wasm32-unknown-unknown -p zipeek-pedagogy-worker`. The worker output is `target/wasm32-unknown-unknown/release/zipeek_pedagogy_worker.wasm`, and the CLI stages generated bindings in `static/pedagogy-worker`. Missing optional inference executables retain normal error behavior; external providers are not disabled.

If `glib-2.0.pc` or `gobject-2.0.pc` is missing, install the development packages above instead of setting arbitrary pkg-config paths. Reuse successful Cargo outputs; do not clean unnecessarily. An `Unacceptable TLS certificate` WebKitGTK window indicates development CA trust needs checking. Mesa EGL/ZINK and `/dev/dri` permission diagnostics occurred during the first launch but did not prevent rendering. If graphics are actually broken inspect `ls -l /dev/dri /dev/dxg` and `id`; avoid broad device permission changes or disabling GPU acceleration without evidence.

### Recorded development evidence (10 December 2026)

The developer reported successful native CLI build, DuckDB v2.0.0/FTS preparation and linking, dictionary generation/compression/installation, worker and Docs generation, native Tauri compilation, and a rendered Yew welcome screen in WSLg after trusting the CA. Dictionary SHA-256 was identical between the two WSL workspaces (`4f9c2c7a2100cee9300a39b06378efc5f4deeb2f05524cd136356a5faebb2730`). Reported `db-full` durations: 295.08 s on `/mnt/c`, 190.96 s on native Linux (not a controlled benchmark). Mesa warnings and one unreachable-code warning were observed. This is user-reported development evidence, not a native Linux installer or complete WebKitGTK feature acceptance.

## Remaining porting work

| Priority | Owner | Outstanding work |
| --- | --- | --- |
| P0 | Cargo / native host | Lockfile now includes process-wrap 11.1.0; host-only compile and WSL launch reported passed. Inspect the resolved feature graph for unwanted CUDA closure. A full workspace build still includes standalone CUDA inference packages. |
| P0 | Native resource preparation | GNU Linux preparation, linking and dictionary generation reported passed; verify FTS signatures and personal database readiness. Confirm no incorrect shared-library/extension reuse across platforms. |
| P0 | Desktop build | Resource staging and WSL GUI launch reported passed; verify installed library loading. Confirm the expected `usr/lib/zipeek` layout and ELF runpath for candidate deb/AppImage bundles. No Linux package or updater artifact is yet accepted. |
| P1 | AI/image/speech servers | Separate CPU/GPU build profiles where implemented, provision GPU/toolkit/driver for CUDA-backed services, and verify model inference. SDXL currently creates a CUDA device; a CPU host is not a CPU SDXL backend. For speech, resolve eSpeak executable and data paths via `ZIPEEK_ESPEAK_BIN` / `ZIPEEK_ESPEAK_DATA` or packaged resources; PATH alone is insufficient for the current implementation. |
| P1 | Native service registry | Verify Windows Job Object regression, Unix group stop and Linux direct-child parent-death behaviour including dedicated lifetime threads. Guaranteed descendant cleanup after host SIGKILL needs further supervision design if required. External listeners remain unowned. |
| P1 | CI and WebView | Add Linux host build and basic existing smoke jobs after the build path is accepted. Test the native WebKitGTK UI, storage and media; Chrome smoke alone cannot validate it. |
| P2 | Distribution | Verify installed resources, executable modes, desktop portals, icons, dependencies, model acquisition and a signed updater/package-manager strategy. Keep checkpoint-before-update and owned-service shutdown. |

## Full service development

After the relevant inference tools and model assets are provisioned, use `cargo make desktop-dev-with-services`, or compile release services separately using `cargo make desktop-servers-build-release`. The normal task does not require any inference service. Absolute executable overrides (`ZIPEEK_TAURI_AI_SERVER_EXE`, `ZIPEEK_TAURI_IMAGE_SERVER_EXE`, `ZIPEEK_TAURI_SPEECH_SERVER_EXE`) take precedence, followed by the running executable's directory, the sibling release directory for debug hosts, and the managed installation directory. The registry must not claim or stop independently owned listeners. See [managed services](../architecture/modules/tauri-managed-services.md) and [image service](services/image-server.md). GPU acceleration on WSL depends on the actual Windows host driver and Linux CUDA toolchain; do not infer availability from WSL installation alone.

## Acceptance

- Verify WebKitGTK rather than only Chromium: WASM workers, native IPC, loopback HTTP/WebSocket and origin policy, OPFS, Web Locks, BroadcastChannel, AudioWorklet, microphone permissions, playback and recording. Missing browser capabilities must not silently select a different database backend.
- Verify the signed FTS resource, native dictionary, personal data backup/restore, file dialogs and reveal with desktop portals/DBus, Mandarin fonts, accessibility and window layout. Test from outside the source cwd.
- Verify normal close, forced host termination, independent restart, startup failures, and external listeners. Linux parent death alone covers only direct children; full descendant cleanup requires an approved watchdog or delegated cgroup/systemd design if needed. Do not claim whole-tree crash cleanup from process groups plus death signals alone.
- Regress the Windows configuration and builds. Verify executable staging and loader resolution on GNU Linux. Run only the currently authorised compile and basic existing E2E gates; broader installation and abrupt-death acceptance require the relevant verification scope.
- Choose a supported glibc baseline before distributing AppImages ([Tauri AppImage guidance](https://v2.tauri.app/distribute/appimage/)); review third-party redistribution notices and actual package contents. Update CI and signing/updater strategy separately.

The current source-only handoff has not been compiled or runtime-tested after the acquisition changes. Prior developer-reported WSL success applies to the supplied baseline. Linux installer, process-death and full WebKitGTK acceptance remain outstanding.
