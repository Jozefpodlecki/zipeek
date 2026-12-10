# R818 WIP: independent service deployment and dictionary bootstrap

Archive: `zipeek-R818-WIP-service-deploy-dictionary-bootstrap-20261210-100148.zip`.

Baseline: `zipeek-R818-WIP-desktop-release-matrix-20261210-012326.zip`. Limited-toolchain source session; approved implementation work. No dependency or lockfile changes, no canonical compiler metadata or source snapshot identity changes, no personal-data or generated dictionary modifications. The generator manifest changes only the two HSK notice locations; new candidate artifacts must be generated and approved before the existing exact INPUTS.toml validation will pass.

## Implemented

- Replaced the separate CC-CEDICT, Kaikki, HSK and Unicode cargo-make tasks with one `dictionary prepare` invocation. It runs HSK, Unicode, Hanzi Writer, CJK Decomposition, CC-CEDICT and Kaikki sequentially; `--required-only` omits Kaikki and is used by db-compile/setup-all. `--reference-only` prepares HSK, Unicode, Hanzi Writer and CJK Decomposition for CI with an approved dictionary. Focused CLI commands remain for diagnostic/recovery operations. No automatic acquisition of the unlicensed idiom input; historic CC-CEDICT checksum and no-replacement protections remain.
- Moved the original three HSK files byte-for-byte into `crates/zipeek-db-gen/data/hsk-complete/`. Updated acquisition destination, ignore/attribute rules, generator notices and source provenance. The shared SourceSnapshot relative input path resolves canonical HSK snapshot 5 without changing serialized filename/ordinal identity. Compiler/refinement and generator source reads use it. Generated artifact notices remain flat and unchanged in name. Check for obsolete root HSK copies after unpack; do not stage them or delete before comparing verified bytes. No compatibility fallback to the old path.
- Removed `.github/scripts/install-dictionary.ps1`; `zipeek-cli db-install-approved --run-id ... --manifest-sha256 ...` uses authenticated GitHub CLI to retrieve the explicitly selected dictionary-candidate artifact, verifies the supplied manifest hash, and calls the existing validated Rust installer without rewriting latest.json. CI/Pages/desktop workflows now invoke this Rust entry point. Approved artifact producer and repository variables are still outstanding.
- Added `deploy-services.yml`: manual independent service choice (AI/image/speech), version and protected source tag, resolved to one commit; native Windows/Linux x64 matrix on persistent trusted CUDA runners. Build only selected service in release mode with an external per-target/per-service Cargo target cache. The CLI `service-package` creates common tar.gz executable candidates for both platforms with project notices, manifest, source commit, executable hash and archive checksum. CUDA/runtime shared libraries, eSpeak, models, dependency notices, protocol compatibility and signing are not bundled/validated. A hosted approval-environment job checks both package hashes and creates a draft in an explicitly configured independent distribution repository; it refuses the source repository. No service release URL, runner, token or repository configuration was invented. No automatic publication or native download manager implemented.
- Normal CI excludes the three standalone CUDA service package roots; protocol/mock consumer dependencies remain. Existing standalone service validation is deferred to dedicated CUDA-enabled verification, not claimed passed. Updated local setup, CI, command and source documentation. README four badges and AGENTS unchanged.

## Actual verification and limitations

Static checks: parsed Makefile TOML and checked all task dependency references; parsed all four workflow YAML documents and checked job dependencies; parsed existing Tauri configuration JSON; recomputed every generator manifest notice checksum; confirmed original HSK files match their previous bytes exactly; confirmed all Cargo manifests, Cargo.lock, rust-toolchain.toml, canonical compiler metadata, README and AGENTS match baseline byte-for-byte. Archive CRC, safe root inventory, UTF-8 names and decoded source byte equality checked after creation. No Rustfmt, compilation, tests, actual download, GitHub runner execution, native package creation, Docs regeneration or native unpack acceptance under limited-toolchain profile. New service workflow requires protected `master` and source tags, configured `service-build` and `service-release` environments, two trusted CUDA runners, `ZIPEEK_SERVICE_RELEASE_REPOSITORY` and `ZIPEEK_SERVICE_RELEASE_TOKEN`. Runtime dependency closure, licence and signing reviews, immutable service catalogue, protocol compatibility and authenticated managed installation remain future work. Old approved dictionary manifest must be regenerated and pinned again. Inherited release blockers and prior evidence below are retained, not superseded by source-only edits.

