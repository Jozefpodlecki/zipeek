# Browser vendor asset lifecycle

## Ownership and boundaries

Hanzi stroke geometry belongs to the generated read-only dictionary. The generator's `data/hanzi-writer-source/` directory contains the pinned source index and original licence. `hanzi prepare` acquires and verifies the required original Git blobs in a bare object cache; source snapshots exclude that cache and the obsolete extracted corpus. No individual character JSON files or combined `hanzi-strokes/characters.json` web asset are produced. Writing and the stroke viewer query individual glyph references through the injected dictionary service.

The browser application consumes, but does not generate, local third-party runtime
assets. `zipeek-cli web` prepares these files explicitly. npm remains the only
installer for packages described by `crates/zipeek-web/package-lock.json`.
Trunk copies the prepared `vendor/` directory into the site; its watch/rebuild
pipeline must not install dependencies or regenerate vendor assets.

## Commands (repository root)

| Task | Contract |
| --- | --- |
| `cargo make setup` | Locked npm install followed by preparation and verification |
| `cargo make web-install` | Run `npm ci --no-audit --no-fund` explicitly |
| `cargo make prepare-assets` | Prepare DuckDB/Arrow and Chart.js summary assets if stale |
| `cargo make prepare-duckdb` | Prepare only the pinned DuckDB-WASM/Arrow bundle |
| `cargo make prepare-summary` | Prepare only the pinned esbuild/Chart.js bundle |
| `cargo make verify-assets` | Read-only version, input hash, output hash and file checks |
| `cargo make web-dev` | Verify vendor assets, regenerate Docs index and browser entry point, then serve with Trunk and open the default browser |

The `zipeek-cli` implementation is split across `web/inputs.rs` (locked module
inputs), `web/fingerprint.rs` (hashes and verification), `web/prepare.rs`
(staged preparation and publication), and `web/install.rs` (explicit npm install).
The parent `web.rs` remains the CLI-facing API for these operations.

The `zipeek-cli` commands are also available as `cargo run -p zipeek-cli
--locked -- web <install|prepare|verify|prepare-duckdb|prepare-summary>`.

## Reproducibility and failure handling

Preparation checks installed npm package versions against the currently pinned
manifest values. For DuckDB, Rust copies the Base WASM and worker, rewrites all bare
Apache Arrow module imports (the pinned DuckDB build may contain more than one), and copies the approved local Arrow adapter and
license/notice files. For the summary bundle, Rust invokes the pinned esbuild
script only during explicit preparation. No npm install is triggered during
preparation or verification.

Each vendor directory contains a generated `.zipeek-prepared.json` stamp with a
preparation format version, source SHA-256 hashes and generated file hashes.
The stamp is created only after the staged output has been published. A matching
stamp allows a repeated prepare request to skip copying; verification never
updates the stamp. The prepared vendor directories and stamps are generated
output and must not be shipped as source archive inputs.

Generated files are prepared in temporary sibling directories; a failed build
leaves the previous published asset directory intact. Once preparation has
succeeded, the prepared directory replaces the old one. CI and Pages deployment
must explicitly prepare after `npm ci` and before invoking Trunk.

If verification fails after unpacking, run `cargo make setup` from the root.
For a stale input with existing `node_modules`, run `cargo make prepare-assets`.
Do not use `cargo clean` to resolve missing JavaScript assets. Browser runtime
loading, worker lifetime, and dictionary database integrity remain owned by the
WASM database integration, not the vendor build step.

## DuckDB Arrow import regression

The installed `@duckdb/duckdb-wasm@1.33.1-dev114.0` may expose two `from`
references to `apache-arrow`. Asset preparation must rewrite **every** matching
import specifier to `./arrow.mjs` rather than requiring exactly one occurrence.
Zero matching references remain a hard error because that suggests upstream
module output changed incompatibly. This is a vendor preparation check, not a
request to remove imports or reinstall packages.

## Practice progress creatures

The six source WebP illustrations live in `crates/zipeek-web/static/practice/` and have stable creature names: `dragon.webp`, `qilin.webp`, `phoenix.webp`, `white-tiger.webp`, `crane.webp`, and `deer.webp`. They are preserved by the CLI source archive unpacker alongside the authored Courses and brand assets. Trunk copies `static/` into the deployed site. The shared Practice progress component renders the corresponding `/practice/<creature>.webp` URL in root development or `/zipeek/practice/<creature>.webp` on GitHub Pages. Image bytes are never embedded in WASM and no Blob URLs are created.

