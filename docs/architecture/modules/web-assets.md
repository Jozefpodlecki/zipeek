# Web asset lifecycle

## Ownership and boundaries

Hanzi stroke geometry belongs to the generated read-only dictionary. The generator's `data/hanzi-writer-source/` directory contains the pinned source index and original licence. `hanzi prepare` acquires and verifies the required original Git blobs in a bare object cache; source snapshots exclude that cache and the obsolete extracted corpus. No individual character JSON files or combined `hanzi-strokes/characters.json` web asset are produced. Writing and the stroke viewer query individual glyph references through the injected dictionary service.

The browser application consumes, but does not generate, local third-party runtime
assets. `zipeek-cli web` prepares these files explicitly. npm remains the only
installer for packages described by `crates/zipeek-web/package-lock.json`.
All web assets have one source root: `crates/zipeek-web/static/`. Trunk copies this root to the deployment root, so `static/vendor/duckdb` and `static/vendor/summary` are served as `vendor/duckdb/` and `vendor/summary/`. The repository-wide `docs/` source tree retains its separate copy directive. Watch/rebuild must not install dependencies or regenerate vendor assets.

Vendor fingerprints use sorted, unique, web-root-relative paths with forward slashes. This keeps verification identical for normal Windows paths and canonical verbatim paths used by native CLI workflows. Regenerate vendor assets through their preparation command when older fingerprints are reported stale.

Source-owned assets include `brand/`, `backgrounds/`, `landing/`, `courses/` and `practice/`. Generated domains include `vendor/`, `pedagogy-worker/`, `docs/`, `hanzi-strokes/`, `province-quest/`, dictionary bundle files and recorded audio. The archive's shared asset classification defaults to source-owned, excluding the explicit generated domains and generated file paths. Pack, extraction and installation use that same classification. Source-only directories present in the archive are restored transactionally; mixed directories are restored file by file to preserve generated files. An absent source directory is not removed merely because a checkpoint omitted it.

`courses/world.svg` stays in this static distribution, including the native desktop staging copy. Courses loads it asynchronously through the browser capability adapter when its map is mounted; it is never a Rust include, encoded string or WASM data segment. The shared static-asset client resolves validated relative asset paths against the document deployment base and provides default browser HTTP caching and same-URL conditional revalidation on retry. Docs uses the same GET transport. The V28 SVG remains byte-for-byte unchanged. Parsing/attachment validation and lifecycle ownership are specified in [Courses world](../../learning-practice/courses/unified-world.md).

The six original preset WebPs must be present in `static/backgrounds/`; `cargo make prepare-backgrounds` validates their format and updates the embedded first-paint image. Preserve the original assets rather than replacing them with a different palette.

## Commands (repository root)

| Task | Contract |
| --- | --- |
| `cargo make setup` | Locked npm install followed by preparation and verification |
| `cargo make web-install` | Run `npm ci --no-audit --no-fund` explicitly |
| `cargo make prepare-assets` | Prepare DuckDB/Arrow and Chart.js summary assets if stale |
| `cargo make prepare-duckdb` | Prepare only the pinned DuckDB-WASM/Arrow bundle |
| `cargo make prepare-summary` | Prepare only the pinned esbuild/Chart.js bundle |
| `cargo make verify-assets` | Read-only version, input hash, output hash and file checks |
| `cargo make web-dev` | Prepare or reuse vendor assets, regenerate Docs index and browser entry point, then serve with Trunk and open the default browser |

The `zipeek-cli` implementation is split across `web/inputs.rs` (locked module
inputs), `web/fingerprint.rs` (hashes and verification), `web/prepare.rs`
(staged preparation and publication), and `web/install.rs` (explicit npm install).
The parent `web/mod.rs` remains the CLI-facing API for these operations.

The `zipeek-cli` commands are also available as `cargo run -p zipeek-cli
--locked -- web <install|prepare|verify|prepare-duckdb|prepare-summary>`.

## Reproducibility and failure handling

Preparation checks installed npm package versions against the pinned manifests.
Rust invokes the installed esbuild executable directly, without project-owned JavaScript build scripts. The DuckDB browser ES module is bundled through the source-owned `vendor-src/duckdb.mjs` entry with its pinned Apache Arrow dependencies; the original Base WASM and worker are copied without modification. The Chart.js ES module is bundled directly from its installed package. Runtime bundles preserve vendor exports and legal comments. Bundled dependency licence and notice files are collected using the esbuild input manifest. The maintained DuckDB licence in `static/notices/` is the fallback for packages without that notice and is also used for the native desktop engine. No npm install is triggered during preparation or verification.