## Changed file inventory

Modified source paths (excluding this handoff): 27. Added paths: 6. Removed paths: 4 (including three HSK files moved to the new folder).

### Modified

- `.gitattributes`
- `.github/workflows/ci.yml`
- `.github/workflows/deploy-desktop.yml`
- `.github/workflows/deploy-gh.yml`
- `.gitignore`
- `Makefile.toml`
- `crates/zipeek-cli/src/cli/command.rs`
- `crates/zipeek-cli/src/database/install.rs`
- `crates/zipeek-cli/src/database/mod.rs`
- `crates/zipeek-cli/src/desktop/mod.rs`
- `crates/zipeek-cli/src/resources/dictionary.rs`
- `crates/zipeek-data-compiler/src/lookup/index.rs`
- `crates/zipeek-data-compiler/src/sources.rs`
- `crates/zipeek-data-protocol/src/model.rs`
- `crates/zipeek-db-gen/data/ATTRIBUTION.md`
- `crates/zipeek-db-gen/data/MANIFEST.toml`
- `crates/zipeek-db-gen/src/lexical/ingestion.rs`
- `crates/zipeek-db-gen/src/lexical/supplementary.rs`
- `docs/architecture/modules/tauri-managed-services.md`
- `docs/build-deployment/ci.md`
- `docs/build-deployment/commands.md`
- `docs/build-deployment/linux-desktop.md`
- `docs/build-deployment/release-naming.md`
- `docs/dictionary-data/schema/lexical-protocol.md`
- `docs/dictionary-data/schema/sources.md`
- `docs/getting-started/local-development.md`
- `docs/project-management/current.md`

### Added

- `.github/workflows/deploy-services.yml`
- `crates/zipeek-cli/src/database/approved.rs`
- `crates/zipeek-cli/src/desktop/service_package.rs`
- `crates/zipeek-db-gen/data/hsk-complete/HSK-LICENSE.txt`
- `crates/zipeek-db-gen/data/hsk-complete/HSK-SOURCE-README.txt`
- `crates/zipeek-db-gen/data/hsk-complete/hsk-complete-a66fd30.json`

### Removed

- `.github/scripts/install-dictionary.ps1`
- `crates/zipeek-db-gen/data/HSK-LICENSE.txt`
- `crates/zipeek-db-gen/data/HSK-SOURCE-README.txt`
- `crates/zipeek-db-gen/data/hsk-complete-a66fd30.json`

## Inherited handoff

# R818 WIP: dictionary acquisition and desktop release matrix

Archive: `zipeek-R818-WIP-desktop-release-matrix-20261210-012326.zip`.

Baseline: `zipeek-R818-WIP-linux-setup-dictionary-inputs-20261210-011031.zip`. Limited-toolchain source session; approved implementation batch. No dependency version, compiler metadata, generator manifest, schema or personal-data changes.

## Implemented

- HSK acquisition uses the existing filtered bare Git cache, pinned commit, selected blob IDs, exact sizes and SHA-256 for JSON/README/LICENSE; existing 1 MiB blob-reader limit retained for other consumers, HSK uses a bounded explicit limit. Unicode 17.0.0 acquisition uses the official URLs, exact existing size/hash and no-replacement publication. Individual Git exclusions and aggregate `prepare-dictionary-sources`; CC-CEDICT and optional Kaikki remain as previously implemented. Private supplied bytes retained in source handoff. Idiom upstream remains a strong match, not a confirmed licensed pinned blob; no automatic idiom fetch or public redistribution.
- `release-cli-build` first in local onboarding. Setup and acquisition tasks use target-specific prebuilt release CLI; no dependency upgrades. Vendor fallback DuckDB notice now resolves from `vendor-src`; existing static native licence notice is retained for desktop distributions.
- Removed mandatory Tauri externalBin and Linux-only host override; `desktop-dev`/`desktop-build` stage dictionary and native runtime only; explicit `desktop-dev-with-services` builds optimised service binaries. Native registry accepts host-resolved app-local-data service root and resolves debug host's sibling release path, retaining absolute overrides and all existing health/ownership/containment logic. Production path is manually provisioned only; authenticated executable package download, compatibility validation and release hosting are not implemented.
- Renamed Pages workflow to `deploy-gh.yml`, updated CI call and README deployment badge. Added manual `deploy-desktop.yml` Windows x64 NSIS and Ubuntu 24.04 x64 deb/AppImage matrix with host-only builds. Both must succeed before creating a draft release on an existing tag. No actual GitHub release was created. Signing/updater latest.json and package acceptance remain outstanding. CI/Pages/desktop use an explicitly selected approved dictionary candidate Actions artifact and manifest digest; existing CLI validates and installs it. Candidate producer and remote repository variables/environment protection are not configured. Full existing workspace validation still includes inference and raw-input fixtures; those need provisioning/toolchain decisions. This is not an accepted release pipeline.
- Updated owning build, source provenance, native services and current-state documentation, preserving four root README badges and AGENTS.

