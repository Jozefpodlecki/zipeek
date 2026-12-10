# R818 WIP: workspace architecture and compilation recovery

Archive: `zipeek-R818-WIP-workspace-architecture-20261209-185159.zip`.

Baseline: supplied R818 WIP AI Tutor specification and vocabulary exercise engines, including staged user changes. Execution profile: toolchain-enabled Codex, restricted by the current request to compilation and existing basic E2E. This is a WIP source handoff, not an accepted release.

## Implemented ownership changes

- Exercises owns AuthoredOptions (unchanged serialized fields/defaults/validation), Fill Blank and Audio Dictation interaction/check/playback policy and strict grading, Spot the Mistake interaction and assessment, narrative conversation transitions/final scoring and story answer comparison. Practice configuration composes the same domain options. Web reducers retain only Yew adaptation; speech execution, input events, selectors and presentation stay with the host.
- Application owns Practice finalization/discard sequencing through SessionFinalizationPort and completed/latest observation reconciliation through ObservationReconciliationPort. Web keeps repository Web Locks, authoritative loads, consent/storage adapters and actual database execution. Evidence commits precede removal. Storage-generation checks after awaited evidence reads/commits prevent obsolete notifications and acknowledgements after reset. Already dispatched database work is not atomically fenced.
- Icon Pairs state transitions no longer import Yew. A private state_adapter implements Reducible and delegates to the same portable transition method. Existing state tests call that method with their assertions preserved. Deterministic generation, seed increments, scoring and review/round semantics are retained. The games crate still includes Yew presentation dependencies.
- Shared UI owns ActivityFrame: existing responsive activity section, Standard/Wide widths, embedded/translucent styles, heading/content composition and controlled diagnostic attributes. Practice supplies its instruction and existing selector. The diagnostics gallery demonstrates the frame. No optional generated media is activated.
- Browser owns one PlaybackListeners guard shared by Blob playback and local speech. Listeners detach when their future is dropped. A playback lease stops its own media and clears only its matching slot on drop, protecting replacement playback. This fixes cancellation cleanup that previously depended on reaching the code after await.
- Services returns typed ImageGenerationError variants for endpoint, availability, native bridge, submission, polling, payload, invalid response, HTTP rejection, failed job and timeout. Transport/native source errors survive until the web adapter formats them. Existing user messages and polling behavior are retained; provider-side cancellation and per-request deadlines remain unfinished.

## Compilation recovery and intentional correction

- Fixed inherited Yew Children and Classes property mismatches across shared controls, game setup and web consumers using rendered fragments and explicit class conversion. Existing DOM labels, selectors and class values are preserved.
- Restored the map browser cast trait import and corrected a Docs metadata branch returning unit instead of its topic string.
- Corrected stale existing test module locations: local quiz tests now live beside their moved module; the speech provider test points at its application-owned source. No new tests were authored or unit suites executed.
- Basic Chrome verification exposed a full-corpus startup failure: the installed database is 283,914,240 bytes, exceeding the previous 256 MiB browser manifest ceiling. Uncompressed admission is now explicitly bounded at 512 MiB; compressed downloads retain the 128 MiB limit. Nonzero size, filename/version/uniqueness, checksum and byte verification remain. No generated dictionary file, curated content, schema or personal data was changed. Large-artifact memory/performance acceptance is still outstanding.

Module organization: added authored/configuration.rs and state.rs; split ai_narrative and spot_mistake into directory roots with interaction/state leaves; added application session/finalization.rs and observations/reconciliation.rs, browser audio/listeners.rs, UI layout/activity.rs, services image_generation/error.rs and the game reducer adapter. Removed superseded web-owned implementations. Existing tests were relocated/adapted only where module ownership changed.

No new crate, external dependency/version, manifest feature, lockfile, route, Tutor session, database migration, evidence formula or generated-media implementation was introduced by this pass. Existing staged manifest/lockfile and other user changes are retained.

## Verification evidence

Executed commands (workspace root; logs under target/r818-verification and target/r818-*.log):