All six progress assets now use a landscape presentation and the existing Animato tween changes a left-to-right reveal. The phoenix and qilin files were rotated 90 degrees clockwise without additional lossy encoding. Asset preflight requires valid WebP headers and files, but does not impose an aspect ratio. Image decoding and asset responses are checked in the focused Chrome scenarios. Unpacker tests verify these authored assets are installed instead of skipped.

## retained Chart.js through a typed Rust boundary

D35 and the pinned Chart.js/esbuild build-only packaging remain in force. `scripts/summary.mjs` now exports only a minimal Chart constructor after importing/registering Chart, DoughnutController and ArcElement. `zipeek-browser::charts` resolves the prepared local module. The Rust `src/services/charts.rs` owns summary/course ring datasets, options and an opaque ChartInstance with idempotent destruction.

The previous `course_charts.js` and `summary.js` wrappers had no active Rust callers and are removed. No live Yew components mount the new chart handle yet. D35 numeric counters, reduced-motion transitions and async unmount lifecycle require an integrated frontend implementation and browser review before being called complete.

## Chart.js WASM interop
The pinned Chart.js bundle remains built from `crates/zipeek-web/scripts/summary.mjs` using the existing explicit preparation pipeline. `zipeek-browser::charts` resolves `vendor/summary/summary.mjs` against the document base URI and uses a narrow `wasm-bindgen(inline_js)` dynamic import before constructing Chart.js through its exported factory. A Rust `ChartInstance` newtype owns `destroy` and cleanup. `zipeek-web::services::charts` owns summary/course-specific datasets and presentation options. The old `chart_bridge.js` shim has been removed. Browser acceptance for both `/` and `/zipeek/` remains pending.

## application browser interop

AI configuration, Hanzi clipboard behavior and Recognize Hanzi canvas state are now owned by `zipeek-browser`. The recognition workspace uses typed Rust event handlers, a small `wasm-bindgen(inline_js)` theme observer adapter, and existing Yew DOM events for workspace status. The old `recognition_workspace.js`, AI config shim and unused clipboard shim are removed. The Chart.js vendor entrypoint, esbuild bundle generation, and Node asset tooling remain build-only resources under D35.

The Rust/WASM and browser acceptance gates for these changes are pending.

## Full local installation

`cargo make install` is the explicit all-assets setup entrypoint. It runs `setup-all`, regenerates/compresses/installs the dictionary using its verified native pipeline, fetches/audits/builds the pinned local AreaCity Province Quest geography, prepares the pedagogy Worker, and executes `preflight-deploy` after those dependencies complete. `cargo make geo-install` provides the geography-only sequence. `cargo make web-dev` remains the vendor verification and Trunk startup path without database regeneration.

AreaCity boundary redistribution rights are unresolved. Geography generated by this installation is for local testing only until legal provenance and licensing acceptance is separately recorded. The asset-integrity audit does not certify legal redistribution. Network access and 7z/7zz are required on a cold geography setup; cached validated source data can be reused.

## Tauri frontend assets

`cargo run -p zipeek-cli -- desktop-frontend --prepare-only` verifies the shared Chart.js/background assets and generates `crates/zipeek-web/index.desktop.html` from the maintained browser HTML. It removes dictionary and manifest preload links and substitutes filtered `.desktop-assets/static` and `.desktop-assets/vendor` copy inputs. Shared Docs, styles, illustrations, notices, attribution, Hanzi assets and the pedagogy worker remain available. Desktop vendor staging includes Chart.js, excluding DuckDB-WASM and Arrow. The native DuckDB license is copied independently from the maintained `scripts/duckdb-LICENSE.txt` to `notices/DUCKDB-LICENSE.txt`. The generated HTML, staging and `dist-desktop` are ignored by Git and excluded from source snapshots.

`desktop-frontend` builds to `dist-desktop` at base `/`, `--release` produces release frontend assets, and `--serve` uses localhost:1421. The production output is checked for browser database artifacts. Restart the desktop frontend command after changing staged static/vendor inputs or browser HTML so those staged inputs are refreshed; Rust/CSS development continues through Trunk. The browser entry `index.web.html` is generated from the canonical `index.html` template by `cargo make web-frontend`. `cargo make web-dev` generates it before serving. CI and E2E also generate it before building. Restart `cargo make web-dev` after changing the canonical HTML template or installing an updated dictionary so the generated preload links are refreshed. The browser `dist` and `/zipeek/` build remain separate. Dictionary generation and vendor preparation remain explicit, never implicit build operations.

Native dictionary bytes are staged separately under the Tauri `binaries/dictionary` resource path by `desktop-sidecars`, using the verified installed manifest. They are not copied into the desktop frontend. No DuckDB dependency or data migration is introduced.


## Recorded Mandarin audio