## Static verification and outstanding gates

Parsed Makefile TOML (all task dependencies resolve), all three workflow YAML files, and all remaining Tauri config JSON; verified no externalBin remains. Recomputed HSK and Unicode data and notice hashes against existing compiler/generator pins. Compared all Cargo manifests, Cargo.lock, Rust toolchain file, compiler metadata, generator manifest and AGENTS bytes with baseline. Source archive CRC and entry inventory checked after packaging. No Rustfmt, Cargo compilation, tests, live downloads, GitHub runner execution, native installer validation, Docs generation or native unpack acceptance performed under this source-only scope. Prior developer-reported WSL successful launch and identical dictionary SHA-256 apply to baseline, not this checkpoint. Preserve all inherited unresolved acceptance below. Before public push, review tracked files and remove acquired inputs from Git index only (do not delete local files), confirm idiom rights, provision exact historical CC-CEDICT, and configure the approved candidate workflow and release metadata/signing.

## Inherited handoff

# R818 WIP: Linux setup and dictionary input acquisition

Archive: `zipeek-R818-WIP-linux-setup-dictionary-inputs-20261210-011031.zip`.

Baseline: developer-supplied `zipeek-source-0.1.0-20261210-005134.zip` (3,005 source files). Execution profile: limited-toolchain source session. No dependency upgrades, new tests, data changes, AI Tutor implementation or service distribution changes.

## Implemented

- Recorded the developer-reported first successful Linux/WSLg desktop launch on 10 December 2026 and reconstructed actual setup in `docs/build-deployment/linux-desktop.md`: separate Git clones and VS Code WSL, Rust 1.100.1, native Node 22/npm, exact wasm-bindgen 0.2.130, native GTK/WebKitGTK build dependencies, Bash executable-cache and Windows PATH contamination, vendor assets, target-triple native libraries/executables, private CA verification/trust/removal, and Mesa troubleshooting. Dictionary SHA-256 matched between WSL workspaces; measured workflow durations 295.08 s and 190.96 s are not a controlled benchmark. Lockfile already contains process-wrap 11.1.0. Native GUI launch is not package or complete functional acceptance.
- Replace blanket dictionary-data ignore with explicit acquired/local/transient exclusions: CC-CEDICT, Kaikki, download staging, lexical lock, redundant extracted Unihan, unverified idiom JSON/ZIP and relationships CSV. Track approved source inputs and notices after reviewing Git status. Added byte-preserving Git attributes for Unicode and lexical identity snapshots. The supplied private source snapshots, including original CC-CEDICT and idiom data, remain in the handoff; do not publish unapproved material. Exclude the two redundant/transient files from future pack and this archive; they remain in the original upload.
- Add `zipeek-cli dictionary cedict` and `dictionary kaikki`, exposed by `cargo make prepare-cedict` / `prepare-kaikki`. CC-CEDICT acquisition reads the existing compiler metadata SHA-256, streams a bounded ZIP from the user-specified export, extracts only the named member, checks size/CRC/hash and publishes without replacing existing data. `db-compile` invokes this preparation. A changed live export fails closed; the original exact pinned file is preserved in this source handoff. Kaikki is optional, bounded to 4 GiB, checks basic JSONL records and reports SHA-256; it does not require or modify the dictionary and does not replace an existing local extract. The postprocessed upstream download is marked deprecated. Neither download endpoint has been exercised in this source-only session.
- Source provenance: HSK complete.json at a66fd30b9580da2c2af7eb19e4b9d8099a29c061 in jelleverheyen/hsk-vocabulary and drkameleon/complete-hsk-vocabulary. Strong idiom source match: jaaack-wang/Chinese-fixed-phrases-idioms, original Chinese filename, 30,310 scraped records from cy.5156edu.com. Exact remote idiom bytes/revision and redistribution rights unverified; preserve privately. Unicode CJKRadicals is a distinct data file, LICENSE.txt is the shared Unicode License V3, Unihan.zip includes its pinned member. Updated stale CC-CEDICT attribution date to the actual 2026-12-07 export and preserved all original bytes and checksums.
- Corrected remaining prebuilt debug sidecar and Linux pack paths; unpack is already target-specific in the supplied baseline. Updated owning source, release, CLI command, current-state, onboarding and CI documents. No changes to Cargo manifests, Cargo.lock, README, AGENTS or generator/compiler metadata.

