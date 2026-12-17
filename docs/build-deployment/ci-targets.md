# CI and validation targets

The authoritative CI workflows are `.github/workflows/ci.yml` and `deploy-gh.yml` and `deploy-desktop.yml`; the authoritative local build tasks are in `Makefile.toml`. Historical release commands referring to `crates/web`, a package named `zipeek`, or `web/dist` should not be copied into new verification instructions.

## Local gates
Linux desktop remains an unaccepted source candidate. See [Linux desktop](linux-desktop.md) for the explicit host-only development path, platform asset preparation and remaining acceptance gates. The manual desktop release workflow includes an Ubuntu 24.04 x64 native packaging job; the ordinary validation workflow does not establish Linux native acceptance.


From the workspace root:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --exclude zipeek-web --all-targets -- -D warnings
cargo test --workspace --exclude zipeek-web
cargo check --target wasm32-unknown-unknown -p zipeek-web
cargo check -p zipeek-e2e --tests
cargo make e2e-full
```

For an explicit Pages artifact, run Trunk with `/zipeek/` as its public URL from `crates/zipeek-web/` after preparing vendor assets. Native/WASM compilation, Chrome interaction checks, and deployment-path verification are required; the legacy Node source-contract suite was removed in the historical source. For documentation-only tasks, validate local links and consistency with source, without claiming an unexecuted Rust gate.

## Evidence

The user reported successful E2E harness unit, accessibility and Browse suites on Windows on an earlier tree, as well as one earlier live model translation browser pass. The newest UUID translation integration and current full suite have not yet been accepted on that evidence. Read [CURRENT](../project-management/current.md) and [TESTING](../testing-quality/acceptance/testing.md) rather than reusing historical pass counts.
