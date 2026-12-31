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

The CLI command `cargo run -p zipeek-cli -- build frontend --prepare-only` refreshes the embedded background in the canonical HTML, regenerates `index.web.html` from the installed browser dictionary manifest and prepares `index.desktop.html` with the existing desktop asset staging. It requires the existing installed assets and does not launch Trunk. Existing individual commands remain available.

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

Dictionary installation does not retain historical backups. Temporary rollback files live inside the installation staging directory and are removed after successful publication or successful rollback. Existing `target/db-workflow/backups` directories are not used or automatically deleted.

### Physical dictionary inspection

`db-check` remains the compiler/generator input check. To inspect the native dictionary actually opened by the application, close the application/writer and use the dedicated read-only command:

```powershell
cargo run -p zipeek-cli -- dictionary check --dictionary "crates/zipeek-app/binaries/dictionary/hanzi.duckdb"
cargo run -p zipeek-cli -- dictionary check --dictionary "C:\path\to\hanzi.duckdb" --json
```

Without an explicit path it uses `ZIPEEK_NATIVE_DICTIONARY` or the verified workspace bundle. Always pass the actual resource path when diagnosing an installed MSI or a refined/staged copy. The native startup override is `ZIPEEK_DICTIONARY_SCHEMA_VALIDATION=auto|strict|disabled` (set in the launching environment before startup); see [schema inspection and startup policy](../dictionary-data/schema/db.md#dictionary-schema-inspection-and-startup-policy--r827). No dictionary mutation, regeneration, inference or personal data operation is performed by inspection.

For individual diagnostic acquisition, the prebuilt CLI still accepts `dictionary cedict`, `dictionary hsk`, `dictionary unicode` and `dictionary kaikki`. `dictionary prepare --reference-only` is used by CI when an approved database is already installed; it prepares HSK, Unicode, Hanzi Writer and CJK Decomposition without requesting the private CC-CEDICT snapshot or optional Kaikki. The CLI `db-install-approved --run-id ... --manifest-sha256 ...` is the release/CI artifact installation entry point, not a normal local setup requirement.

## Lexical refinement

For bounded headless development execution through the desktop worker, use `cargo run -p zipeek-cli -- dictionary refine --dictionary FILE --entry 负担 --dry-run`. `--limit 10 --benchmark --json` runs against a detached copy; `--status` reads queue totals. See [headless refinement](../dictionary-data/editorial-workflow.md#headless-development-refinement) for provider selection, cancellation, capture, locking and diagnostics. This command does not start the AI server or implicitly process the full queue.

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
| `desktop-release-build` | Prepare the production host and embedded frontend without generating installers |
| `desktop-services-stage` | Windows x64: stage the three existing release service executables and native resources |
| `desktop-build-with-services` | Windows x64: compile all three services and the production host, then package both installers with services |
| `desktop-bundle-with-services` | Windows x64: package an existing production host and compiled services without rebuilding either |

Trunk logs `applying new distribution` when it publishes a completed frontend build. This is an expected build event. Repeated messages indicate repeated builds; inspect the preceding build/watch messages and changed paths before attributing a loop to distribution publication. `desktop-dev-with-services` builds services once before starting the normal desktop development task.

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

Windows builds produce both a WiX MSI and an NSIS executable. The desktop release workflow uploads both and requires both before creating its draft. The MSI uses Tauri's standard WiX template with maintained artwork in `crates/zipeek-app/installer/artwork/` and a source-owned WiX 3 localization overlay in `crates/zipeek-app/installer/en-US.wxl`; no template fork is needed. See [Tauri Windows installers](https://v2.tauri.app/distribute/windows-installer/) and [WiX configuration](https://v2.tauri.app/reference/config/#wixconfig).

The visible product and shortcuts are **Zipeek**. The identifier remains `com.jozef.zipeek`, the binary remains `zipeek-app.exe`, and publisher `jozef` is retained from the previous MSI. The explicit MSI upgrade code `c6d95e5b-571b-5055-a1a4-690ee59887cb` was verified against the existing generated MSI source before changing capitalization. Keep this code stable. Windows paths and registry keys are case-insensitive; the capitalization change retains the same default installation location and publisher/product key. A previously selected location remains discoverable through Tauri's existing registry search. MSI version derives from the configured application version; the source checkpoint number is not an installer version.

To regenerate the committed 24-bit bitmaps on Windows, run `powershell -NoProfile -File crates/zipeek-app/installer/prepare-artwork.ps1` from the repository root. This explicit authoring step uses installed FFmpeg and System.Drawing, reusing the Ink Minimal landscape and application logo without modifying their sources. Temporary PNGs belong under `target/installer-artwork/`. Normal builds and CI consume the committed bitmaps and need no image tooling. The dialog is 493 × 312 pixels with a 164-pixel left panel and white native text area; the 493 × 58 banner reserves its left side for native headings. Text, focus, buttons and navigation remain native WiX controls. The Programs and Features and shortcut icons use the existing application ICO. Explorer's generic `.msi` file icon is controlled by Windows file associations.

After an existing release host build, package without recompiling the frontend or inference services:

```powershell
cargo tauri bundle --target x86_64-pc-windows-msvc --bundles msi,nsis --ci
```

Run from the repository root or `crates/zipeek-app`. Use `cargo make desktop-build` for a complete staged frontend/host build, or `cargo make desktop-release-build` followed by `cargo make desktop-bundle`. Local unsigned packaging can append `--no-sign`; signing and updater acceptance remain separate gates. If application configuration changed, rebuild through `cargo tauri build --no-bundle --target x86_64-pc-windows-msvc` before bundling. Plain `cargo build --release` does not enable Tauri's production asset protocol: it can produce an optimized executable that loads `devUrl` and fails without a development server. The host build script rejects release builds without the production protocol. Direct Cargo release checks/builds must explicitly pass `--features tauri/custom-protocol`. `tauri bundle` only packages the existing executable and cannot correct its frontend mode. The local CLI and release CI may use different pinned Tauri versions; standard WiX configuration avoids maintaining a version-specific template fork. Changing these pins requires separate approval.

Run `cargo run --locked -p zipeek-cli -- verify-msi --path target/x86_64-pc-windows-msvc/release/bundle/msi/Zipeek_0.1.0_x64_en-US.msi` to check the MSI database without installing it; substitute the configured version in the filename. This checks product name, version, upgrade identity, icon reference, publisher, branded shortcuts, wizard bitmap entries and staged native resources. On a disposable Windows machine, review welcome, directory, progress, completion and cancellation pages at 100%, 125%, 150% and 200% scaling. Verify fresh installation, upgrade from the previous MSI, custom installation directory reuse, Start menu launch and removal. Do not install over a working personal-data environment merely to inspect the wizard.

The MSI database check does not prove that its executable embeds the frontend. After generating the desktop frontend, run `cargo test --release --locked -p zipeek-app --target x86_64-pc-windows-msvc --features tauri/custom-protocol --test packaged_frontend -- --ignored --nocapture` to check production mode and embedded HTML, JavaScript and WASM assets. Smoke-test the packaged executable without the development server: the application must render through Tauri's internal asset protocol. An optimized build alone does not establish this.

### Windows MSI presentation (R821)

The Windows bundle configuration selects `en-US.wxl` using `wix.language.en-US.localePath`. Tauri CLI 2.13.0 passes the localization to WiX 3 Light and supplies missing Tauri-specific localization strings. Both standard and with-services packages inherit this presentation; NSIS is unaffected. The overlay customizes built-in dialog text and native dialog-unit geometry without modifying the underlying installer template, events, conditions, identity, resources or upgrade behavior. See [WiX 3 localization schema](https://github.com/wixtoolset/wix3/blob/develop/src/tools/wix/Xsd/wixloc.xsd) and [pinned Tauri bundler](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.0/crates/tauri-bundler/src/bundle/windows/msi/mod.rs).

Welcome and maintenance welcome use product-specific copy and aligned title/body regions. The destination dialog uses an aligned wider path field and Browse button. Confirmation shows product/version and resolved `INSTALLDIR`, or a removal warning with a backup recommendation (not a promise of data retention). The maintenance options use aligned button/description rows and retain native enabled/disabled conditions; unavailable actions are not hidden by geometry hacks. Completion uses a short heading and a reduced-height launch checkbox; the success copy applies to installation and removal alike. Existing artwork, native fonts, buttons, keyboard behavior and window chrome remain unchanged. Hiding disabled actions, custom fonts and further theming require a separate native dialog/template investigation.

Build using the existing `desktop-bundle` or full build workflow above, then run `zipeek-cli verify-msi` for the appropriate profile. The verifier now checks every localized control rectangle and seven titles in the compiled Control table, in addition to prior identity/resource checks. Inspect the generated MSI in a disposable Windows environment at 100/125/150/200% scaling: verify no clipping, especially multiline welcome and long installation paths, confirmation summaries, maintenance action availability and focus order, launch checkbox, cancel/back navigation and completion after removal. No runtime layout has been observed in R821; the new layout and verifier require Windows acceptance. Existing R820 replacement and data-retention gates remain open.

### Windows installer lifecycle inspection and acceptance (R820)

Retain the standard WiX template and current product/upgrade identity until a pinned-bundler investigation demonstrates that a targeted customization is necessary. During development the application version stays 0.1.0; distinguish source checkpoints and package hashes from MSI ProductCode, PackageCode and UpgradeCode. Do not change the upgrade identity or bump the application version merely to bypass maintenance mode. Inspect the generated MSI Property, Upgrade, InstallExecuteSequence, Component, File and RemoveFile tables and verbose Windows Installer logs before choosing a same-version replacement strategy. Do not assume a same-version MSI invocation replaces its payload.

R820 adds a read-only MSI inspection script, independent of the existing pass/fail verifier. Run from the repository root after packaging (no installation or elevation is requested):

```powershell
powershell -NoProfile -File crates/zipeek-app/installer/inspect-msi.ps1 -Path 'C:\packages\new.msi' -PreviousPath 'C:\packages\old.msi' | Set-Content -Encoding UTF8 target/msi-comparison.json
```

Omit `-PreviousPath` for a single-package report. The report includes SHA-256, ProductCode, UpgradeCode, ProductVersion and PackageCode (summary property 9), relevant database tables, missing optional tables and, when requested, identity equality and File-table differences. `-PreviousPath` is a previous package file, not an installed product. The script opens databases read-only and checks package hashes before and after reading. File-table metadata is not a payload byte comparison. Reports can contain local paths and package properties; review before sharing and keep generated reports outside source control. The existing verifier additionally rejects duplicate required resources and resources lacking a component directory. Both scripts require Windows PowerShell/Windows Installer COM; R820 source delivery has not executed them.

Inspect the Upgrade rows and FindRelatedProducts/RemoveExistingProducts conditions and sequence, rather than inferring same-version support from ProductVersion alone. PackageCode must identify the particular package, independently of ProductCode and UpgradeCode. See Microsoft's [Upgrade table](https://learn.microsoft.com/en-us/windows/win32/msi/upgrade-table), [Package Codes](https://learn.microsoft.com/en-us/windows/win32/msi/package-codes) and [ControlCondition table](https://learn.microsoft.com/en-us/windows/win32/msi/controlcondition-table). The wizard Control, ControlCondition and ControlEvent rows establish what can actually be hidden, disabled or navigated; visual screenshots alone do not establish those contracts. Capture actual package reports from the local CLI and CI-pinned CLI 2.13.0 before forking a template. A package hash difference with an unchanged PackageCode requires investigation. Do not interpret an empty File-table diff as proof that the packaged bytes are identical.

On disposable Windows installations, capture package identity and installed executable/dictionary hashes before and after each case:

| Case | Required evidence |
| --- | --- |
| Fresh install and custom directory | Host starts with embedded frontend; expected resources and shortcuts exist |
| Same-version standard replacement | Current host, dictionary and extension bytes installed; previous custom directory retained |
| Standard to with-services and back | Correct sidecar inventory, obsolete installed components removed safely |
| Running host or services | Clear shutdown/retry behaviour; no unsafe process termination |
| Cancel or failed replacement | Previous installation recoverable; personal data unchanged |
| Remove | Application-owned installed resources removed; personal stores and exports preserved |
| Repair, if enabled | Missing packaged files restored without overwriting personal data |
| Wizard at 100–200% DPI | No clipping, keyboard/focus navigation works, correct buttons and messaging |

For controlled development fallback, explicitly uninstall the old product and install the new package only after backing up and verifying personal data separately; this is not an accepted same-version upgrade mechanism. Do not automate removal on a working learner environment. Verify the actual storage paths and uninstall behavior before promising preservation in installer text. Prefer concise product-specific welcome and confirmation text, remove unavailable maintenance actions where supported, and show installation location and clear data-retention messaging. Keep existing branding and native keyboard-accessible controls. A custom WiX template, if needed, must be derived from the pinned bundler and tested against both profiles, with MSI and NSIS acceptance remaining separate. No custom template or automatic reinstall behavior is implemented by R820; the inspection report is the input to that decision.

### Optional Windows distribution with services

The standard `desktop-build` and `desktop-bundle` tasks remain host-only. The optional Windows x64 MSVC profile adds exactly the three service executables through `crates/zipeek-app/tauri.windows-with-services.conf.json`. Tauri merges this overlay only when the with-services bundle task explicitly passes it through `--config`. Base product identity, WiX upgrade code, icons, branding, dictionary, FTS and DuckDB resources remain unchanged. No alternate host build or frontend protocol is introduced.

```powershell
# Prepare the production host and all three CUDA service binaries, then package MSI and NSIS.
cargo make desktop-build-with-services

# Reuse a matching production host and existing release service binaries.
cargo make desktop-bundle-with-services
```

The second task invokes the prebuilt `zipeek-cli desktop-sidecars --release` staging operation through `desktop-services-stage` (which prepares native resources and the CLI as needed). The release service compilation task explicitly uses the cargo-make host target. All three target-suffixed staged executables must match their release inputs by SHA-256. Close any owned processes holding build artifacts before staging. Run packaging serially, not concurrently with service compilation, resource staging or standard packaging.

The Windows installer orchestration script copies the prepared production host to an isolated Cargo target directory for the duration of `cargo tauri bundle`. Tauri's MSI and NSIS bundlers read the configured sidecar files directly during this operation; recompilation with the overlay is unnecessary. The original host and standard bundle directory are not replaced. The script requires the configured product name and version to match the executable's Windows metadata; this is a stale-input check, not proof that the executable embeds the frontend. Only package a current host built by `desktop-release-build` or `desktop-build`, retaining the production-protocol guard and the packaged frontend acceptance above. If any application configuration, embedded frontend or required resource compatibility changes, rebuild the production host first.

Outputs are under a unique `target/installer-with-services/<run>/<target>/release/bundle/` directory. Its `msi/` and `nsis/` directories contain the installers; `with-services-manifest.json` is written after successful packaging and MSI inventory validation, recording the profile, input executable hashes, installer sizes and SHA-256 digests. Failed runs are retained for diagnostics without a completed manifest. The normal installer names and product identities are retained inside the separate directory. Do not flatten these directories into the standard distribution without deliberately distinguishing the artifact names and associated signing files. The profile is not a second installed product; switching same-version variants needs separate MSI/NSIS maintenance/upgrade acceptance and is not guaranteed to behave as a normal upgrade.

The existing MSI verifier defaults to the Standard profile, requiring the service executables to be absent. For the optional variant it checks all three exist exactly once in the same MSI component directory as the host, retaining the branding and native-resource checks:

```powershell
cargo run --locked -p zipeek-cli -- verify-msi --path <with-services-msi-path> --profile with-services
```

The with-services bundle task calls this verification automatically. For explicitly unsigned local packaging, prepare the existing host and staged inputs, then run `powershell -NoProfile -File crates/zipeek-app/installer/bundle-with-services.ps1 -Target x86_64-pc-windows-msvc -NoSign`. The ordinary task does not disable signing or WiX validation.

Only the three executable sidecars are included; their CUDA/runtime DLLs, drivers, model weights, eSpeak executable/data and personal data are not acquired or bundled by this profile. The existing independent service candidates declare an external runtime requirement. Audit actual PE dependencies using `dumpbin /DEPENDENTS` (including transitive/delay-load dependencies), provision only approved runtime components and notices, and verify inference with compatible GPU, driver and model assets. No clean-machine runtime closure or redistribution clearance is implied by successful packaging. The main offline application must remain usable with services stopped. Bundling does not enable automatic startup. See [managed service discovery](../architecture/modules/tauri-managed-services.md) and [independent inference service releases](ci.md#independent-inference-service-release-candidates). The standard CI release channel and updater remain unchanged.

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

`e2e-android` (`cargo make e2e-android`) runs the ignored Rust Appium device scenarios against the selected existing development installation. `e2e-android-studio` (`cargo make e2e-android-studio`) runs the Hanzi Studio and Matching touch journeys, with and without pinyin. `e2e-android-reset` (`cargo make e2e-android-reset`) destructively clears only that device's Zipeek application data and verifies fresh extraction. Configure the device, Appium installation, JDK and matching ChromeDriver using [Android E2E automation](../testing-quality/e2e/android-e2e.md). These tasks do not rebuild the APK or download automation tools.

## Platform overrides

The Linux executable overrides are nested under their parent tasks, not separate user-facing commands. They select the release CLI without the Windows `.exe` suffix. Overrides exist for `prepare-dictionary-sources`, `prepare-dictionary-sources-required`, `prepare-decompositions`, `web-install`, `prepare-assets`, `prepare-hanzi`, `verify-assets`, `desktop-resources`, `pack`, `unpack`, `pedagogy-worker`. The Android reset acceptance task is destructive and requires explicit approval and a selected test installation.

## Private LAN speech

Start the existing local speech service, then opt into the authenticated gateway:

```powershell
zipeek-cli gateway serve --address 192.168.1.148:8443 --pair-directory C:\Users\YOUR_USER\AppData\Local\zipeek\lan-gateway\exports
zipeek-cli gateway devices
zipeek-cli gateway revoke DEVICE_ID
```

Use your actual private interface address and a private absolute export directory. The first command remains running; omit `--pair-directory` on ordinary restarts to reuse existing grants. Import the sensitive document on Android through Settings > Services, using a trusted transfer channel. Keep the PC and phone on the same private LAN. Permit only the gateway TCP port, executable and local subnet on a trusted Private network profile. Never open the loopback inference port. Pairing does not enable other remote AI capabilities. See [remote providers](../architecture/modules/remote-ai-providers.md) for credential ownership, limits and remaining acceptance.