## Verification and deferred gates

Static TOML parsing, baseline comparison, all declared generator input/notice hashes, all four lexical source hashes, exact idiom ZIP member equality, exact redundant Unihan member equality, root/source inventory and ZIP integrity verified. 19 existing paths changed including this handoff; one Rust source added; two transient/redundant paths omitted from packaging (not deleted from original upload). No Cargo, Rustfmt, cargo-make, new/existing tests, live downloads, Docs generation/validation, native unpack, CI or runtime checks performed on the new source. Verify new CLI compilation and both acquisition paths using the existing toolchain, including rejection of changed CC-CEDICT and safe reuse. The default moving CC-CEDICT export is not an immutable historical mirror; unattended CI needs a trusted copy of the pinned snapshot and authorised idiom input (or an approved replacement) before publishing. Linux system trust automation, WSL/WebKitGTK functional acceptance, full inference builds, independent service release design, native package/loader and process-containment verification remain outstanding. The earlier WSL runtime evidence applies to the supplied baseline only. Review Git staging before public push, including all third-party rights and notices.

## Inherited checkpoint

# R818 WIP: Linux desktop foundations and WSL host development

Archive: `zipeek-R818-WIP-linux-desktop-foundations-20261209-211224.zip`.

Baseline: `zipeek-R818-WIP-process-containment-linux-audit-20261209-205610.zip`. Execution profile: limited-toolchain source session. Continue the approved Linux port; no AI Tutor implementation, new tests, external dependency upgrades, generated assets or database-schema changes.

## Changes

- Native host AI model discovery and image protocol dependencies disable server default inference features. Standalone inference binaries retain their existing CUDA defaults. This removes those two unnecessary host feature edges, not proof of a CUDA-free resolved dependency graph. Normal imports used for the existing GGUF validation call.
- Native CLI DuckDB v2.0.0 preparation and signed FTS acquisition select Windows or GNU Linux x86_64/aarch64 artifacts, with existing download limits, archive entry validation and cache hashes. Linux generator execution gets the shared-library loader path. Direct desktop resource staging rechecks the FTS platform/version origin and cached digest. Actual library archive retrieval, linking and extension LOAD remain unverified. No pinned engine or storage contract change.
- Tauri common configuration separates Windows and Linux hooks, runtime resources and targets. Static recursive JSON merge confirms the Windows effective configuration is byte-value equivalent to the previous configuration. Linux config declares candidate deb/AppImage bundles and a private relative loader path; debug also searches the default prepared library directory. Actual ELF/package layout must be verified. Unix executable staging corrects modes even when content matches. Linux cargo-make overrides use extensionless CLI paths; the machine-specific Windows model environment default is removed in favor of existing settings/model discovery or explicit environment selection.
- Added explicit Linux-only development tasks `desktop-resources-linux` and `desktop-dev-linux-host`, with `desktop-sidecars --resources-only` and `tauri.linux-host-only.conf.json`. They stage the existing verified dictionary and platform resources without requiring all three inference executables. The override excludes externalBin entries and disables bundling; this is an opt-in development profile, not a new accepted distribution or restriction on existing service controls. Normal full sidecar builds remain unchanged.
- Updated the Linux/WSL setup, command catalogue, native database/service contracts, ownership register, regeneration and handoff docs, local development, CI target status and current backlog. Use the Linux filesystem checkout, explicit DUCKDB_LIB_DIR/LD_LIBRARY_PATH and local certificate trust instructions. README and AGENTS unchanged.

## Verification and limitations

