# Development command reference

This is the task catalogue for the root `Makefile.toml`. Run commands from the repository root using `cargo make <task>`. The Makefile, its prerequisites and actual task implementations are authoritative; this reference describes their purpose, not successful execution. `cargo make` (the default task) lists the explicit tasks. Use [local development](../getting-started/local-development.md) for first-run instructions.

Commands can download substantial inputs or replace generated assets. Do not run reset, accept, unpack or rebuild operations without reviewing their owning guide and protecting local changes and learning data. Never treat this list as a sequence to run in full.

## Setup and browser development

See [local development](../getting-started/local-development.md) and [local HTTPS development](ci.md#local-https-development). After cloning or restoring source and installing the system prerequisites, the first repository command is `cargo make release-cli-build`.

| Task | Purpose |
| --- | --- |
| `default` | List the explicit database and development tasks |
| `install` | Explicit full local setup: web assets, dictionary, geography, pedagogy worker, docs and deploy checks |
| `setup` | Explicit first-time npm install and vendor preparation |
| `setup-all` | Set up web assets, backgrounds, required dictionary sources and documentation |
| `web-install` | Install locked npm dependencies explicitly, never during a Trunk build |
| `prepare-assets` | Prepare or reuse DuckDB, summary and local font assets |
| `prepare-duckdb` | Prepare DuckDB and Arrow vendor assets using Rust |
| `prepare-summary` | Prepare summary vendor bundle only when its inputs change |
| `prepare-backgrounds` | Validate bundled WebP backgrounds and embed the Lavender first-paint image using the Rust CLI |
| `prepare-hanzi` | Verify pinned Hanzi Writer Git blobs; fetch only missing objects |
| `verify-assets` | Fail fast if web vendor assets are absent or stale |
| `web-dev` | Prepare assets, serve at https://localhost:1420 and open the browser |
| `web-frontend` | Generate the browser HTML entry point from the canonical template |
| `prepare-certificates` | Prepare local HTTPS development certificates without changing system trust |
| `trust-certificates` | Explicitly trust the Zipeek development CA for the current Windows user |
| `remove-certificate-trust` | Remove the exact Zipeek development CA from the current Windows user's trusted roots |
| `pedagogy-worker` | Build pinned isolated Rust/WASM pedagogy Worker bindings via zipeek-cli |

## Dictionary build and verification

See [dictionary regeneration](../dictionary-data/schema/regeneration.md). `db-full`, `db-generate`, `db-check` and initial installation invoke `db-compile`; normal web development does not. Compiler input validation runs on every invocation and byte-identical outputs are reused. Changed output replaces the previous artifact through a synchronized temporary sibling. For a clean debug dictionary, stop the app, run `cargo make db-full`, then restart desktop development. Generated dictionary/refinement data is disposable; there is no separate operational copy, and desktop launch may restage the native dictionary.

| Task | Purpose |
| --- | --- |
| `prepare-native-duckdb` | Prepare pinned native DuckDB libraries through the independent Rust CLI on Windows or GNU Linux |
| `prepare-dictionary-sources` | One prebuilt CLI invocation: acquire or verify CC-CEDICT, HSK, Unicode, Hanzi Writer, CJK Decomposition and Kaikki; private idiom provisioning remains explicit |
| `prepare-dictionary-sources-required` | Same preparation without optional Kaikki; invoked by `db-compile` |
| `db-compile` | Validate authored lexical data and compile or reuse the canonical WIP Protobuf |
| `db-check` | Validate pinned inputs and import in memory; write no database |
| `db-browse-check` | Verify the installed dictionary bundle and required Browse tables using the Rust CLI |
| `db-generator-build` | Build the standalone native dictionary generator |
| `prepare-decompositions` | Acquire and verify the pinned CJK Decomposition corpus |
| `db-generate` | Generate and validate a fresh dictionary candidate using native Rust |
| `db-compress` | Gzip the latest verified dictionary candidate and update its manifest using native Rust |
| `db-install` | Install the latest verified full bundle using native zipeek-cli |
| `db-full` | Compile, generate, compress and install the curated dictionary |
| `db-full-dev` | Generate and install the curated dictionary, then start Trunk |

For individual diagnostic acquisition, the prebuilt CLI still accepts `dictionary cedict`, `dictionary hsk`, `dictionary unicode` and `dictionary kaikki`. `dictionary prepare --reference-only` is used by CI when an approved database is already installed; it prepares HSK, Unicode, Hanzi Writer and CJK Decomposition without requesting the private CC-CEDICT snapshot or optional Kaikki. The CLI `db-install-approved --run-id ... --manifest-sha256 ...` is the release/CI artifact installation entry point, not a normal local setup requirement.

## Lexical refinement

Follow [editorial workflow](../dictionary-data/editorial-workflow.md) and [compiler ownership](../architecture/modules/data-compiler.md). `db-refine-reset` discards the configured detached workspace; stop active refinement and obtain approval before using it. Acceptance exports a detached candidate, not automatic publication.

| Task | Purpose |
| --- | --- |
| `db-refine-check` | Check the configured local or remote inference provider before dictionary refinement |
| `db-refine-init` | Create or reopen the detached dictionary baseline and deterministic reconciliation plan |
| `db-refine-reset` | Discard the configured detached refinement workspace and initialise a fresh baseline; stop refinement first |
| `db-refine` | Refine reconciled CC-CEDICT entity groups from record 1, resuming bounded staged windows |
| `db-refine-status` | Inspect the completed fresh-corpus prefix and partial record checkpoints without inference |
| `db-refine-enrich` | Resume independently pending difficulty and example stages in completed lexical windows |
| `db-refine-materialize` | Recover incremental candidate JSONL from completed windows without inference |
| `db-refine-upgrade` | Upgrade proposal state into a separate workspace while preserving the original |
| `db-refine-validate` | Validate the complete staged prefix and print the exact editorial review digest |
| `db-refine-accept` | Export the explicitly reviewed staged prefix as a new detached canonical directory |

## Classifier editorial workflow

Follow [classifier workflow](../dictionary-data/vocabulary/classifiers.md). Preserve source evidence and explicit editorial acceptance.

| Task | Purpose |
| --- | --- |
| `db-classifiers-check` | Check the tracked classifier CSV catalogue against pinned CC-CEDICT annotations |
| `db-classifiers-export` | Export all explicit classifier annotations to a new detached CSV directory |
| `db-classifiers-review` | Resolve classifier CSV evidence against lexical entries and senses for editorial review |
| `db-classifiers-suggest` | Generate or resume pending classifier proposals for ZIPEEK_CLASSIFIER_ENTRY_ID |
| `db-classifiers-validate` | Validate accepted CSV rows and calculate the classifier review digest |
| `db-classifiers-accept` | Export an explicitly reviewed classifier map as detached lexical references and CSV indexes |

## Desktop and local services

See [Tauri managed services](../architecture/modules/tauri-managed-services.md). Stop existing processes before restaging locked executables. Service model and GPU prerequisites vary.

Tauri invokes the platform-specific frontend hooks from the repository root using the prebuilt release CLI. Windows hooks run through `cmd.exe` and must use Windows backslash executable paths (escaped in JSON); Linux hooks use `./target/...`. A Windows `'.' is not recognized` error before frontend startup indicates an incompatible Unix-style hook path, not a missing Rust build. Keep both development and release hooks consistent.

| Task | Purpose |
| --- | --- |
| `desktop-servers-build-release` | Compile release AI, image and speech server executables |
| `desktop-resources` | Stage the verified native dictionary, FTS and platform DuckDB library |
| `desktop-dev-with-services` | Explicitly build optimised services, then launch debug host |
| `desktop-dev` | Start debug Tauri host with available optimised services; no implicit inference compilation |
| `desktop-build` | Package the native host only; inference services distributed separately |
| `desktop-bundle` | Repackage an already built host using current platform installer configuration |

| `image-server` | Run the loopback-only image service (placeholder backend by default) |
| `image-server-sdxl` | Run local CUDA SDXL Base inference using files in ZIPEEK_IMAGE_MODEL_DIR (default workspace models/sdxl) |
| `image-server-test` | Run image-server unit tests |

## Audio and geography assets

See [web assets](../architecture/modules/web-assets.md). Recorded audio and geography have WIP redistribution constraints; preparation is local-only where required.

| Task | Purpose |
| --- | --- |
| `geo-fetch` | Fetch or reuse the pinned AreaCity geography source for local Province Quest development |
| `geo-audit` | Audit the pinned AreaCity hierarchy and geometry before generating game assets |
| `geo-build` | Build Province Quest geography from validated pinned source data |
| `geo-install` | Fetch, audit and install local-only Province Quest geometry |
| `audio-build` | Acquire Mandarin recordings and build the indexed MP3 archive |
| `audio-install` | Fetch, build and install the Mandarin recording archive |

### Windows installer branding and packaging

Windows builds produce both a WiX MSI and an NSIS executable. The desktop release workflow uploads both and requires both before creating its draft. The MSI uses Tauri's standard WiX template with maintained artwork in `crates/zipeek-app/installer/artwork/`; no custom template is needed. See [Tauri Windows installers](https://v2.tauri.app/distribute/windows-installer/) and [WiX configuration](https://v2.tauri.app/reference/config/#wixconfig).

The visible product and shortcuts are **Zipeek**. The identifier remains `com.jozef.zipeek`, the binary remains `zipeek-app.exe`, and publisher `jozef` is retained from the previous MSI. The explicit MSI upgrade code `c6d95e5b-571b-5055-a1a4-690ee59887cb` was verified against the existing generated MSI source before changing capitalization. Keep this code stable. Windows paths and registry keys are case-insensitive; the capitalization change retains the same default installation location and publisher/product key. A previously selected location remains discoverable through Tauri's existing registry search. MSI version derives from the configured application version; the source checkpoint number is not an installer version.

To regenerate the committed 24-bit bitmaps on Windows, run `powershell -NoProfile -File crates/zipeek-app/installer/prepare-artwork.ps1` from the repository root. This explicit authoring step uses installed FFmpeg and System.Drawing, reusing the Ink Minimal landscape and application logo without modifying their sources. Temporary PNGs belong under `target/installer-artwork/`. Normal builds and CI consume the committed bitmaps and need no image tooling. The dialog is 493 × 312 pixels with a 164-pixel left panel and white native text area; the 493 × 58 banner reserves its left side for native headings. Text, focus, buttons and navigation remain native WiX controls. The Programs and Features and shortcut icons use the existing application ICO. Explorer's generic `.msi` file icon is controlled by Windows file associations.

After an existing release host build, package without recompiling the frontend or inference services:

```powershell
cargo tauri bundle --target x86_64-pc-windows-msvc --bundles msi,nsis --ci
```

Run from the repository root or `crates/zipeek-app`. Use `cargo make desktop-build` for a complete staged frontend/host build, or `cargo make desktop-release-build` followed by `cargo make desktop-bundle`. Local unsigned packaging can append `--no-sign`; signing and updater acceptance remain separate gates. If application configuration changed, rebuild through `cargo tauri build --no-bundle --target x86_64-pc-windows-msvc` before bundling. Plain `cargo build --release` does not enable Tauri's production asset protocol: it can produce an optimized executable that loads `devUrl` and fails without a development server. The host build script rejects release builds without the production protocol. Direct Cargo release checks/builds must explicitly pass `--features tauri/custom-protocol`. `tauri bundle` only packages the existing executable and cannot correct its frontend mode. The local CLI and release CI may use different pinned Tauri versions; standard WiX configuration avoids maintaining a version-specific template fork. Changing these pins requires separate approval.

Run `powershell -NoProfile -File crates/zipeek-app/installer/verify-msi.ps1 -Path target/x86_64-pc-windows-msvc/release/bundle/msi/Zipeek_0.1.0_x64_en-US.msi` to check the MSI database without installing it; substitute the configured version in the filename. This checks product name, version, upgrade identity, icon reference, publisher, branded shortcuts, wizard bitmap entries and staged native resources. On a disposable Windows machine, review welcome, directory, progress, completion and cancellation pages at 100%, 125%, 150% and 200% scaling. Verify fresh installation, upgrade from the previous MSI, custom installation directory reuse, Start menu launch and removal. Do not install over a working personal-data environment merely to inspect the wizard.

The MSI database check does not prove that its executable embeds the frontend. After generating the desktop frontend, run `cargo test --release --locked -p zipeek-app --target x86_64-pc-windows-msvc --features tauri/custom-protocol --test packaged_frontend -- --ignored --nocapture` to check production mode and embedded HTML, JavaScript and WASM assets. Smoke-test the packaged executable without the development server: the application must render through Tauri's internal asset protocol. An optimized build alone does not establish this.

## Documentation and asset preflight

See [Docs renderer and publication](../engineering/docs-markdown-renderer.md). Generated catalogue and search assets are not source archive files.

| Task | Purpose |
| --- | --- |
| `docs` | Generate the Docs catalogue and inverted search index; Trunk copies the source docs tree directly |
| `docs-validate` | Validate Docs catalogue, search index, linked sources, artwork and worker bootstrap using Rust |
| `asset-integrity-source` | Validate Docs and source assets through Rust preflight |
| `asset-integrity-deploy` | Validate deployment assets and require generated pedagogy worker |
| `asset-integrity-tests` | Run native asset preflight regression tests |
| `preflight-source` | Verify complete Docs publication, Courses artwork, and worker bootstrap (bindings optional) |
| `preflight-deploy` | Verify Docs, Courses artwork and generated Rust/WASM worker assets before Trunk |

## Release and source archives

See [release naming and acceptance](release-naming.md). `pack` and `unpack` use the prebuilt release CLI and do not implicitly rebuild it. Back up local changes before unpacking; do not confuse native snapshots with numbered WIP handoffs.

| Task | Purpose |
| --- | --- |
| `release-cli-build` | Explicitly rebuild the release CLI before verified packaging |
| `release-format` | Check Rust formatting throughout the workspace. |
| `release-native` | Check native workspace targets. |
| `release-worker-wasm` | Check the WASM pedagogy worker. |
| `release-wasm` | Check the browser WASM target. |
| `release-clippy` | Run the native release lint gate. |
| `release-clippy-wasm` | Run the WASM release lint gate. |
| `release-check` | Required Rust formatting, native/WASM compilation, and Clippy checks before packaging |
| `pack` | Pack source using the prebuilt release CLI; no implicit Cargo build |
| `pack-verified` | Run the locked Rust release gates before packaging a source checkpoint |
| `unpack` | Restore latest source archive using the prebuilt release CLI; no implicit Cargo build |
| `pack-e2e` | Package all E2E suites from the latest clean invocation for upload |

## End-to-end verification

See [testing](../testing-quality/acceptance/testing.md) and [E2E architecture](../testing-quality/e2e/e2e-architecture.md). E2E tasks require their browser/toolchain prerequisites; explicit opt-in suites may still be blocked by missing behavior. `e2e-clean` deletes old evidence; preserve evidence needed for a handoff before using it.

| Task | Purpose |
| --- | --- |
| `e2e-evidence-audit-tests` | Run Rust E2E evidence ownership and integrity regression tests |
| `e2e-wasm` | Validate the browser WASM application before E2E compilation |
| `e2e-compile` | Compile all E2E targets after checking the browser WASM application |
| `e2e-clean` | Remove old E2E evidence before starting a full managed test invocation |
| `e2e-full` | Run all managed Chrome E2E suites, including root and Pages routes, accessibility and interactive journeys |
| `e2e-games-and-services` | Run extended browser E2E journeys for Time Weaver, Icon Pairs and web/native Settings isolation |
| `e2e-full-standard` | Explicit opt-in standard learner journey; captures screenshots and fails until scoring and AI exercise finish gates exist |
| `e2e-full-pedagogical` | Explicit opt-in pedagogical endurance journey; blocked until verified evidence and Golden Dragon are implemented |
| `e2e-learning-header-tabs` | Check learning dragon, Practice shell, and duplicate browser tab presence |
| `e2e-exercise-types-and-courses` | Check all Practice exercise selection/configuration, authored exercise input/feedback, and all six Pinyin lessons |
| `e2e-ai-games-and-exercise-completion` | Complete deterministic AI mini-games and verify authored Practice grading, review and continuation |
| `e2e-authored-session-completion` | Complete every authored Practice format with accepted answers, check final summary and reload persistence |
| `e2e-browser` | Run GPU-free browser and transport suites, preserving all suite failures |
| `e2e-native-contracts` | Run native speech lifecycle contracts with the CUDA build toolchain |

## Other useful commands

For focused checks, use the [testing guide](../testing-quality/acceptance/testing.md). Do not interpret these commands as already executed:

```powershell
cargo fmt --all -- --check
cargo test
cargo check --target wasm32-unknown-unknown -p zipeek-web
cargo make e2e-full
```

Chrome is the default managed E2E browser. Detailed prerequisites and optional live-service tests are in the testing and E2E guides. Root `rust-toolchain.toml`, manifests, lockfiles and CI define actual tool versions.

## Experimental Android database preparation

See [Android native DuckDB](android-native-duckdb.md). Windows host, ARM64 target; application build automation is source-implemented, APK acceptance pending. Android tasks build the host release CLI as a prerequisite and execute its binary directly; the pedagogy worker follows the same pattern on Windows and Linux.

| Task | Purpose |
| --- | --- |
| `android-check` | Check pinned SDK tools, Git, Python, patch and Rust target |
| `android-duckdb` | Build or reuse verified native libraries |
| `android-prepare` | Validate project and stage verified JNI libraries and dictionary |
| `android-dev` | Build, verify, install and launch debug APK |
| `android-build` | Build release ARM64 APK |
| `android-bundle` | Build release ARM64 App Bundle |
| `android-install` | Install selected APK without uninstalling |
| `android-verify` | Verify APK inventory, identity and ZIP alignment |
| `android-logs` | Retrieve running app logs |
| `android-devices` | List ADB devices |

## Android E2E commands

`cargo make e2e-android` runs the ignored Rust Appium device scenarios against the selected existing development installation. `cargo make e2e-android-reset` destructively clears only that device's Zipeek application data and verifies fresh extraction. Configure the device, Appium installation, JDK and matching ChromeDriver using [Android E2E automation](../testing-quality/e2e/android-e2e.md). These tasks do not rebuild the APK or download automation tools.
