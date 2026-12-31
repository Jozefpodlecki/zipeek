# Current state

Android LAN speech pairing and the authenticated host gateway are implemented. Native owns pinned TLS, bounded speech transport and digest-only grants; App coordinates Android Keystore credentials with authoritative preference transactions; Services and Web expose nonsecret pairing controls. Gateway authentication, route/body restrictions and untrusted-CA rejection have runtime evidence. Actual phone playback used the LAN service and completed without media errors; the user confirmed clear audio. The three existing Studio/Matching touch regressions pass together. The final installed APK also retained pairing and played both uncached voice previews. Broader platform and release acceptance remain in the root handoff. Dictionary preparation now shares a themed stroke animation with reduced-motion support. Other remote AI/STT capabilities and automatic discovery remain outstanding; exact checks belong in the root handoff.

Android Hanzi Studio and Matching now have device-executed touch coverage in zipeek-e2e. Studio verifies search replacement, character navigation, one accepted canonical stroke, reset and replay; Matching verifies polygon containment, pinyin visibility, incorrect-pair recovery and next-round advancement with and without pinyin. Native startup explicitly loads built-in JSON, the activity respects system-bar/cutout insets, and missing WebView speech synthesis no longer crashes writing. The dictionary was rebuilt and strictly validated at schema version 1. Exact runs and remaining platform acceptance belong in the root handoff.

Studio updates now retain keyed results during refresh, stage candidate chunks until the requested seven-word page is ready, and retrieve further history through Next. Manual refresh, existing committed-learning notifications and query-owned newest/oldest sorting are connected. Opt-in cleanup under Learning > Data configures the age cutoff, cadence and batch; one native host job and coordinated browser jobs use atomic deletion/reprojection and shared scheduling metadata. Native learning regressions and all six root/Pages Studio scenarios pass; exact evidence belongs in the root handoff. Android cleanup automation remains unavailable.

The pronunciation pipeline now has a real-browser/native-DSP E2E journey on both deployment prefixes. It verifies comparison, silence, retries, cancellation and ungraded continuation with controlled transcripts and synthetic signals. It does not establish model-backed ASR, human pronunciation accuracy or calibration. The root handoff distinguishes these from pending native multi-window acceptance.

Studio query-editor polish is implemented and browser-verified: a wrapping multiline editor, focus/caret-scoped shared completion popup, explicit contains/quoted-value syntax, removal of redundant picker text, bounded results and integrated full-height writing navigation. Portable query semantics remain in Application; transient composition/caret/completion state belongs to the plugin editor. All six root/Pages Studio scenarios, parser tests and native/WASM checks pass; the root handoff records evidence and remaining acceptance.

Studio structured search is implemented: `history:mistakes exercise:matching since:7d` combines committed learner vocabulary mistakes with dictionary text. It reuses the existing personal learning tables, with portable parsing/completion, consent checks and bounded keyset loading. No new schema, store or dependency versions are introduced. Classified mistake taxonomy remains a separate design gate. Root/Pages Studio browser journeys, portable parser and native history-query tests pass. Browser query synchronization and targeted E2E coverage have also been improved; evidence and remaining acceptance belong in the root handoff.

Provisional pronunciation reference comparison and content-aware irregular Matching tiles are being verified. Speaking uses exact recorded syllables, separate ASR word checking and reference-aligned acoustic feedback; no mastery grade or transcript-only automatic continuation is awarded. Matching measures real Hanzi/pinyin/meaning content and sizes shared rows within geometry-owned safe interiors. Human pronunciation calibration and full visual/runtime acceptance remain pending; see the root handoff.

Character Hunt now shows target meanings and character counts before discovery. Its lightbulb hint numbers the required tile order and remains visible through correct partial selections; found words reveal their Hanzi, pinyin and audio. Generation, vocabulary sources, automatic mistake escalation and assisted-reveal accounting are unchanged. Verification is recorded in the root handoff.