22 existing files changed (6 Rust source files, 11 Markdown files including this handoff), 1 added config file, no removed paths. Static TOML and JSON parsing, effective Windows JSON merge equivalence, Linux/host-only configuration merge, task declaration checks, 7 new relative Docs link targets and source archive integrity/byte equality checks performed. No Cargo, rustc, Rustfmt or cargo-make execution, dependency resolution, download of native artifacts, tests, E2E, generated Docs, native unpack, Linux GUI, bundle or process-death verification. No claim of Linux build or installed runtime success.

The prior approved process-wrap 11.1.0 dependency still requires Cargo.lock resolution. Resolve it without unrelated dependency upgrades before locked commands (e.g. `cargo check -p zipeek-cli` without `--locked`, then inspect the lockfile diff). Follow `docs/build-deployment/linux-desktop.md` for the host-only development sequence. A full workspace or normal full service build still invokes inference packages with CUDA requirements. Verify CPU host dependency closure and actual Linux FTS/loader/GUI behavior before expanding to standalone CPU/GPU service profiles, eSpeak resolution, CI, packaging and WebKitGTK acceptance. Linux abrupt parent death still only guarantees direct-child signalling, not complete descendant cleanup. Prior Codex baseline checks do not verify this or any intervening source-only checkpoint.

## Inherited checkpoint

# R818 WIP: Managed process containment and Linux desktop audit

Archive: `zipeek-R818-WIP-process-containment-linux-audit-20261209-205610.zip`.

Baseline: `zipeek-R818-WIP-practice-storage-pronunciation-20261209-204345.zip`. Execution profile: limited-toolchain source session. Approved new dependency: process-wrap exactly 11.1.0 (native sidecars only). No other dependency upgrades, new tests, AI Tutor implementation or data contract changes.

## Changes

- Native sidecar launcher/registry now use a private contained child wrapper. Windows uses no-console creation flags, JobObject and KillOnDrop; the upstream suspended-spawn assignment is not atomic with host death. Unix uses a separate process group; Linux additionally uses SIGKILL parent-thread death propagation on a dedicated lifetime thread per child (not a retiring Tokio worker). Explicit stop uses nonblocking group/job termination and the existing bounded reap logic. Abrupt Linux parent death guarantees neither full descendant cleanup nor cleanup of independently detached processes. The existing Windows recovery path is distinct from new Job Object containment. External listeners remain unowned. Existing shutdown test setup adapted to the new wrapper; no new test cases.
- Added the Linux desktop porting plan, including platform hooks, executable staging, DuckDB/FTS, CUDA feature isolation, eSpeak, native dependencies, WebKitGTK capabilities, CI, distribution packaging and updater acceptance. This is an audit and plan, not a completed Linux port. Updated service ownership, navigation, credits and current state. README/badges and AGENTS unchanged.

## Verification and receiving-agent gates

The manifest pins process-wrap 11.1.0 based on upstream documented API. Cargo/rustc/Rustfmt/cargo-make are unavailable, and registry artifact retrieval was unavailable. Cargo.lock remains unchanged and MUST be resolved by Cargo before a locked build; do not invent checksums or upgrade unrelated dependencies. Inspect the resolved feature graph and package licence notices. No compilation, formatting, dependency resolution, new or existing test execution, E2E, native unpack or Docs regeneration performed. Static archive integrity and source equality are delivery checks only. Compile Windows and Linux native configurations after dependency resolution; verify sidecar stop/restart, externally owned listeners and forced host death, including descendant behavior. Whole-tree Linux abrupt cleanup remains an open design/acceptance question. Previous Codex checks do not verify this or intervening source-only checkpoints. See the inherited handoff below for prior verification debt.

## Inherited checkpoint

# R818 WIP: Practice storage and pronunciation policy

Archive: `zipeek-R818-WIP-practice-storage-pronunciation-20261209-204345.zip`.

Baseline: `zipeek-R818-WIP-portable-activity-runtimes-20261209-194108.zip` (2,997 source files). Execution profile: limited-toolchain source-refactoring session, continuing approved ownership work. AI Tutor remains deferred. No dependency, feature, schema, serialized record, generated asset or test changes.

## Current changes

