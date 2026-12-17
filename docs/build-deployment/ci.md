# CI and deployment

Local commands and prerequisites live in [testing/TESTING.md](../testing-quality/acceptance/testing.md).
A16 implements the workflow migration on 2026-10-28. Configuration and local
validation are recorded here; GitHub-hosted execution is not claimed by a local run.

A10 adds exact chart.js 4.6.1 and dev-only esbuild 0.28.2 under D35.
CI runs locked npm installation, then `cargo run -p zipeek-cli -- web prepare`
to prepare DuckDB/Arrow and the tree-shaken summary bundle with licenses.
Trunk never regenerates these files on each Yew rebuild. Both root/Pages
Chrome builds and the standalone Pages gate consume prepared vendor files.

## Local HTTPS development

The Rust CLI owns development certificate generation; there is no mkcert, PowerShell certificate script, or build-time trust-store modification. `cargo make prepare-certificates` calls `zipeek-cli web certificates prepare`. Both `web-dev` and `desktop-dev` depend on it. Trunk binds to IPv4 loopback and serves HTTPS on port 1420 (browser) or 1421 (desktop development); Tauri's development URL uses HTTPS too. The six development security headers apply only to Trunk serve, not production hosting.

On Windows, run `cargo make trust-certificates` once to explicitly install the CA in the current user's Root certificate store. This prints its SHA-256 fingerprint, validates the matching CA key, certificate signature and permitted names, and uses native certificate-store APIs. Normal builds never install or remove trusted roots. `cargo make remove-certificate-trust` removes only the exact local CA certificate. Non-Windows platforms can generate certificates, but trust management is manual using the CA path printed by the CLI.

The development CA certificate and private key are stored in the user's local data directory (`%LOCALAPPDATA%/zipeek/development-ca` on Windows, `$XDG_DATA_HOME/zipeek/development-ca` or `~/.local/share/zipeek/development-ca` on Linux, `~/Library/Application Support/zipeek/development-ca` on macOS). They are intentionally outside the checkout and Cargo target tree so cleaning or unpacking does not silently discard the trusted CA identity. The leaf PEM certificate and private key are generated under `target/certificates/` and excluded from source packaging and deployment. Keep private keys accessible only to the development account; they are not for production. Unix private files are created with mode 0600; Windows relies on the user profile and checkout ACLs.

The CA expires after 365 days and includes DNS/IP name constraints for localhost and the two loopback addresses; the CLI issues only local TLS server certificates. Trust anchors may be treated differently by platform validators, so these constraints are not a substitute for protecting the signing key. Leaf certificates last up to 90 days, with SANs `localhost`, `127.0.0.1`, and `::1`. Preparation verifies the issuer signature, matching key, validity, SANs and server-auth usage before reuse and renews a leaf within seven days of expiry. It does not silently replace an incomplete, invalid or expiring CA. Before replacing an expired or expiring CA, remove its trust, delete the local CA directory printed by the CLI, prepare again and explicitly trust the new CA. If the original certificate is lost, remove the old trusted root manually using its recorded fingerprint.

HTTP and HTTPS are distinct origins. Existing OPFS, IndexedDB and localStorage from HTTP development do not automatically carry over; preserve existing data with the application's export/backup workflow before switching. The existing optional services still run on their own loopback HTTP endpoints. Exact HTTPS development origins are now accepted where relevant; browser mixed-content, local-network access, CORS, COEP and WebSocket behavior still need runtime verification. Production Pages serving and the E2E harness's independently managed HTTP static server are not changed by local certificate preparation.

## Clean-checkout input provisioning

The successful WSL development launch does not establish CI or Linux package acceptance. See [Linux desktop](linux-desktop.md) for the actual native setup and [dictionary sources](../dictionary-data/schema/sources.md) for the explicit Git exceptions and acquisition policy. A clean checkout must receive the exact current CC-CEDICT snapshot (the live export can change) and an authorised private idiom input before compiler/generator invocations or Rust tests that embed the raw source. `prepare-cedict` rejects a different hash; Kaikki is optional and must not be downloaded by normal CI. Current GitHub workflows do not yet provision the immutable CC-CEDICT archive or private idiom source. Do not publish a dictionary containing unapproved material. Separate expensive inference builds from desktop host packaging only after an approved distribution design.

## Entry points and validation

Both Windows jobs bootstrap the release CLI and install an approved dictionary candidate using `ZIPEEK_DICTIONARY_RUN_ID` and `ZIPEEK_DICTIONARY_MANIFEST_SHA256` repository variables. The validate job prepares pinned reference sources with `dictionary prepare --reference-only`, installs wasm-bindgen CLI 0.2.130, builds the pedagogy worker and prepares native DuckDB. The separate E2E job runs selected Rust browser suites serially. These declarations do not establish successful CI execution.

