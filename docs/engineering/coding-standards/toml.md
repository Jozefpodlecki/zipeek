# Toml coding standards

## Cargo dependency version requirements

- Use ordinary semver requirements without a leading equals sign. For example, write `sha2 = { version = "0.11.1" }`, not `sha2 = { version = "=0.11.1" }`.
- Preserve the checked-in root `Cargo.lock` and run native checks with `--locked`. A plain version requirement does not waive the locked resolution or approved version-change controls.
- Exact immutable source revisions such as a reviewed Git `rev` are separate provenance contracts and must remain intact.

### Build workflow ownership

- The repository root has no `scripts/` directory. Do not add Node.js or Python workflow wrappers; implement native orchestration in `zipeek-cli`, use Rust tests for regression coverage, and declare build prerequisites in `Makefile.toml`.
- The source archive pack/unpack tasks invoke the existing CLI binary and must not silently spawn Cargo. Do not maintain a separate `crates/zipeek-web/scripts/` directory. Use installed npm packages as vendor bundle inputs, invoke the pinned bundler from the CLI, and implement application-specific interoperability in Rust. Retain required third-party notices.