- Application `SessionInventoryPort` owns inventory enumeration sequencing, existing prefix selection, record decoding, missing-record/changed-key rejection and recovery ordering. The web adapter captures a complete browser key inventory and provides typed reads. `SessionStoragePort` owns create admission (including duplicate identity rejection), successor merge/write, completed removal, expected-progress discard and explicit invalid-record cleanup with final validity recheck. These use the existing repository lock; browser generation checks, codec invocation for writes/loads, concrete storage and notifications remain in the adapter. No automatic pruning or new persistence semantics. The shared inventory predicates now drive setup and progress reset; desktop installation retains its distinct invalid-or-completed-record block. This does not establish global admission across games or independent future Tutor sessions, nor cross-store crash atomicity.
- Application `speech/pronunciation.rs` owns `PronunciationRequest`, `PronunciationSource`, `PronunciationPlan` and `PronunciationRetry`. Preserve blank/128-character validation, selected language/reading, existing ordered provider fallback, Mandarin-only local/recorded candidates, 30-second recorded and 60-second local failure cooldown, local-success reset and source labels. Web supplies preferences, availability and monotonic time; it retains actual media preparation, waveform decoding, cache invalidation, playback tickets, fallback execution, cancellation and notifications. No service or browser API changes. This separates reusable policy from execution without implementing Tutor-specific planning.
- Existing setup, progress reset and maintenance call sites use the extracted policy. Updated five owning/navigation-related Markdown articles and this handoff; README/badges, AGENTS, approved Tutor product requirements, manifests and lockfile unchanged.

## Current verification and limitations

Eleven existing Rust paths modified, two new Rust paths, six existing Markdown files modified including this handoff, no removed paths. Physical Rust lines: web 87,391 to 87,293; application 5,206 to 5,434. Static inspection of ports, imports, callers, validation order, provider filters and retry transitions only. No Cargo, rustc, Rustfmt or cargo-make available on PATH; no compilation, formatting, test execution, E2E, dependency resolution, generated Docs regeneration or native unpack acceptance. Source packaging checks root inventory, path safety, UTF-8 filename flags, decoded archive byte equality and CRC; these are not compiler or runtime acceptance.

All source-only changes after the supplied Codex baseline remain uncompiled, including the portable activity runtime checkpoint below. Inherited successful WASM/native library checks and three-scenario Chrome shell smoke apply only to that earlier Codex snapshot. Full desktop sidecar/CUDA failures, 169 recorded web warnings, independent features and Docs/native unpack acceptance remain outstanding. Next: compile affected Application, Exercises, Hanzi Writing, UI, Browser and web/worker targets; run only authorised basic existing E2E. Verify persistence/recovery and actual pronunciation behavior when the relevant runtime scope is authorised. Shared cross-activity admission, safe journal compaction, activity capability contracts, assistance-aware evidence and microphone ownership remain open.

## Inherited portable activity runtime checkpoint (uncompiled)

- Exercises now owns the Character Hunt, Cloud Match and Province Quest runtime state/action transitions alongside their existing engines. Character Hunt retains hint/reveal escalation, revision checks, ignored-action identity, board generation and cumulative stats. Cloud Match retains pause/tick, start/failure, feedback sequence and matching logic; its former flat module is now a domain folder. Province Quest retains setup/request generation guards, map/load error state, active region and continuation; its original new-snapshot reducer semantics are preserved. The web reducers delegate to these transitions. Seed acquisition, timers, browser visibility events, network fetching, motion, scoring record dispatch and rendering remain host-owned. Existing game engines and their tests are retained; no new scoring or evidence semantics.
- Hanzi Writing now owns `practice/state.rs`, `practice/study.rs` and logical `practice/animation.rs`: reference construction, request/character guards, ink transitions, completion locks, acceptance/rejection feedback, automatic assistance, demonstration phase/epoch completion and reset/undo. The host supplies its target count and maps the existing persisted assistance choice to its current threshold. Existing matching/evidence semantics, reference validation order and visual timing constants remain unchanged at source level. The web adapter retains the repository, pointer capture, canvas, timers and rendering. Removed the unused private web study JSON parse helper; existing service decoding remains authoritative. No new dependency on Application, Services or Pedagogy is introduced by the handwriting runtime.
- Shared UI ActivityFrame accepts an optional rendered stimulus between heading and children; Practice ExerciseSurface forwards it. Translate Sentence and Sentence Builder supply their existing prompts through that slot (translation keeps its audio error with the prompt), without adding a DOM wrapper or changing intentional classes/selectors. The diagnostics gallery demonstrates the slot. This is existing-activity composition infrastructure only: no AI Tutor route, media generation, content contract, admission policy or new assessment capability is implemented.
- Updated owning game, handwriting, UI and exercise documentation, the crate responsibility register, current state and deferred AI Tutor roadmap. Corrected the stale claim that the handwriting crate has no external manifest dependencies; these dependencies remain untouched. Root README, badges, AGENTS.md, approved Tutor requirements, all Cargo manifests, lockfile, data and existing tests remain unchanged except for moving the Cloud Match module including its existing tests.