Each bundled JavaScript vendor directory contains a generated `.zipeek-prepared.json` stamp with a
preparation format identifier, source SHA-256 hashes (including the actual bundled module inputs and licence notices) and generated file hashes.
The stamp is created only after the staged output has been published. A matching
stamp allows a repeated prepare request to skip copying; verification never
updates the stamp. The prepared vendor directories and stamps are generated
output and must not be shipped as source archive inputs.

Generated files are prepared in temporary sibling directories; a failed build
leaves the previous published asset directory intact. Once preparation has
succeeded, the prepared directory replaces the old one. CI and Pages deployment
must explicitly prepare after `npm ci` and before invoking Trunk.

If dependencies are missing after unpacking, run `cargo make setup` from the root.
For missing or stale generated assets with existing `node_modules`, run `cargo make prepare-assets` (also a prerequisite of `web-dev`).
Do not use `cargo clean` to resolve missing JavaScript assets. Browser runtime
loading, worker lifetime, and dictionary database integrity remain owned by the
WASM database integration, not the vendor build step.

## DuckDB and Arrow interoperability

The generated `static/vendor/duckdb/duckdb-browser.mjs` contains the original DuckDB exports, its bundled Arrow dependency; learning IPC encoding now belongs to Rust and the source entry only re-exports the vendor module. The entry source participates in input fingerprints, so the previous prepared module is stale until regenerated. Rust dynamically loads this single module for dictionary access, personal storage and database probes. There is no separately loaded Arrow UMD script, custom initializer, global `Arrow` object or text replacement of vendor imports. The original worker and WASM filenames remain unchanged. Browser execution of the rebuilt bundle is pending verification.

## Practice progress creatures

The six source WebP illustrations live in `crates/zipeek-web/static/practice/` and have stable creature names: `dragon.webp`, `qilin.webp`, `phoenix.webp`, `white-tiger.webp`, `crane.webp`, and `deer.webp`. They are preserved by the CLI source archive unpacker alongside the authored Courses and brand assets. Trunk copies `static/` into the deployed site. The shared Practice progress component renders the corresponding `/practice/<creature>.webp` URL in root development or `/zipeek/practice/<creature>.webp` on GitHub Pages. Image bytes are never embedded in WASM and no Blob URLs are created.

All six progress assets use a landscape presentation and the existing Animato tween changes a left-to-right reveal. Jade uses a regenerated, right-facing Qilin in a low, extended gallop with a long horizontal tail. Its 2172×724 transparent source was exported to lossless WebP with identical alpha. The Jade frame uses a 4:1 presentation, capped at 28rem on mobile and 36rem on desktop, while retaining the existing header heights and contain sizing. The other preset illustrations retain their existing presentation. Asset preflight requires valid WebP headers and files, but does not impose an aspect ratio. Image decoding and asset responses are checked in the focused Chrome scenarios. Unpacker tests verify these authored assets are installed instead of skipped.

## Chart.js WASM interop

The pinned Chart.js/esbuild packaging remains in force. The CLI bundles the original `node_modules/chart.js/dist/chart.js` ES module into `static/vendor/summary/summary.mjs`. `zipeek-browser::charts` resolves that module against the document base URI, dynamically imports it through a narrow `wasm-bindgen(inline_js)` boundary, registers the chart components used by the application and invokes the exported `Chart` constructor. A Rust-owned `ChartInstance` wraps the chart and provides typed destruction and idempotent cleanup. There is no project-owned chart factory or vendor entrypoint script. Browser acceptance for both `/` and `/zipeek/` remains pending.

## application browser interop

AI configuration, Hanzi clipboard behavior and Recognize Hanzi canvas state are now owned by `zipeek-browser`. The recognition workspace uses typed Rust event handlers, a small `wasm-bindgen(inline_js)` theme observer adapter, and existing Yew DOM events for workspace status. The old `recognition_workspace.js`, AI config shim and unused clipboard shim are removed. Vendor bundling remains a build-only operation under D35; installed vendor modules are the inputs and the Rust CLI owns orchestration.

The Rust/WASM and browser acceptance gates for these changes are pending.

## Full local installation