Character Builder now defaults to automatic checking, uses shared vocabulary feedback and icon actions, and delegates outgoing transitions to the resumable session host. Compiler-warning cleanup removes unused standalone pages, obsolete root session providers and unused helper contracts; the active routes and approved native preference architecture remain in place. The shared Listen context menu also provides tracked local-audio regeneration with per-pronunciation cache replacement. Current verification is recorded in the root handoff.

Full desktop multi-window implementation is in progress with the approved native preference architecture. Shared preferences, host registry and Practice leases, database invalidations/maintenance, audio arbitration and geometry are wired. Selected Windows concurrency and failure checks pass; remaining lifecycle, audio, geometry and browser-held maintenance acceptance remain open in TODO-08. Endless mixed scheduling now spreads weighted quotas; New window uses the existing navigation menu/header/shortcut. Practice retains custom window chrome and active-owner mutation guards. Settings use one reactive snapshot and Application-owned typed preference errors.

Guided handwriting uses an explicit shared Hanzi-domain matching policy with unchanged limits. Synthetic reference perturbations pass; the existing 220 ms post-acceptance input gate and two existing generic hook false-acceptance failures remain relevant to real-device usability/calibration. See the Hanzi writing architecture article.

R943 WIP: Rodio 0.23.0 API migration and Android native host command registration; minSdk 28 unchanged. The resolved root lockfile compiles with the desktop host. Native audio runtime acceptance and frontend adapter routing remain pending.

R942 WIP: desktop Tauri audio commands registered with lazy native service initialization and blocking-worker dispatch. Browser routing remains unchanged. Removed newly introduced audio comments; documented no unsolicited code comments. Cargo.lock remains unresolved; compilation and runtime pending.

R941 WIP: desktop-only zipeek-audio workspace crate, Rodio 0.21.1 with persistent worker-owned stream and semantic replace/stop/pause/resume/status. No host wiring or browser behavior changes. Cargo.lock resolution, compilation and runtime verification pending.

R940 WIP: private boxed browser playback adapter and tuple AudioService; existing recorded/prepared playback and voice preview use the wrapper. Native output, runtime selection, local speech progress/seek consolidation and shared preview ownership remain pending. No dependency or test changes; compilation pending.

R939 WIP: development dictionary installation no longer retains persistent backups; temporary rollback lives in staging and is removed after success or successful rollback. Existing historical backups are untouched. Existing test expectations updated; compilation and native acceptance pending.

R938 WIP: random Qwen seeds per uncached inference attempt, up to three attempts on repeated-code loops, unchanged sampling and speaker, request-scoped exhaustion without disabling the loaded worker, info-level attempt logs and sampling cache identity v3. Diagnostic probe accepts explicit seeds. Compilation, inference/listening, Docs and native unpack acceptance pending.

R937 WIP: Yew formatting batch 10; 472 Rust files processed across ten batches. Formatting-only, conservative line-leading tags; inline/ambiguous syntax and compilation remain outstanding. See root handoff and engineering/yew-format-batches.md.

R936 WIP: Yew formatting batch 09; 250 Rust files processed across nine batches. Formatting-only, conservative line-leading tags; inline/ambiguous syntax and compilation remain outstanding. See root handoff and engineering/yew-format-batches.md.

R935 WIP: Yew formatting batch 08; 220 Rust files processed across eight batches. Formatting-only, conservative line-leading tags; inline/ambiguous syntax and compilation remain outstanding. See root handoff and engineering/yew-format-batches.md.

R934 WIP: Yew formatting batch 07; 190 Rust files processed across seven batches. Formatting-only, conservative line-leading tags; inline/ambiguous syntax and compilation remain outstanding. See root handoff and engineering/yew-format-batches.md.

R927 WIP: semantic API encapsulation rule recorded in agent and Rust standards. R926 clipboard already exposes asynchronous semantic methods with private navigator and clipboard accessor; all 13 consumers use methods, so no runtime changes were needed.

R926 WIP: shared typed browser clipboard capability and plugin-web `use_clipboard` hook replace direct text clipboard access in 13 consumers. Existing feedback, empty-text policy and request guards retained. No new tests or dependencies; build and runtime verification pending.