## Inherited source-only changes from the preceding continuation

- Application `SessionMutationPort` owns the existing save/progress, consent-gated learning-time capture, persistence and observation sequencing; restoration reconciles the completed prefix before conditional generation recovery and resumption. Web retains the same repository and generation locks, authoritative record merge, browser clock, notifications and storage operations. No global Tutor admission, new lock or crash atomicity is introduced.
- Application `ObservationJournalPort` owns immutable observation keys, validation/encoding bounds, exact idempotence and conflict handling, read-back, ordered stable-inbox verification and erase enumeration. Web supplies complete key inventories and storage-specific error contexts. Incomplete enumeration is now rejected as inbox-changed instead of accepting a partial list. No automatic pruning, new retention semantics, history deletion or record format changes. The full inbox and 1,000-round Practice cap remain.
- Exercises owns Sentence Builder, Listening Choice and Sentence Translation configuration, mixed/explicit direction resolution and completed Sentence Builder/Transformation assessment. Existing serialized fields/defaults and verdict/attempt/mistake/hint/item-evidence values are preserved at source level. Web retains the Yew reducer, feedback, and completion dispatch. Existing test code is carried into the new module roots unchanged.
- Application owns sorted seeded sentence vocabulary preparation and local saved-sentence translation selection over validated records. The existing protocol remains authoritative for material validation; AI execution, transformation request sequencing and pronunciation enrichment remain web-owned. This is reusable infrastructure, not AI Tutor implementation.
- Browser owns native synthesis voice selection, utterance, listener teardown and identity-correlated terminal outcome. The web adapter receives a one-shot result and checks the application playback ticket before notifying or falling back. Cancellation detaches listeners before native queue cancellation; pre-start Mandarin fallback behavior is retained. The terminal callback is now delivered asynchronously. Runtime cancellation and real audio remain unverified. New default-enabled browser `speech-synthesis` feature takes the existing Web API features from local-speech/web; no external version or lockfile changes.
- Documentation clarifies imports: do not substitute fully qualified crate/module paths for module-scope imports; preserve necessary language disambiguation. Root README, all badges, AGENTS.md and the approved AI Tutor product requirements are retained. The roadmap identifies actual preparation without marking the deferred feature implemented.

## Previous continuation verification limitations

Cargo, rustc, Rustfmt and cargo-make are unavailable on PATH. No compilation, formatting, new tests, E2E, dependency resolution, generated Docs regeneration or native unpack acceptance performed by that session. Source review checked moved type consumers, imports/module roots, existing serialized configuration declarations and error/control flow. Modified TOML is statically parsed. The final source archive is checked for required root entries, path safety, decoded inventory, exact extracted/source byte equality and CRC; this does not establish compiler or runtime acceptance.

## Baseline changes and reported verification

### Baseline ownership changes reported by Codex

- Exercises owns AuthoredOptions (unchanged serialized fields/defaults/validation), Fill Blank and Audio Dictation interaction/check/playback policy and strict grading, Spot the Mistake interaction and assessment, narrative conversation transitions/final scoring and story answer comparison. Practice configuration composes the same domain options. Web reducers retain only Yew adaptation; speech execution, input events, selectors and presentation stay with the host.
- Application owns Practice finalization/discard sequencing through SessionFinalizationPort and completed/latest observation reconciliation through ObservationReconciliationPort. Web keeps repository Web Locks, authoritative loads, consent/storage adapters and actual database execution. Evidence commits precede removal. Storage-generation checks after awaited evidence reads/commits prevent obsolete notifications and acknowledgements after reset. Already dispatched database work is not atomically fenced.
- Icon Pairs state transitions no longer import Yew. A private state_adapter implements Reducible and delegates to the same portable transition method. Existing state tests call that method with their assertions preserved. Deterministic generation, seed increments, scoring and review/round semantics are retained. The games crate still includes Yew presentation dependencies.
- Shared UI owns ActivityFrame: existing responsive activity section, Standard/Wide widths, embedded/translucent styles, heading/content composition and controlled diagnostic attributes. Practice supplies its instruction and existing selector. The diagnostics gallery demonstrates the frame. No optional generated media is activated.
- Browser owns one PlaybackListeners guard shared by Blob playback and local speech. Listeners detach when their future is dropped. A playback lease stops its own media and clears only its matching slot on drop, protecting replacement playback. This fixes cancellation cleanup that previously depended on reaching the code after await.
- Services returns typed ImageGenerationError variants for endpoint, availability, native bridge, submission, polling, payload, invalid response, HTTP rejection, failed job and timeout. Transport/native source errors survive until the web adapter formats them. Existing user messages and polling behavior are retained; provider-side cancellation and per-request deadlines remain unfinished.