`cargo make install` is the explicit all-assets setup entrypoint. It runs `setup-all`, regenerates/compresses/installs the dictionary using its verified native pipeline, fetches/audits/builds the pinned local AreaCity Province Quest geography, prepares the pedagogy Worker, and executes `preflight-deploy` after those dependencies complete. `cargo make geo-install` provides the geography-only sequence. `cargo make web-dev` prepares or reuses vendor assets before Trunk startup without database regeneration.

AreaCity boundary redistribution rights are unresolved. Geography generated by this installation is for local testing only until legal provenance and licensing acceptance is separately recorded. The asset-integrity audit does not certify legal redistribution. Network access and 7z/7zz are required on a cold geography setup; cached validated source data can be reused.

## Tauri frontend assets

`cargo run -p zipeek-cli -- desktop-frontend --prepare-only` verifies the shared Chart.js/background assets and generates `crates/zipeek-web/index.desktop.html` from the maintained browser HTML. It removes dictionary and manifest preload links and substitutes a single filtered `.desktop-assets/static` copy input. Shared Docs, styles, illustrations, notices, attribution, Hanzi assets and the pedagogy worker remain available. Desktop staging retains `static/vendor/summary` and excludes `static/vendor/duckdb` (DuckDB-WASM and Arrow). The native DuckDB licence is retained through the source-owned `static/notices/DUCKDB-LICENSE.txt`, which is copied with the shared assets. The generated HTML, staging and `dist-desktop` are ignored by Git and excluded from source snapshots.

`desktop-frontend` builds to `dist-desktop` at base `/`, `--release` produces release frontend assets, and `--serve` uses localhost:1421. The production output is checked for browser database artifacts. Restart the desktop frontend command after changing staged static inputs or browser HTML so those staged inputs are refreshed; Rust/CSS development continues through Trunk. The browser entry `index.web.html` is generated from the canonical `index.html` template by `cargo make web-frontend`. `cargo make web-dev` generates it before serving. CI and E2E also generate it before building. Restart `cargo make web-dev` after changing the canonical HTML template or installing an updated dictionary so the generated preload links are refreshed. The browser `dist` and `/zipeek/` build remain separate. Dictionary generation and npm installation remain explicit; `web-dev` runs fingerprint-based vendor preparation before Trunk, not during watch/rebuild.

Native dictionary bytes are staged separately under the Tauri `binaries/dictionary` resource path by `desktop-resources`, using the verified installed manifest. They are not copied into the desktop frontend. No DuckDB dependency or data migration is introduced.


## Recorded Mandarin audio