| Command | Actual result |
| --- | --- |
| `rustup target list --installed` and executable discovery | MSVC and wasm32 targets, Cargo, Rustfmt, cargo-make and Trunk available. |
| `cargo check -p zipeek-web --target wasm32-unknown-unknown` | Initially failed on inherited UI property errors; succeeded after recovery. The subsequent locked check also passed. |
| `cargo check -p zipeek-web --target wasm32-unknown-unknown --message-format=json` | Used twice to resolve inherited diagnostics; initially failed, then three remaining rendered-child failures were fixed. |
| `cargo check -p zipeek-web --target wasm32-unknown-unknown --locked --target-dir target/r818-wasm-check` | Passed after extraction (isolated output avoided unrelated native build locks). |
| `cargo check --locked -p zipeek-web -p zipeek-pedagogy-worker --target wasm32-unknown-unknown --target-dir target/r818-wasm-check` | Passed for both browser and worker; repeated after the smoke-discovered correction as the final compilation gate. Existing web warnings remain (169 in the recorded final build). |
| `cargo check --locked -p zipeek-exercises -p zipeek-application -p zipeek-ui -p zipeek-games -p zipeek-services --target-dir target/r818-wasm-check` | Passed; final rerun passed after the game adapter extraction. Existing warnings remain. |
| `cargo check --workspace --exclude zipeek-web --exclude zipeek-pedagogy-worker --exclude zipeek-browser --locked` | Failed in Tauri build-script sidecar removal with Windows access denied. Full desktop compilation not established. |
| Same workspace command with `--exclude zipeek-app` | Sandbox attempt failed creating a pinned CUDA dependency's cache lock. An unrestricted attempt was stopped while still compiling the unrelated mistralrs-core CUDA kernel; it did not pass. An initial duplicate attempt could not open its already-owned log and did not run Cargo. |
| `cargo fmt --all` | First exposed stale existing test module paths; after correction completed successfully. Formatting outside affected paths was restored to preserve user source and avoid unrelated churn. Affected files also formatted directly with `rustfmt --edition 2024 --config skip_children=true`. This is not a whole-workspace formatting acceptance claim. |
| `cargo test --locked -p zipeek-e2e --test shell_accessibility -- --test-threads=1 --nocapture` | With `CARGO_TARGET_DIR=C:\repos\zipeek\target\r818-wasm-check` and `ZIPEEK_E2E_OFFLINE=1`: sandbox run built the frontend but Chrome tabs crashed and cleanup was denied; first unrestricted run exposed dictionary-size admission failure. After correction, unrestricted rerun passed 1 test comprising all 3 existing scenarios. Frontend Trunk build succeeded. |

Final smoke evidence: `target/e2e/root-9148-1796842195697495700/` (skip link, route titles and mobile overflow all PASS; screenshots/video and manifests retained). Earlier failure evidence is retained in the two preceding run directories. No E2E scenarios were added. The smoke does not prove exercise grading, audio cancellation, two-tab persistence or exhaustive visual equivalence.

Static source review confirmed AuthoredOptions field equivalence, changed published link targets and clean diff whitespace. No new unit/integration tests, full unit suite, exhaustive E2E matrices, Clippy campaign, benchmarks or performance stress tests were run. Docs generation/validation and native unpack integration were not run under the current restricted verification scope; search-index publication remains deferred.

Packaging uses the existing native source packer with an explicit R818 WIP filename; ZIP root inventory, CRC, complete entry/source byte equality, safe decoded names and UTF-8 local/central filename flags are checked separately. That is archive evidence, not native unpack acceptance.

## Audit conclusions and remaining priorities

Existing SQL/database projections remain owned by DB and repository adapters. Handwriting geometry, matching and sequential stroke state are already in Hanzi Writing, with evidence policy in Pedagogy and browser pointer/canvas adaptation in web. Native service/database ownership and Simulator deterministic generation were retained. AI protocol/core/client/tools already separate typed contracts, provider transport, schema validation and bounded registered execution; no competing registry or Tutor handlers were added. These inspections are not comprehensive runtime acceptance.

Next priorities: (1) restore native sidecar/CUDA build acceptance and extend browser exercise-specific acceptance; (2) bounded Practice journal/snapshot compaction and cross-store failure/recovery; (3) speech synthesis/microphone ownership and provider-independent preparation/cancellation; (4) translation/transformation material and service workflows; (5) assistance-aware catalogue/evidence capabilities grounded in actual behavior; (6) independent service/game feature closures, existing warning suppressions/dead code and gallery/visual accessibility acceptance.

Inherited unresolved gates include full native desktop/default GPU builds, independent feature combinations, deterministic exercise/simulation parity, browser cross-tab admission and persistence races, crash/quota/cancellation recovery, native database/refinement and sidecar changes, Docs regeneration/search publication, both deployment bases, physical audio and handwriting acceptance, complete frontend/desktop acceptance and native source unpack acceptance. New ports do not establish atomicity or global learning admission. Practice's 1,000-round ceiling remains. AI Tutor remains deferred until its approved prerequisites and implementation gates are satisfied.

Documentation: updated the crate register, Practice storage/shared exercise/sentence boundaries, UI architecture, browser speech/database ownership and concise current state. Existing documentation paths and root README/badges are retained.

Archive validation: PASS for 2,984 complete source files, exact packer source inventory, CRC, safe decoded paths, required root files and byte-for-byte equality. All current source paths are ASCII, so no non-ASCII filename flag case occurs in this inventory. Packed with the existing native CLI using an explicit archive path. Native unpack integration was not executed.
