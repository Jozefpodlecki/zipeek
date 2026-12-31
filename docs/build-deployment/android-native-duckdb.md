# Android native application

Windows host, ARM64 Android API 28 or newer. The existing Tauri Android project under `crates/zipeek-app/gen/android` is maintained source; initialization is not a build step.

## Build and install

Install SDK platform 36, Android SDK Build-Tools, platform-tools, NDK 30.0.16248370, CMake 4.1.2, a compatible JDK, Git, Python, GNU patch, Trunk, wasm-bindgen-cli 0.2.130, the wasm32-unknown-unknown Rust target, Tauri CLI and the `aarch64-linux-android` Rust target. Set `ANDROID_HOME` and `JAVA_HOME` if automatic discovery does not find them. Prepare the normal installed dictionary and frontend inputs first.

```powershell
cargo make android-check
cargo make android-duckdb
cargo make android-prepare
cargo make android-dev
```

An existing verified native library build may be imported instead of recompiling:

```powershell
.\target\x86_64-pc-windows-msvc\release\zipeek-cli.exe android duckdb import --from C:\repos\android-native-test\target\duckdb-android
```

The CLI verifies the pinned native library cache, runtime dependencies, dictionary fingerprint and absence of dictionary WAL before staging ARM64 JNI libraries and dictionary resources. Build tasks also prepare the shared native frontend, documentation and pedagogy worker. `android-dev` builds a debug APK, verifies, installs and launches it on an authorized device; it is not a hot-reload server.

```powershell
cargo make android-build
cargo make android-bundle
cargo make android-devices
cargo make android-logs
cargo make android-verify
cargo make android-install
```

Build and bundle default to release. Release signing remains an explicit Android signing operation; no signing credentials are generated or stored by the CLI. Verify and install default to the debug APK recorded by Gradle. Set `ZIPEEK_ANDROID_APK` to the desired APK or pass `--apk` to the direct CLI. Set `ANDROID_SERIAL` or pass `--serial` when multiple devices are connected. Install preserves application data and does not uninstall on signature mismatch. Package verification checks resource inventory, ARM64 ABI directory, application ID, minimum SDK and ZIP alignment; it is not signature or packaged ELF verification.

## Runtime policy

The maintained Android activity applies system-bar and display-cutout insets to its native content container. This keeps the WebView and Practice progress inside usable screen bounds while retaining edge-to-edge window setup; frontend layouts do not hardcode Android bar dimensions.

The native library must statically link `core_functions`, `fts` and `json`. Every Android dictionary and personal connection explicitly loads the built-in JSON extension before issuing JSON projections, with automatic extension installation and loading disabled. ELF alignment and hash verification cannot establish SQL capability: imported older libraries without JSON can pass artifact verification and still fail application startup. Replace that native cache with a build of the pinned sources including JSON; rebuilding the dictionary alone cannot supply the missing engine extension.

The Android host registers shared database commands without desktop sidecars, updater, downloads or refinement. The packaged dictionary is extracted into private application storage on first open, validated against size and SHA-256, and always opened read-only. A matching existing copy is reused. Unexpected dictionary WAL blocks extraction; personal storage is separate and retains its existing recovery policy. Built-in FTS is loaded without extension installation. DuckDB temporary storage is in private app cache. First extraction may need additional storage for the resource reader's cache copy and staging file.

Generated JNI libraries, assets, Gradle build outputs and conventional signing files are excluded from source archives. Existing generated Kotlin scaffolding and Tauri properties are retained for this checkpoint.

## Acceptance

The historical standalone ARM64 experiment passed SQL, Unicode and built-in FTS on Android 14. It has been retired; further acceptance uses the actual APK. Verify native compilation, packaging, offline startup, dictionary search, FTS, personal schema and progress persistence, app restart, abrupt termination and WAL recovery, upgrade without personal data loss, desktop regression and mobile layout. The pinned development DuckDB engine has not yet demonstrated compatibility with the production dictionary. Remote AI and Android file export are deferred. See [commands](commands.md) and [current state](../project-management/current.md).

## Distribution boundary

The Android tasks in `Makefile.toml` are Windows-only and delegate to `zipeek-cli android`. No Android release workflow is declared in `.github/workflows/`. Treat APK installation and bundle distribution as separate operations. Before distributing, verify the intended release artifact, signing identity, upgrade compatibility and device acceptance; the existing package verifier does not verify signing or ELF compatibility. Do not publish to a store or claim store readiness from a successful debug install. See [common release gates](deployment-targets.md).