### Baseline compilation recovery and intentional correction

- Fixed inherited Yew Children and Classes property mismatches across shared controls, game setup and web consumers using rendered fragments and explicit class conversion. Existing DOM labels, selectors and class values are preserved.
- Restored the map browser cast trait import and corrected a Docs metadata branch returning unit instead of its topic string.
- Corrected stale existing test module locations: local quiz tests now live beside their moved module; the speech provider test points at its application-owned source. No new tests were authored or unit suites executed.
- Basic Chrome verification exposed a full-corpus startup failure: the installed database is 283,914,240 bytes, exceeding the previous 256 MiB browser manifest ceiling. Uncompressed admission is now explicitly bounded at 512 MiB; compressed downloads retain the 128 MiB limit. Nonzero size, filename/version/uniqueness, checksum and byte verification remain. No generated dictionary file, curated content, schema or personal data was changed. Large-artifact memory/performance acceptance is still outstanding.

Module organization: added authored/configuration.rs and state.rs; split ai_narrative and spot_mistake into directory roots with interaction/state leaves; added application session/finalization.rs and observations/reconciliation.rs, browser audio/listeners.rs, UI layout/activity.rs, services image_generation/error.rs and the game reducer adapter. Removed superseded web-owned implementations. Existing tests were relocated/adapted only where module ownership changed.

Codex reported no new dependencies or versions in its pass. Compared with the last ChatGPT handoff, the supplied source snapshot has a changed Cargo.lock (removes rust_decimal, borsh, borsh-derive and a wasm-bindgen serde edge); no new version is apparent in that delta. The provenance of the staged lockfile differences is not established by the archive. This continuation preserves the supplied lockfile byte-for-byte.


## Inherited Codex verification report — baseline only

The supplied Codex release notes record these commands and results (workspace root; logs under target/r818-verification and target/r818-*.log). The supplied ZIP excludes target/ and does not contain those raw logs. This is historical reported evidence, not independently rerun or proof for the continuation:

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

Codex reported native source packing and separate inventory/CRC/byte checks for its 2,984-file snapshot. Native unpack acceptance was not executed.


## Remaining priorities and inherited gates

- First compile both unverified source continuations (`cargo check --locked -p zipeek-web -p zipeek-pedagogy-worker --target wasm32-unknown-unknown`, and affected portable crates; check the browser synthesis feature independently). Run existing basic Chrome smoke under the requested verification scope. Verify native utterance failure/cancel/fallback and active-session restoration where available; do not infer correctness from compile alone.
- Resolve native Windows sidecar access denial and pinned CUDA dependency/cache/build gate. Preserve existing feature/dependency pins.
- Design lossless bounded Practice session and observation compaction, retention and cross-store recovery before removing records or relaxing the 1,000-round limit. Global learning admission for future AI Tutor remains deferred. Continue generated translation/transformation workflow, microphone/recording lifecycle and pronunciation coordination, capability/evidence policy and existing game/service feature closure audits.
- Inherited gates: native desktop/default GPU builds, independent features, deterministic exercise/simulation parity, browser cross-tab admission/persistence races, crash/quota/cancellation recovery, native database/refinement/sidecar changes, Docs search regeneration, both deployment bases, physical audio and handwriting, full frontend/desktop acceptance and native source unpack acceptance. Codex's smoke does not establish these. No new tests authorized for this pass.
- AI Tutor is an approved future specification under `docs/learning-practice/ai-tutor/`, deferred until curated dictionary, difficulty metrics, UI/UX and infrastructure readiness. No feature implementation, new crate, route, schema, generated media or pedagogical formula in this checkpoint.
