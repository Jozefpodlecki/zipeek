# Windows desktop release

The configured target is x86_64-pc-windows-msvc. Use a native Windows checkout, Rust MSVC toolchain, Visual Studio C++ build tools and Windows SDK, WebView2 runtime, Node 22 and the pinned tools in [local development](../getting-started/local-development.md). CI selects Rust 1.100.1, cargo-make 0.37.24, Tauri CLI 2.13.0, Trunk 0.22.0 and wasm-bindgen CLI 0.2.130. These are workflow pins, not proof of installed local tools.

## Build and inspect

From the workspace root, after installing the approved dictionary and prerequisites:

```powershell
cargo make setup
cargo make desktop-build
```

The host-only task stages native resources, builds the worker and Docs and invokes Tauri. The Windows overlay `crates/zipeek-app/tauri.windows.conf.json` selects NSIS and MSI and stages `duckdb.dll`. Outputs are under `target/x86_64-pc-windows-msvc/release/bundle/msi/` and `bundle/nsis/`. Use the [command reference](commands.md) for the MSI database verifier, production frontend test, installer artwork and optional with-services packaging. Do not use plain Cargo release builds as a substitute for Tauri production protocol builds.

## Release and acceptance

The manual `deploy-desktop.yml` workflow checks out the supplied existing tag and installs the dictionary candidate selected by run ID and manifest SHA-256. Both Windows and Linux matrix jobs must succeed before the draft-release job checks for MSI, EXE, deb and AppImage files. The workflow creates a draft, not a public release. Verify fresh install, upgrade, uninstall, custom directory, DPI scaling, offline startup and native library loading on disposable Windows environments. Verify signing, updater metadata and redistribution rights separately; the workflow does not establish them. Keep personal data backed up before upgrades. See [common release gates](deployment-targets.md).