R925 WIP: random TTS selection moved from server to browser client with profile-specific shuffle bags and explicit speaker requests. Header diagnostics exposes local backend/capabilities and playback source notifications. Session pinning, retry pinning, complete lifecycle telemetry and runtime verification remain pending. No new dependencies or tests.

R923 WIP: Write Hanzi admits Endless in both Rust and dictionary catalogues, using the existing shared scheduler and step-keyed plugin. Dictionary regeneration and runtime verification remain pending; the shared 1,000-step limit is unchanged. No new tests, dependencies or schema changes.

R922 managed-service startup WIP: model coordinator now queues model resolution, retries the cross-process operation lock for up to 30 seconds, and releases access before parallel service launches. Native status exposes model preparation and guards abandoned/superseded starts. Local December 22 logs show successful CUDA speech startup; provider defaults and startup-time fallback are documented separately. Focused checks and remaining packaged runtime acceptance are in the root handoff. No dependency, schema, model, provider-default or personal-data changes; inherited task queue retained.

R921 implementation WIP: approved TODO-07/10 batch adds bounded recovery pages and honest fixed/endless progress, Sentence Bank response fencing, shared adaptive priorities, explicit reinforcement retrieval, candidate assessment ranking and a vocabulary candidate cache. The maintenance JavaScript fixture is formatted and split into named handlers. No personal reset, new presentation persistence, dependency change or DDL change. Acceptance and remaining family/exposure/source/image work are recorded in the root handoff; TODO-06/07/10 remain partial. The inherited queue still has ten indexed tasks plus three unindexed task documents; none were fabricated or removed.

R920 documentation WIP: approved adaptive material selection and pedagogical reinforcement implementation contract in TODO-10; TODO-07 clarifies icon-based recovery tiles and pagination. Active-development zero-backward-compatibility policy applies; no runtime or schema changes yet.

R919 documentation WIP: TODO-07 now tracks Practice session overview pagination, fixed/endless progress semantics and compact exercise cards. No runtime changes; existing queue discrepancy preserved.

R918 WIP: desktop Settings → Services → Managed services now includes an opt-in startup switch, persisted outside personal learning data. Enabled startup schedules AI, image and speech independently through the same model-configured start operation as manual controls. Native host and full WASM compilation, all 31 native service tests, and the focused Chrome desktop-bridge preference scenario pass. Packaged/model-backed startup acceptance remains open. TODO-06 remains partial because its language-plugin/language-pair requirements and acceptance are incomplete; no task was removed.

R917 WIP: shared default JSON file logging for speech, AI and image executables; correlated speech boundary measurements and configurable conservative loudness processing, with processing-specific cache identities. The reported Eric clip is PCM-identical to fresh 0.6B synthesis; upstream same-codebook decoding reproduces its quiet level. Seventy requested speaker/checkpoint cases produced sixty-nine outputs and one repeated-code rejection. Originals retained; default processing adds up to 6 dB without clipping. Fixed FLAC nominal-block metadata; cached and uncached production speech responses are byte-identical across restart. Listening, packaged Tauri and remaining service acceptance are open; see TODO-06 and the root handoff.

R916 WIP: Matching uses a seeded straight-edge polygon mesh, shared UI geometry/wrapper and centroid-based content placement. Existing exercise logic, audio and content retained. Rust compilation, browser visual/interaction acceptance, Docs generation and native unpack pending.

