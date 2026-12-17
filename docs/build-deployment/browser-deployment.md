# Standalone browser and GitHub Pages deployment

The browser target is Rust WASM with Trunk-generated static assets. It does not install a Tauri host or native inference sidecars. Browser persistence is origin-scoped; changing scheme, hostname or port can expose a different store. Back up personal data before changing origins. Local HTTPS certificate management belongs to [CI and local HTTPS](ci.md).

## Standalone static build

Prepare the approved dictionary and pinned toolchain first. From the workspace root:

```sh
cargo make setup
cargo make pedagogy-worker
cargo make docs
cargo run --locked -p zipeek-cli -- build verify-assets --require-worker
cargo make web-frontend
cd crates/zipeek-web
trunk build index.web.html --html-output index.html --release --public-url /
```

Publish the complete `crates/zipeek-web/dist/` tree to the root of the chosen static origin. For a subpath build, use its actual public URL; GitHub Pages uses `/zipeek/`. Do not copy only HTML or reuse a bundle built for a different base. Serve WASM with the correct MIME type and verify worker, dictionary, vendor and Docs asset requests. Trunk's development headers are not production hosting configuration; verify secure context, worker isolation and browser capability behaviour on the deployed origin. `cargo make web-dev` is local HTTPS development, not a production server.

## GitHub Pages release

`.github/workflows/ci.yml` calls `deploy-gh.yml` only after validate and browser jobs succeed on master outside pull requests. Configure repository Pages publishing via Actions, the github-pages environment and the approved dictionary variables `ZIPEEK_DICTIONARY_RUN_ID` and `ZIPEEK_DICTIONARY_MANIFEST_SHA256`. The reusable workflow installs that candidate, prepares vendor assets, builds the worker and Docs, verifies assets, generates HTML and runs Trunk with `--public-url /zipeek/`. It uploads the complete dist directory; the deployment job uses Pages/OIDC permissions. Inspect the run and its deployment URL before declaring success.

The separate `deploy.yml` is also a reusable workflow but has no caller in the inspected workflows and does not install the approved dictionary candidate. It is not the canonical release path; do not use it to bypass the validation gate. Removal or modification of workflows is outside this documentation-only batch.

## Browser acceptance

Verify both root and Pages base paths, fresh and cached loads, direct Docs links, search, worker startup, dictionary retrieval, persistence, service availability and actionable errors. Check actual response status, MIME types and browser console/network diagnostics. Optional local services require runtime CORS and secure-context checks. Do not claim production hosting headers or browser compatibility from a successful local Trunk build. See [common release gates](deployment-targets.md).