The optional local recorded-audio pipeline uses the [audio-cmn source](https://github.com/loqu8/audio-cmn), specifically `24k-abr/hsk` and `24k-abr/syllabs`. The reusable Git object module is shared with Hanzi Writer. `cargo make audio-build` automatically resolves the initial master commit, fetches its tree with a shallow blobless fetch, acquires the selected MP3 and README blobs in batches and records the commit in `target/audio-cmn/revision.txt`. Subsequent builds use that revision and fetch only missing objects. To select an explicit reviewed commit, run `cargo run --release -p zipeek-cli -- audio fetch --revision <full-commit-id>`. The initial source commit is not yet pinned in the repository because the authoring environment could not reach GitHub through Git.

After acquisition, `cargo make audio-build` reads the cached blobs, checks MP3 signatures, concatenates complete MP3 byte sequences in sorted Git-path order and deduplicates identical Git objects. The JSON index contains `format`, `mime`, `revision`, `byte_length`, separate `words` and `syllables` maps and a `word_readings` correspondence map derived from CC-CEDICT. Each clip is `[offset, length]`, in bytes. All distinct clips must form contiguous, non-overlapping ranges covering the archive. Duplicate ranges are allowed for identical recordings. Pinyin keys use numeric tones and `v` for `ü`. Recorded Hanzi audio does not itself establish a unique reading.

`cargo make audio-install` performs fetch, build and installation into `crates/zipeek-web/static/audio.data`, `audio-lookup.json` and `notices/audio-cmn.txt`. The cache and generated assets are excluded from source snapshots. Audio installation is explicit and optional during this WIP; ordinary Trunk rebuilds and the existing full installation task do not fetch recordings. Trunk publishes installed static assets at the configured base path.

The application loads the index only when pronunciation is requested, fetches the complete archive only for a matched clip, caches the shared browser Blob, then slices individual ranges into playable MP3 object URLs. Concurrent requests share the in-flight download. An explicit single-syllable reading uses its Pinyin clip in preference to an unverified Hanzi recording. A multi-syllable word may use its original complete recording if its normalized reading uniquely matches CC-CEDICT; otherwise known syllables can be played sequentially. Sequences of isolated syllables are not equivalent to natural connected speech. Missing, malformed or unavailable audio falls back to the existing speech service. Cancellation and request-generation checks prevent obsolete requests from starting playback after a newer request. HTTP range fetching and persistent offline caching beyond normal browser caching are not implemented.

The recordings remain separately licensed from Zipeek application code. The upstream README credits Chen Wang (syllables), Yue Tan (HSK), Hugo Lopez and Nicolas Vion and declares CC BY-SA; the installed notice preserves the exact upstream README and revision. Confirm the precise collection licence versions and redistribution requirements before public deployment. Reading correspondence carries CC-CEDICT attribution and CC BY-SA 4.0. The source handoff includes no recordings. The actual upstream corpus, native Rust/WASM compilation and browser playback remain unverified in R796.

### Pedagogy worker library

`cargo make pedagogy-worker` invokes `zipeek-cli build pedagogy-worker`. The CLI builds the WASM-only `zipeek-pedagogy-worker` library with `cargo build --release --target wasm32-unknown-unknown -p zipeek-pedagogy-worker --lib`, then runs the pinned `wasm-bindgen` CLI over `target/wasm32-unknown-unknown/release/zipeek_pedagogy_worker.wasm`. It publishes the generated `pedagogy_wasm.js`, `pedagogy_wasm_bg.wasm` and their declarations in `crates/zipeek-web/static/pedagogy-worker/`. The browser adapter constructs a Blob module containing only an absolute import of the generated bindings and `await init()`, then starts a module worker from its object URL. No bootstrap file is published. Rust installs the message listener and publishes readiness from `#[wasm_bindgen(start)]`; the browser client waits for readiness within the request timeout. The raw Cargo WASM is not the deployable artifact. The explicit web/desktop build tasks and CI regenerate the worker assets. Native workspace checks exclude the WASM-only worker and browser crates; the worker has a separate WASM check.

The worker uses the shared unversioned typed wire contract with numeric request identifiers. Rust owns connection lifecycle, readiness and per-request one-shot channels. The startup object URL is retained until readiness, failure or disposal, then revoked. The static directory is generated output; rebuild the bindings after updating the source. Deployments with Content Security Policy must permit Blob workers (`worker-src 'self' blob:`) and the generated module and WASM resources.

The web-dev task passes `--open` to Trunk; ordinary Trunk invocations retain `open = false`. The development server permits same-origin and Blob workers using `Content-Security-Policy: worker-src 'self' blob:;`. Production hosts that configure CSP must supply their own compatible worker policy.