Persistent AI diagnostics remain tracked in [TODO-06](../todo/06-ai-language-capabilities.md#cross-service-task-persistent-ai-service-diagnostics). All three release services compile and create separate default logs concurrently across restarts. Shared initializer tests, AI contract tests and speech/image HTTPS lifecycle checks pass. Loaded AI runtime is blocked by the absence of a configured/discoverable GGUF checkpoint; packaged Tauri and listening acceptance remain open. Existing thirteen task files, ten indexed, are preserved; no unrelated task was removed or fabricated.

TTS onset investigation: corrected Eric/Dylan checkpoint language conditioning and neural cache identity; retained approved pronunciation sampling. Uncached 1.7B baseline reproduced the reported 4.40-second onset case; same-codebook upstream decoder comparison closely matched Rust output. Fourteen focused cases produced thirteen WAVs and one repeated-code guard rejection. Perceptual and broader pronunciation acceptance remain open. Five approved provisional-policy packages are paused behind this user-prioritized investigation.

R914 WIP sets Qwen Pronunciation temperature to 0.65, top-k to 25 and top-p to 0.90 for both stages. Seed 659 and repetition penalty 1.05 remain fixed. New requests bypass earlier pronunciation cache entries. Expressive is unchanged. Rust tests, build, Docs generation, native unpack and listening checks remain pending.

R913 WIP: production STT startup defaults to CUDA, matching TTS. Explicit ZIPEEK_STT_DEVICE=cpu remains supported. CUDA initialization errors remain explicit; automatic CPU fallback and actual-device telemetry are not implemented. Explicit-path test constructor retains CPU STT. Compilation, runtime acceptance, Docs generation and native unpack acceptance deferred; inherited task queue unchanged. No dependencies or data changes.

R912 WIP: moved local voice preferences and uncached editable previews to Playback using shared zipeek-ui SelectField, TextField, Button and IconButton. Automatically queries capabilities on entry; retains saved choices while loading. Diagnostics uses compact engine cards and distinguishes configured devices and default speakers. STT CPU is the explicit startup default; ZIPEEK_STT_DEVICE=cuda overrides it. Device-selection UI, actual device verification, fallback reporting, collapsible details and runtime acceptance remain pending. No dependencies or data changes.

R911 WIP: completed Matching tiles use recessed theme surfaces, subdued pair tints and muted labels; browser visual acceptance pending.

R910 WIP: capability-driven voice selectors in speech diagnostics, browser-local profile preferences, speaker overrides through HTTPS/native IPC and uncached tests for both profiles. Automatic refresh after restart, general expressive callers and runtime acceptance pending.

R909 WIP: explicit apply/restart speech command and UI; preflight validation, owned shutdown and endpoint readiness checks. Rollback, inference draining, cross-command fencing and loaded-model acceptance pending.

R908 WIP: repository Qwen checkpoint discovery and persistent local selection; controlled restart, rollback and inference acceptance outstanding.

R907 partial WIP: forward-compatible speech capabilities, configured checkpoint/device and engine/speaker diagnostics, uncached pronunciation test, explicit eSpeak profile identity and FLAC profile tag. Model catalogue/discovery, general last-request telemetry and runtime acceptance remain open.

Remaining-TODO source batch: shared/native Sentence Bank registry and reference admission, product-composed assessment capabilities, ordered form editing and form-owned evidence presentation; stricter Practice catalogue contracts and deterministic assignment review diagnostics. E5-A1 direct ownership inventory documented. No DDL, dependency or personal data changes. Compilation-only verification requested; runtime acceptance, sentence ZDF methodology, E5 settlement and Practice cache/exposure decisions remain open.

R906 partial WIP: restored native five-speaker selection, startup defaults, request overrides, checkpoint discovery, independent sampling and speaker-aware service cache; retained R905 projection. UI, instruction conditioning and acceptance outstanding.

R905 partial WIP: native CustomVoice configuration accepts 2048-wide talker with 1024-wide predictor; residual embeddings retain talker width and predictor inputs use checkpoint projection. Existing model environment override retained. Instruction conditioning, speaker preferences, UI and runtime acceptance outstanding.

R901 WIP: Pronunciation now prepares a seeded selected-vocabulary prompt with a local synthesized reference. Fixed/endless hosts, compact live microphone feedback, local recorded-audio transcript checking and unscored continuation share the regular session lifecycle. Removed the generic Catalogue presets panel while retaining typed defaults and saved configurations. Catalogue regeneration and native/WASM/browser acceptance pending.

R900 WIP: generated speech persistence saves recovery WAV before compression and publishes FLAC without write-time verification; normal disk playback uses a dedicated decoder and can reuse recovery audio. Removed redundant filename prefix while preserving existing digests, added native folder opener and compact paginated memory/disk inspector. New protocol requires coordinated service and host rebuild. Actual Qwen codec reproduction and runtime acceptance pending.

R899 WIP: vocabulary category catalogue now consumes the selected manifest-verified filesystem source without a compiled copy or global cached catalogue. Artifact export derives hierarchy order from imported rows. Existing taxonomy version, lexical-source checksum validation and physical schema retained; compile and DuckDB acceptance pending.

R898 WIP: grammar catalogue, functions, realizations, typed feature/slot constraints, examples and candidate markers are dictionary-owned. Removed pedagogy grammar build script and all generated arrays; Practice and translator use sparse stable IDs and DB targets. Regenerate/install dictionary; no personal reset performed. Existing Mandarin generation remains capability-specific; full linguistic validation, localized presentation and workflow acceptance pending.

R897 WIP: Matching uses seven theme-derived categorical tints, shared by both cards of each pair, with readable text and disabled selection/audio. Existing layout and continuation retained; visual and runtime acceptance pending.

R896 WIP: shared automatic continuation hook and persisted exercise settings; enabled for completed Matching and correct Multiple Choice only. Exit confirmation and transition suspension; existing assessment ticket reused. Other exercise integrations and runtime acceptance pending.

R895 WIP: explicit pronunciation and expressive synthesis profiles through client, HTTP, coordinator, worker, Qwen sampling and cache identity. Experimental presets; existing callers default to pronunciation. Live quality benchmark, content verification and bounded retry remain outstanding. No compilation or model execution.

R890 WIP: configurable Multiple Choice Pinyin, manual pronunciation and prompt autoplay; scoped speech cancellation and conservative recognition evidence; Matching reading-aware playback and cue suppression. Source-only, acceptance pending.

R889 partial WIP: vocabulary-generated Sentence Builder. Added selectable generated source, vocabulary planning, conditional AI admission, generated challenge persistence and local rendering using the existing validated Translation sentence generator. Built-in and saved paths remain. Dictionary reference catalogue adds a vocabulary preparation and AI service row; regenerate/install dictionary before use. No DDL or dependency changes. Grammar-only/combined generation, unified source selector and lexical/grammar evidence remain outstanding. No Rust compilation, live AI, browser, dictionary generation, Docs generation or native unpack acceptance performed.

Write Hanzi Practice now selects one eligible character occurrence per word and rotates the session-seeded vocabulary pool per configuration. Continue submits only that character; standalone Studio is unchanged. Source WIP; compilation and browser acceptance pending.

Approved native visual scheduling and assessed-image cutover remain incomplete. Current implementation removes unconditional lexical Kaikki retrieval, requires evidence-gap tool arguments, adds bounded successful-result reuse and separates transport timeout from session deadline. Same-outcome visual reassessment is fixed; outcome-changing reassessment reproduces a DuckDB foreign-key limitation under the required unchanged schema and atomic transaction. TODO-11 retains the failing regression and remaining coordinated implementation; no task accepted.

R886 documentation-only WIP: deployment target runbooks, browser/Pages workflow distinction and Linux CI packaging correction; platform acceptance remains open. R885: reconciled Browse, Word Sets, motion and database provider ownership against current Rust source; removed obsolete Browse paths, debounce and provider-scope descriptions. R884: all 41 workspace member names and dependency-name sets checked, missing TLS feature declaration documented, Docs route and transport contracts corrected; static inline link/heading scan passed. R883 introduced explicit component/state/provider decisions, icon-first information density and evidence-based documentation quality gate added. Targeted provider source inspection completed; exhaustive claim-level audit and numerical quality certification remain outstanding. Prior R882 article inventory and explicit source-reference scan completed, with targeted recording, E2E, provenance and AI timeout corrections. Exhaustive claim-level review remains open; source remains the R859 implementation. Reconciled Practice registry/coverage, game catalogue, 27 open issues, coding standards, architecture data flows and documentation navigation. Split large editorial, crate, decision and future contracts into owning modules. No task accepted or removed. Runtime and publication gates remain open.

The earlier source checkpoints include ranked Type/Character Builder/Word Mosaics selection, language-aware evidence and assessment contracts, registry/service dispatch, relational projections and extensive import/markup cleanup. These remain uncompiled in this handoff; prior native/WASM build evidence does not establish current acceptance. Inherited MSI, native/WASM, dictionary and full runtime gates are preserved in the root handoff.

Compiler editorial metadata synchronized with the 700-category catalogue; static comparison passed, db-compile acceptance pending.

## Active priorities
- Sentence difficulty is unassessed; independent labels removed. ZDF sentence methodology and integration remain open (TODO-04).

- **Sentence Bank:** active relational annotations, language-tagged primary text, separate pronunciation, translation and proficiency rows; Generic ordered written forms and registry-driven editor implemented, with optional explicit Mandarin assessment. Database-generated numeric identities and scalar occurrence spans implemented. Generic pronunciation/translation and proficiency collections, revision-bound provenance fields, form-owned occurrences and fingerprint-scoped lexical references are present in core and relational storage. Next: verify registry and repository boundaries, complete provenance lifecycle, alternate-form provider annotations, presentation and stable identity reconciliation; coordinate native/WASM plans, AI and UI. No parallel schema. Explicit development personal-store reset required; no reset performed.
- **Linguistic architecture:** E5-A1 inventory coordinates with Sentence Bank reference work; E1–E4 source WIP, E6–E9 outstanding. See [roadmap](linguistic-architecture-roadmap.md).
- **Practice catalogue:** R859 assessment-aware ranked vocabulary selection source WIP; session cache and cross-session exposure remain open; P18/P19 source WIP; specialized Matching, Type and Multiple Choice controls, exact material suitability, presentation metadata, live admission and aliases remain open.
- **Presentation and plugins:** DP7 partial, remaining declarative presentation and product composition/capability isolation pending. See [presentation roadmap](presentation-roadmap.md) and [plugin policy](decisions/plugin-policy.md).
- **Handwriting:** W8/W9 acceptance and remaining extraction pending.
- **Taxonomy:** 700 definitions, 66 roots, routine expansion closed. Assignment coverage and overlap audit remain open. Run `db-compile`, regenerate and install dictionary; physical schema version remains 1.

- **Refinement diagnostics:** compact main header with aggregate queue totals and retained worker/report controls implemented; WASM compilation passed. Task 11 visual and interaction acceptance remains open. Also queued primary-source-first evidence admission, duplicate lookup/provenance prevention, category retrieval investigation and transport timeout versus session deadline diagnostics.

Detailed next work: [active implementation queue](../todo/README.md).

## Remaining engineering work

- Practice cross-store transactions, bounded journal, cross-tab/reset races, OPFS failure paths; simulator fencing and worker lifecycle.
- Recording and speech resource ownership, native updater/shutdown, service isolation, shared UI/accessibility and remaining exercise orchestration.
- Sentence Bank maintenance, backup/restore, persistent bookmark reconciliation and transformation cache.
- Editorial reconciliation, lossless export, numeric Pinyin protocol, alternative character forms, sense-specific Practice selection, database-backed course content.
- Generator diagnostics, offline test isolation, native unpack safety and Windows sidecar access recovery.
- AI Tutor deferred pending prerequisites and explicit implementation approval.
- See [technical debt](technical-debt.md), owning specifications and root `RELEASE_NOTES.md` for detailed inherited unresolved checkpoints.

## Acceptance gates

- Rebuild native and WASM, run formatting, Clippy, relevant unit and DuckDB tests, and browser/desktop E2E at both base paths.
- Verify dictionary installation, Browse/FTS, Practice, personal storage, optional services, and Docs generation/search/navigation.
- Source changes are not runtime acceptance. No dependency changes or personal data deletion in this checkpoint.