.github/workflows/ci.yml handles pushes to master, pull requests and manual runs.
Its Windows validate job selects Rust 1.100.1 with rustfmt, Clippy and the wasm32
target, Node 22 and the existing Trunk installation action. It verifies installed
Chrome, prints tool versions and installs web assets from crates/zipeek-web/ using
npm ci --ignore-scripts, then runs explicit Rust CLI vendor preparation before any Trunk build or browser test.

The current `.github/workflows/ci.yml` does **not** run the retired Node source-contract suites. Its Windows validation job installs locked npm browser assets, prepares vendor assets through the Rust CLI, runs Rust formatting, Clippy and locked workspace tests, checks the AI client and web WASM targets, builds documentation and builds the `/zipeek/` Trunk bundle. Rust/Chrome E2E coverage is exercised by configured Rust test targets; successful source inspection is not a substitute for execution. D36 permits focused local validation for routine work; it does not change the current workflow:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --exclude zipeek-web --exclude zipeek-pedagogy-worker --exclude zipeek-browser --exclude zipeek-ai-server --exclude zipeek-image-server --exclude zipeek-tts-stt --all-targets --locked -- -D warnings
cargo test --workspace --exclude zipeek-web --exclude zipeek-pedagogy-worker --exclude zipeek-browser --exclude zipeek-ai-server --exclude zipeek-image-server --exclude zipeek-tts-stt --locked --no-fail-fast
cargo check --target wasm32-unknown-unknown -p zipeek-web --locked
```

```powershell
# From crates/zipeek-web/
cargo run --manifest-path ../../Cargo.toml -p zipeek-cli -- build web-frontend
trunk build index.web.html --html-output index.html --public-url /zipeek/
```

Workspace tests include the owned root and Pages Chrome suites. Each harness
build uses its own directory and dynamic server ports. Trunk must serve HTTP
200 before Chrome starts; a regression fixture covers initial 404 responses.
No external server or
separate ChromeDriver setup is used. Thirtyfour manages its matching driver.
The GitHub Windows image supplies installed Chrome; the prerequisite check fails
explicitly if it is absent. See the official
[runner image inventory](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md).
Network/cache access is needed for managed driver and pinned native neo prebuilt
library downloads, in addition to Rust/npm/Trunk tool setup. The neo revision's
own .duckdb-release selects native v2.0.0; do not substitute a runner DuckDB.
Existing native tests enforce that engine and v2.0.0 storage compatibility.

## Validation-gated Pages

Only a non-PR master run with successful validate and browser jobs calls the local reusable
.github/workflows/deploy-gh.yml. Other-branch manual runs validate without deploying.
Manual deployment starts from the CI workflow on master. deploy-gh.yml has only a
workflow_call trigger, preventing an independent push/manual path from bypassing
validation or testing a different commit. Local reusable calls use the caller's
checkout context; see [GitHub reusable workflows](https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows).

The reusable Ubuntu build installs Rust 1.100.1/wasm32, cargo-make, matching wasm-bindgen-cli
0.2.130, the existing Trunk selection and Node 22. It installs locked npm assets
from crates/zipeek-web/, bootstraps the release CLI and installs the approved dictionary, then runs:

```sh
cargo run --manifest-path ../../Cargo.toml -p zipeek-cli -- build web-frontend
trunk build index.web.html --html-output index.html --release --public-url /zipeek/
```

That command runs from crates/zipeek-web/. Trunk handles the pinned Tailwind tool and copies already prepared
DuckDB and summary assets; no vendor preparation hook or DB generation runs. actions/upload-pages-artifact@v3 uploads crates/zipeek-web/dist/.
The dependent deploy job uses actions/deploy-pages@v4 and the github-pages
environment, publishing its page_url output. Existing repository Pages publishing
must be configured for GitHub Actions; this change does not modify remote settings.
A separate configure-pages step is unnecessary for the explicitly configured
Trunk public URL and existing Pages site. Deployment permissions, environment and
build dependency follow [GitHub's custom workflow requirements](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages).

PR validation has contents: read and actions: read only. The caller Pages job grants contents: read,
pages: write and id-token: write to the reusable call; its deployment job requests
only Pages/OIDC writes. A PR cannot enter that job. Validate has a 45-minute bound,
Pages release build 60 minutes and deploy 10 minutes. Superseded PR validation can cancel;
master validation and an active Pages deployment are not cancelled by a newer run.
The Pages concurrency group serializes active deployments using GitHub's normal
pending-run handling.

## Caches and tool selections

Cargo caches registry/Git sources and selected target build directories, keyed by OS, Rust 1.100.1, the
root Cargo.lock, workspace manifests, rust-toolchain.toml, crates/zipeek-web/Trunk.toml and web
package lock. Pages release uses a separate key. Cargo executables are not cached:
restoring old binaries must not replace selected tools. setup-node caches npm's
package cache using crates/zipeek-web/package-lock.json; node_modules and vendor outputs are installed/prepared explicitly before Trunk;
dist output is rebuilt by Trunk.

Existing action versions are retained: checkout v6, CI cache v5, Pages cache v4,
setup-node v4, trunk-action v0.5.0, upload-pages-artifact v3 and deploy-pages v4.
No new package, Cargo feature or action version is introduced. Rust is corrected
to the approved 1.100.1. Trunk is pinned to 0.22.0, the previously documented local version. CI and the local release gate additionally lint the three browser-targeted packages together on wasm32 with warnings denied. Execution of the new gate remains unverified.

## Tooling advisory review

The preserved lockfile contains picomatch 2.3.1 through micromatch. The original
A06 audit and the A16 locked npm install report one high-severity dependency.
The reviewed upstream advisories cover
[extglob ReDoS](https://github.com/advisories/GHSA-c2c7-rcm5-vvqj) and
[POSIX character-class method injection](https://github.com/advisories/GHSA-3v7f-55p6-f55p),
with 2.3.2 as the patched 2.x release. These concern processing attacker-controlled
glob patterns; here the dependency belongs to build tooling, not browser search
input. PR source is already executable build input. Under [D33](../project-management/decisions/process-and-infra.md#d33-accept-build-tool-picomatch-advisories),
the user accepts both advisories under that build-tool-only input condition.
Do not add an override, run npm audit fix or refresh the lockfile for them.
Reassess if untrusted application patterns reach this dependency. Acceptance is
not remediation; audit output may persist. An independently approved future
Trunk/Tailwind upgrade may bring a fixed version naturally. A39 is retired.

## Validation limits

Local checks cover YAML structure, triggers/permissions/needs, cache/input paths,
gate commands, all five actual code gates and the release artifact contents.
Root/Pages Chrome run locally. The Actions service, fresh hosted Windows/Ubuntu
images, remote permissions/environment approval and actual Pages publication
cannot be exercised by this workspace. No push, dispatch, remote setting change
or deployment was performed. Confirm the first hosted run after these changes
are committed/pushed; do not describe local success as a hosted deployment.

## Release ZIP installation

For numbered hand-off ZIPs accepted by the legacy PowerShell `unpack.ps1`,
use `zipeek-R<number>-<description>-YYYYMMDD.zip`. The native Rust CLI
uses `target/zipeek-source-<version>-<UTC-timestamp>.zip` for pack snapshots. See
[RELEASE_NAMING.md](release-naming.md) for the distinction and checks.


The supported `unpack.ps1` mirrors `crates/*/src`, `docs`, and `scripts` as **managed directories**. Each old directory is moved into `.unpack-backups` before the new release copy is installed; this removes retired source, release-note, and script files. It preserves `.git`, target caches, and local configuration outside these managed directories. Installing this release using an older unpacker that only mirrors `src` will **leave old docs/scripts behind**. Replace your local unpacker with the version included in the historical source once. The installer itself is excluded from installation to avoid overwriting the running script.

### Release-mode browser diagnostics and E2E

Ordinary browser releases include the optional-to-build-out debugger deterrent
specified in [Rust/WASM interop](../architecture/modules/rust-wasm-interop.md).
Debug builds exclude it. The E2E harness explicitly passes
`--features release-e2e` to Trunk, including if its build profile is changed to
release. For a local release-mode diagnostic build, use the same feature:

```sh
trunk build index.web.html --html-output index.html --release --features release-e2e
```

Production Pages deployment does not set this feature. The exclusion is a
build configuration, not a user setting or an application URL switch.

## Desktop release candidates

`.github/workflows/deploy-desktop.yml` is independent of Pages. It is manually dispatched with an existing desktop release tag, an approved dictionary candidate artifact run ID, and the SHA-256 of its `hanzi.manifest.json`. The matrix uses Windows x64 MSVC (MSI and NSIS) and Ubuntu 24.04 x64 GNU (deb and AppImage). Each runner installs pinned Rust, wasm-bindgen, Trunk, cargo-make, Tauri CLI and native prerequisites, bootstraps `cargo make release-cli-build`, installs the same approved dictionary, prepares assets, and runs `cargo make desktop-build`. The matrix never builds standalone inference servers. The final `desktop-release` environment job waits for both builds, downloads installers, checks all four package formats exist, and creates a **draft** release on the existing tag. Configure environment protection in GitHub; this code cannot configure repository settings. Do not publish the draft until native installation, licence clearance and signed updater artifacts/latest.json have been verified. Separate inference distribution is intentionally not published through the desktop latest-release channel.

The optional local Windows with-services packaging profile is described in [development commands](commands.md#optional-windows-distribution-with-services). It is not selected by the existing desktop workflow. Standard CI must remain independent of CUDA compilation. A future approved CI variant should consume authenticated, pinned service artifacts with verified runtime closure and licence clearance; do not publish local candidate bundles or introduce ambiguous updater assets.

### Approved dictionary input for CI and Pages

Release operators must supply an existing, approved `dictionary-candidate` Actions artifact from this repository. It must contain the complete output of a verified compressed candidate (the contents of `target/db-workflow/generated/candidate-*`, not its enclosing directory), including `hanzi.manifest.json`, the uncompressed and compressed database, INPUTS.toml, diagnostics, attribution and notices. Publish that artifact only after confirming its redistribution rights; no private raw inputs or unapproved generated content belong in public Actions artifacts. A trusted candidate-producing workflow is still to be configured. Record its run ID and the SHA-256 of its exact manifest in repository variables `ZIPEEK_DICTIONARY_RUN_ID` and `ZIPEEK_DICTIONARY_MANIFEST_SHA256` for validation and Pages. Desktop dispatch takes equivalent explicit inputs. The prebuilt CLI `db-install-approved --run-id ... --manifest-sha256 ...` invokes GitHub CLI (`gh`) to download only the selected artifact, checks the exact manifest hash and calls the existing Rust installation implementation directly. It does not change the local latest-candidate pointer. The installer verifies every listed artifact and the generator manifest against the checkout. No standalone PowerShell script is used. After moving the HSK notices, generate and approve a fresh candidate matching the new generator manifest; the old `INPUTS.toml` cannot pass the existing exact-manifest guard. A missing/expired artifact or mismatched pin fails closed. This replaces an implicit assumption that ignored database files are present in a clean runner. Artifact retention must be managed; a future immutable approved dictionary release channel can replace this mechanism. Do not publish an unapproved idiom corpus. Ordinary CI excludes the three standalone CUDA server package roots while retaining their protocol/mock consumer dependency edges. Dedicated service validation, private raw-input fixture provisioning and actual release acceptance remain outstanding. Neither matrix packages nor GitHub-hosted execution have been verified yet.

## Independent inference service release candidates

`deploy-services.yml` is manually dispatched from the protected master workflow with one service (`ai`, `image`, or `speech`), an independent version and an existing protected source tag. It resolves the tag to one immutable commit for both native builds. Unlike the host matrix, this matrix runs on explicitly provisioned self-hosted x64 Windows and Linux runners labelled `zipeek-cuda`. Configure the `service-build` environment and protect the allowed source tags and workflow branch before enabling these runners. Do not expose self-hosted runners to pull-request or untrusted code. Each runner needs Git/Bash, the platform native compiler/linker, compatible CUDA toolkit and GPU/driver, rustup, and sufficient persistent disk; Linux baseline compatibility and exact CUDA requirements must be verified. The workflow checks `nvcc` and `nvidia-smi`, bootstraps the release CLI, then compiles **only the selected service** with `cargo build --release --locked --target ... -p ...` using its separate persistent `CARGO_TARGET_DIR` under the runner tool cache. Cargo registry/Git and target caches are reusable; rebuild the cache when incompatible CUDA/toolchain/architecture settings change. No service code is compiled by the desktop release workflow.

The Rust `service-package` command produces a versioned `*.tar.gz` candidate on both platforms with a root service manifest, executable size and SHA-256, source commit, target, CUDA backend, executable, and project licence. Both platforms use the same tar/gzip format to simplify future extraction; Linux executable mode is explicit. An external `.sha256` sidecar covers the archive. These are executable **candidates**, not self-contained redistributable services: CUDA/runtime DLLs/shared libraries, third-party notices, executable signing, eSpeak resources, model assets, protocol compatibility and actual inference must still be validated before publication. No production executable downloader or trusted signed package catalogue is implemented. The build jobs do not receive the release repository token.

Once both builds succeed, a hosted `service-release` environment job verifies both archive digests and creates a **draft** in a separately configured distribution repository. Set `ZIPEEK_SERVICE_RELEASE_REPOSITORY` to that repository's `owner/name` and `ZIPEEK_SERVICE_RELEASE_TOKEN` to a scoped token with release/content write access there; configure environment approvals. The workflow rejects the desktop source repository as a release destination, protecting the existing Tauri `releases/latest/download/latest.json` channel. It creates tags `service-<kind>-v<version>` independently of desktop releases. It never publishes drafts automatically. A release operator must check licence/runtime dependencies, sign trusted release metadata and verify both packages before publication. Actual runner provisioning, CUDA builds, package compatibility, publication and application installation remain unverified.