The optional local recorded-audio pipeline uses the [audio-cmn source](https://github.com/loqu8/audio-cmn), specifically `24k-abr/hsk` and `24k-abr/syllabs`. The reusable Git object module is shared with Hanzi Writer. `cargo make audio-build` automatically resolves the initial master commit, fetches its tree with a shallow blobless fetch, acquires the selected MP3 and README blobs in batches and records the commit in `target/audio-cmn/revision.txt`. Subsequent builds use that revision and fetch only missing objects. To select an explicit reviewed commit, run `cargo run --release -p zipeek-cli -- audio fetch --revision <full-commit-id>`. The initial source commit is not yet pinned in the repository because the authoring environment could not reach GitHub through Git.

After acquisition, `cargo make audio-build` reads the cached blobs, checks MP3 signatures, concatenates complete MP3 byte sequences in sorted Git-path order and deduplicates identical Git objects. The JSON index contains `format`, `mime`, `revision`, `byte_length`, separate `words` and `syllables` maps and a `word_readings` correspondence map derived from CC-CEDICT. Each clip is `[offset, length]`, in bytes. All distinct clips must form contiguous, non-overlapping ranges covering the archive. Duplicate ranges are allowed for identical recordings. Pinyin keys use numeric tones and `v` for `ü`. A single upstream leading underscore on a syllable filename (for example `cmn-_hm1.mp3`) is removed before key validation; word filenames are unchanged. Invalid remaining characters or tones and conflicting normalized keys are rejected. Recorded Hanzi audio does not itself establish a unique reading.

`cargo make audio-install` performs fetch, build and installation into `crates/zipeek-web/static/audio.data`, `audio-lookup.json` and `notices/audio-cmn.txt`. The cache and generated assets are excluded from source snapshots. Audio installation is explicit and optional during this WIP; ordinary Trunk rebuilds and the existing full installation task do not fetch recordings. Trunk publishes installed static assets at the configured base path.

The application loads the index when recorded pronunciation is requested and fetches the complete archive for a matched clip, caches the shared browser Blob, then slices individual ranges into playable MP3 object URLs. Concurrent requests share the in-flight download. Speech Settings offers an independent Recorded Mandarin audio preference and an explicit Check assets action. The check loads and validates the index and full archive length via the existing shared cache, displays lookup counts, size and source revision, and reports errors without changing the preference. Merely opening Settings or choosing Recorded does not download the archive. The check validates structure and length, not every MP3 decode. An explicit single-syllable reading uses its Pinyin clip in preference to an unverified Hanzi recording. A multi-syllable word may use its original complete recording if its normalized reading uniquely matches CC-CEDICT; otherwise known syllables can be played sequentially. Sequences of isolated syllables are not equivalent to natural connected speech. Missing, malformed or unavailable audio falls back to the existing speech service. Cancellation and request-generation checks prevent obsolete requests from starting playback after a newer request. HTTP range fetching and persistent offline caching beyond normal browser caching are not implemented.

The recordings remain separately licensed from Zipeek application code. The upstream README credits Chen Wang (syllables), Yue Tan (HSK), Hugo Lopez and Nicolas Vion and declares CC BY-SA; the installed notice preserves the exact upstream README and revision. Confirm the precise collection licence versions and redistribution requirements before public deployment. Reading correspondence carries CC-CEDICT attribution and CC BY-SA 4.0. The source handoff includes no recordings. The actual upstream corpus, native Rust/WASM compilation and browser playback remain unverified in R796.

### Pedagogy worker library

`cargo make pedagogy-worker` invokes `zipeek-cli build pedagogy-worker`. The CLI builds the WASM-only `zipeek-pedagogy-worker` library with `cargo build --release --target wasm32-unknown-unknown -p zipeek-pedagogy-worker --lib`, then runs the pinned `wasm-bindgen` CLI over `target/wasm32-unknown-unknown/release/zipeek_pedagogy_worker.wasm`. It publishes the generated `pedagogy_wasm.js`, `pedagogy_wasm_bg.wasm` and their declarations in `crates/zipeek-web/static/pedagogy-worker/`. The browser adapter constructs a Blob module containing only an absolute import of the generated bindings and `await init()`, then starts a module worker from its object URL. No bootstrap file is published. Rust installs the message listener and publishes readiness from `#[wasm_bindgen(start)]`; the browser client waits for readiness within the request timeout. The raw Cargo WASM is not the deployable artifact. The explicit web/desktop build tasks and CI regenerate the worker assets. Native workspace checks exclude the WASM-only worker and browser crates; the worker has a separate WASM check.

The worker uses the shared unversioned typed wire contract with numeric request identifiers. Rust owns connection lifecycle, readiness and per-request one-shot channels. The startup object URL is retained until readiness, failure or disposal, then revoked. The static directory is generated output; rebuild the bindings after updating the source. Deployments with Content Security Policy must permit Blob workers (`worker-src 'self' blob:`) and the generated module and WASM resources.

The web-dev task passes `--open` to Trunk; ordinary Trunk invocations retain `open = false`. The development server permits same-origin and Blob workers using `Content-Security-Policy: worker-src 'self' blob:;`. Production hosts that configure CSP must supply their own compatible worker policy.

## First-visit panorama

`crates/zipeek-web/static/landing/panorama.webp` is authored landing/onboarding artwork (not a generated dictionary or vendor asset). Trunk copies it to `landing/panorama.webp` relative to the application base. Preserve it in source handoffs. The foreground and Hanzi are rendered separately by Yew using Tailwind utilities; the breathing animation uses an inline Tailwind theme token and shared keyframes. Deployment preflight validates that the panorama exists and has a valid WebP header.

### Local fonts

The pinned Fontsource npm packages provide Inter Variable, Roboto Variable, Oswald Variable, Cormorant Garamond (600) and Ma Shan Zheng. `web prepare` copies the original selected CSS, referenced WOFF2/WOFF files and package licences to `static/vendor/fonts/`. Preparation checks the installed package version and compares source and destination hashes, replacing the directory only when needed. Both browser and desktop verification check those generated assets. Font files are not included in source archives. The canonical HTML references only same-origin font stylesheets. After changing font package dependencies, regenerate the npm lockfile explicitly before `cargo make setup`.

The Jade Practice Qilin is an approved regenerated transparent WebP at 1774×887 (2:1). Its progress frame uses the matching aspect ratio; the rail height and other preset illustrations are unchanged.
