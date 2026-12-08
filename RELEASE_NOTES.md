# R816 WIP — Native refinement and database readiness

Archive: `zipeek-R816-WIP-native-refinement-onboarding.zip`

Base: `zipeek-R816-WIP-baidu-pacing.zip`

- Add a debug-only Tauri-managed refinement service and typed start/stop/status/enqueue/history commands, with cooperative cancellation, persistent recovery, priority scheduling, local evidence prefetch, registered lexical research tools and revision-checked updates through the existing database actor.
- Add development diagnostics with native worker controls, provider/index status, job and tool activity, and persisted history. Gate landing and onboarding progression on a validated dictionary, with recovery details and retry. Preserve incompatible operational copies rather than deleting user data.
- Author native and browser regression cases. Rust compilation, formatting, tests and live inference are not verified here. Existing-entry and existing-sense correction only; unresolved raw-only jobs are deferred. No canonical dataset, identity ledger or learning-data reset. No dependency version upgrades.

---

# R816 WIP — Typed lexical source providers

Archive: `zipeek-R816-WIP-typed-lexical-sources-20261208-003003.zip`

Base: `zipeek-R816-WIP-lexical-sources-20261208-001834.zip`

- Refactor the complete `zipeek-lexical-sources` crate into private, focused modules. Baidu separates typed Serde DTOs, bounded transport, cache persistence and evidence projection. Kaikki separates index header and record DTOs, streaming index publication, pointer format, bounded lookup and Mandarin projection.
- Replace `Vec<Value>` and dynamic projections with typed `EvidenceEntry` variants, sense/readings/relations/example DTOs and typed match/language scope enums. Tool registration serializes a typed schema and outcome through the existing protocol. No `json!()` calls, code comments or `pub(super)`/`pub(crate)` declarations in the crate. Ordinary `pub` inside private modules with explicit crate-root exports; private construction details remain private.
- Retain exactly one opaque raw Baidu JSON payload for complete response caching and fingerprinting; no field-by-field dynamic JSON traversal. Preserve cache envelope/version, index version and binary pointer layout, tool name/arguments, desktop command names and provider permission gates. Empty optional fields may be omitted/reduced in bounded evidence; oversized optional Baidu metadata no longer discards the first core meaning solely because of the size budget. Unsupported response shapes produce typed errors. No live endpoint or licence validation.
- Independent Python streaming audit of all 328,919 supplied Kaikki records found zero projected field-type mismatches. Eleven Rust regression tests authored/retained, including fixtures, typed evidence round trips, invalid DTO shapes, cache preservation and oversized optional evidence. These are not executed Rust tests. Cargo, Rustfmt, Clippy, native/desktop execution, live Baidu and Docs generation/validation unavailable in this environment.
- No external dependency or Cargo.lock changes, canonical/source dataset modifications, learning-data modifications, database rebuild, provider activation, or background worker/diagnostics integration. Existing AI and native app code are retained. Kaikki JSONL and generated caches remain excluded. WIP, not an accepted release.

---

# R816 WIP — Native lexical sources and indexed Kaikki

Archive: `zipeek-R816-WIP-lexical-sources-20261208-001834.zip`

Base: `zipeek-source-0.1.0-20261208-000200.zip` (latest supplied source snapshot).

- Add `zipeek-lexical-sources`, a native read-only provider service with persistent 20-byte Kaikki source pointers, 256 sorted shards, streaming source SHA-256, source-stamp reuse, exact-form and tagged orthographic alias verification, conservative Mandarin filtering and bounded evidence. No full JSONL import or browser memory load.
- Add permission-controlled Baidu Hanyu cache-first adapter for the supplied endpoint/response shape, disabled by default; cache identity and freshness validation, atomic cache writes, response bounds and process-local pacing. No live Baidu test, permission determination, automatic crawl, database mutation or new external dependency versions.
- Add desktop native shared service, status/index/lookup IPC, optional asynchronous startup indexing, CLI smoke commands and adapter for the existing AI tool registry. No new refinement scheduler or diagnostics tab; the worker remains a separate outstanding integration. Preserve all previous AI workflows and dictionary/learning data.
- Independent Python audit of the original supplied 1,214,692,243-byte Kaikki JSONL: all 328,919 records parsed; 328,918 indexable, 461,932 pointers, 133,014 alias pointers, 9,238,640 pointer bytes. Selected offset retrieval passed, including both script forms of common headwords and the dialect-only 粗粕 record. This audit is not a Rust runtime benchmark.
- Authored eight Rust regression cases (five crate-level and three Baidu module tests). Cargo/Rustfmt, Rust tests, desktop execution, live Baidu and Docs regeneration unavailable here because the Rust toolchain is absent. Workspace lockfile adds only the local crate and app dependency edge. See `crates/zipeek-lexical-sources/README.md` for configuration, cache/index recovery, source-identity caveats, license gates and smoke tests.
- Kaikki JSONL, generated indexes and caches are not included. The original source dataset remains local and unchanged. Existing pack exclusion and file-by-file installation for dictionary data are retained. WIP source handoff, not an accepted release.

---

# R816 WIP — Category retrieval and lexical deferral policy

Archive: `zipeek-R816-WIP-category-retrieval-20261207-193731.zip`

Base: `zipeek-R816-WIP-lexical-contract-reset-20261207-190615.zip`

- Add 312 curated phrase aliases for 28 existing active taxonomy slugs. Search primary independent source glosses separately for phrases, support simple plurals, combine exact keyword and inclusion-only text matching with explicit domains and ancestor fallback. Retain the 24-candidate cap and active scoped identifiers. Log actual source glosses and ranked candidate IDs at debug level. Aliases suggest candidates only; do not assign categories or bypass exclusions. No embedding service, extra LLM call, new dependencies or taxonomy changes.
- Strengthen system and task instructions: missing category, grammar or corroboration metadata and source review flags are not reasons to defer otherwise supported meanings. Empty optional arrays are valid; preserve multiple independent senses. Genuine unresolved lexical identity/meaning conflicts and compiler-owned abbreviation-scope review remain. Strict response and canonical validation and the failure breaker remain enabled. Prompt compliance must be measured, not assumed.
- Narrow `CandidateStore::publish` visibility to the refinement module to address the reported private-interfaces warning.
- Corpus manifest v6 and run manifest v4 prevent mixing old editorial decisions with new ones. Stop the active writer and use `cargo make db-refine-reset`, or select a fresh workspace to retain the benchmark. No changes to reconciliation graph, source data, canonical files, dependencies or personal data. Reset remains explicit and logs remain outside the workspace.
- Authored real-taxonomy regression tests for terrier, barbel, medical syndrome, emergency number, osmium, alias phrase boundaries and active category scope. Independent Python reproduction of the ranking passed nine representative fixtures and phrase boundary assertions. All aliases target existing active taxonomy slugs. Native Rust compilation, formatting, tests, Docs index regeneration and new model benchmark were not run: Rust toolchain unavailable here. This is a WIP, not an accepted release. Embedding retrieval, full taxonomy synonym coverage, typed deferral reasons, provider-specific reasoning, workspace discovery and adaptive scheduling remain outstanding.

---

# R816 WIP — Lexical contract and explicit refinement reset

Archive: `zipeek-R816-WIP-lexical-contract-reset-20261207-190615.zip`

Base: `zipeek-R816-WIP-scheduler-borrow-fix-20261207-183150.zip`

- Addresses the supplied Qwen3.5-9B run in which provider response text completed with zero reported reasoning characters but three consecutive lexical drafts exhausted repairs because ordinary entry kinds carried expression subtypes. The new model-facing response uses an empty or singleton `proposals` array with a single constrained `classification` string, one or more senses, and eligible source selectors. The compiler maps that enum to the existing canonical kind and optional expression subtype. A deferral has no proposal fields. The canonical dictionary schema is unchanged; strict canonical and semantic validation and the three-failure breaker remain enabled.
- Replace independent model-selected snapshot and record identifiers with local integer selectors bound to exact eligible source pairs. Deduplicate eligible selections; reject out-of-range selectors. Do not automatically attach evidence merely because a spelling matches. Matching corroborating sources are not themselves a reason to defer. Repair instructions identify selectors as well as IDs. Editorial accuracy and reduction in unnecessary deferrals must be established by live review; prompt changes do not guarantee correct classification.
- Extend read-only `db-refine-check` with actual lexical response schema probes for an ordinary word and an expression, source selector mapping and detection of reported reasoning when disabled reasoning is requested. Existing native tool and generic schema probes remain. Probe completions are capped at 2,048 tokens or the smaller configured allowance. These are compatibility fixtures, not a quality or throughput benchmark.
- Add `cargo make db-refine-reset` / `corpus-reset WORKSPACE`. It initialises an absent configured workspace, or verifies a recognised version-2 through version-5 detached corpus manifest, obtains the stable writer lock and prepares a replacement in a sibling staging directory before replacing known generated entries. Reset refuses active writers, protected paths, links, unknown top-level files and detached accepted output. On failed moves it attempts rollback and preserves remaining staged data. It removes the old staged data only after reopening the new workspace. No universal atomic power-loss guarantee; stop all refinement commands first. Reset logs are timestamped separately outside the workspace. Init and resume remain non-destructive. No migration required or implemented.
- Corpus manifest version 5 and window run version 3 deliberately reject reuse of the former lexical contract. Use the explicit reset or select a new workspace. Reconciliation algorithm and expected plan counts unchanged. No canonical data, personal data, original source snapshot or dependency pin changes.
- Authored regression cases for valid classification combinations, invalid ordinary-word subtype, deferral shape, eligible source selection and deduplication, reset inventory, active-writer rejection, replacement and rollback. Cargo/rustc/rustfmt unavailable here: attempted format, compiler check, tests, Docs generation and Docs validation did not run. Makefile parsed and archive inventory, unchanged bytes and UTF-8 filenames independently verified. Native Windows reset, live Qwen compatibility and throughput unverified. This is an unaccepted WIP, not a verified release.
- Outstanding: adaptive concurrency, cross-window scheduling, comprehensive annotation handling, automatic sense-level reconciliation, prioritisation, concurrent example enrichment and representative model quality/throughput benchmarks.

---

# R816 WIP — Scheduler borrow fix

Archive: `zipeek-R816-WIP-scheduler-borrow-fix-20261207-183150.zip`

Base: `zipeek-R816-WIP-identity-aware-reconciliation-20261207-181803.zip`

Scheduler borrow-checker correction for reported E0502: compute the refill condition before inspecting the queue head, and inspect the head immutably. Active and ordered limits, publication ordering, workspace version and fingerprints unchanged. Existing regression tests retained; native compilation and tests remain blocked here by missing Cargo.

---

# R816 WIP — Identity-aware reconciliation

Archive: `zipeek-R816-WIP-identity-aware-reconciliation-20261207-181803.zip`

Base: `zipeek-R816-WIP-refinement-reliability-20261207-180229.zip`.

- Pure orthographic references exclude their own exact-duplicate representative from candidate selection. Self-only references remain typed cycles. Ambiguous candidates that independently converge on one non-abbreviation definition-bearing terminal are reconciled deterministically; mixed definitions, unresolved branches, distinct terminal identities and uncertain abbreviation scope remain explicit deferrals. Existing spelling conflict and exact form/provenance validation remain in force.
- Independent Python audit of the pinned 125,492 records reproduces the previous plan and projects 114,791 lexical groups, 2,391 linked records, 8,310 unresolved records (609 fewer), 316 ambiguous targets (342 fewer), 2,681 spelling conflicts and 30 abbreviation attachments. 41 ambiguous representatives promoted in one additional round. Actual pinned aliases 194, 227 and 249 resolve to 35987, 51068 and 66268; 159/87664 remain mixed-definition review. Native execution has not confirmed this projection.
- Includes previously authored bird/chemistry domain hints, taxonomy subtree prioritisation and conditional gloss-marker removal; scientific names and meaningful restrictions are not mechanically stripped. Correct model category assignment and scientific-name preservation still require review. Separates active scheduler limit from total ordered slots (2x concurrency); publication remains ordered. No measured speedup for this new scheduler yet.
- Corpus version 4 intentionally rejects previous plans. Start a new workspace; no migration. No source dataset bytes, canonical dictionary data, dependency pins or personal learning data changed. Existing version-4 crash recovery remains required.
- Authored regression cases cover self/duplicate matches, converging candidates, unresolved branches, mixed definitions, abbreviation protection, deterministic ordering, actual pinned records, domain examples and scheduler utilisation. Cargo unavailable: formatting, compiler check, Rust tests and Docs generation/validation not run. WIP, not accepted.
- Remaining: sense-local mixed-reference resolution, ambiguous cyclic branches, wider annotation coverage, compiler-owned optional source attribution, adaptive concurrency, cross-window scheduling and learning-priority acquisition.

---

# R816 WIP — Refinement reliability

Archive: `zipeek-R816-WIP-refinement-reliability-20261207-180229.zip`

Base: `zipeek-R816-WIP-refinement-run-logs-20261207-174942.zip`.

- Supplied fresh run confirmed the version-3 plan, 91 published candidates, 100 committed source records and eight deferred records after about 482 seconds. All 113 lexical requests in the captured run received HTTP 200; 13 model repairs included ten related-source errors. Four more jobs were generating at the last logged event. This is a sample of lexical acquisition, not fully enriched dictionary acceptance.
- Structured inference retries transient HTTP/transport failures and deadlines up to three total attempts per model-output attempt, with bounded staggered exponential delay. Model repair remains independent. Request-builder errors are permanent. Transport errors retain URL-redacted sources and safe timeout/OS classifications. No new dependency or secret logging.
- On exhausted transient/deadline failure during ordered lexical preparation, stop new scheduling and finish existing slots so successful stages can persist. Preserve source order and the primary failure; log additional failures without publishing past the failed source owner. Resume is still required after exhausted retries. Hard cancellation remains immediate.
- Deduplicate only exact eligible optional related-source pairs; invalid pairs, invalid deferral shapes and all existing validation remain enforced. Correct window throughput denominators to count newly completed final record checkpoints rather than recovered final checkpoints. Intermediate stage recovery can still contribute to fresh checkpoints.
- Preserve current version-3 workspace, request schema/fingerprints, pinned sources, dependency files, canonical and personal data. No new workspace reset required by this change. Added focused retry, permanent failure, exhaustion, scheduler drain and source claim regression cases. Adaptive concurrency, Retry-After, tool-research retries, conditional schema constraints and larger reconciliation work remain outstanding.
- Cargo, rustc and rustfmt are unavailable; attempted formatting, compiler check, affected tests and Docs commands were blocked before execution. New tests and runtime behavior are unverified. ZIP inventory, unchanged bytes and UTF-8 paths verified during packaging. WIP, not accepted.

---

# R816 WIP — Independent refinement run logs

Archive: `zipeek-R816-WIP-refinement-run-logs-20261207-174942.zip`

Base: `zipeek-R816-WIP-typed-reference-reconciliation-20261207-174115.zip`.

- Capability check, corpus refinement and enrichment each create a unique timestamp/PID log under `target/logs/refinement/`; exclusive creation protects prior log files and the path is printed at startup. Log history survives deletion of the detached refinement workspace. Unix UTC seconds and fractional nanoseconds avoid new dependencies; no mutable latest.log alias. Direct logging retains default append/rotation semantics unless per-run mode is explicitly enabled.
- Added command start/completion/failure elapsed diagnostics and refinement reconciliation digest. Existing model, concurrency, checkpoint and publication fields remain; no raw reasoning or credentials added. No change to scheduling, workspace format, canonical or personal data, source datasets or dependencies.
- Added focused timestamp naming, configuration and non-overwrite regression cases. Cargo/rustc unavailable: formatting, native compilation, tests, Docs index and runtime acceptance not run. ZIP contents, root layout, UTF-8 names and TOML configuration checked independently. WIP, not accepted.

---

# R816 WIP — Typed reference reconciliation

Archive: `zipeek-R816-WIP-typed-reference-reconciliation-20261207-174115.zip`

Base: `zipeek-R816-WIP-refinement-throughput-20261207-172201.zip`.

- Directional reference parsing recognizes abbreviation-of and reverse abbreviation-to spellings, same-reading variants, see-also and pronunciation annotations. The immutable reconciliation plan records raw annotations and typed exact/ambiguous/missing/invalid target lookup results. Source context is available across scheduling windows without waiting for a refined target.
- Pure abbreviation and variant chains resolve to one deterministic owner with the full definition as preferred; explicit abbreviation form kind, exact reading, HSK and source provenance are preserved. Ambiguous scope, conflicting alias spelling and cycles defer; multi-sense model output triggers a typed group scope deferral. Mixed abbreviation or orthographic-reference definitions remain pending. Independently defined reverse abbreviation, see-also and pronunciation records retain their own jobs. Separate directed canonical relationship installation, sense-local attachment for polysemous entries and scheduling requiring refined target outputs are not yet implemented.
- Status includes planned abbreviation members, unresolved disposition reasons and target lookup outcomes by relationship kind. Ordered publication, candidate identity allocation, strict validation and existing throughput controls remain. Current corpus workspace version 3 intentionally rejects older version-2 workspaces. Start fresh using a new `ZIPEEK_REFINEMENT_WORKSPACE`; no migration or deletion required. Canonical and personal data, source bytes, Cargo.lock and dependency versions unchanged.
- Independent Python audit of the pinned 125,492-record snapshot reproduced the previous graph exactly (113,688 entities, 1,991 linked, 9,813 unresolved); revised-rule projection 114,506 entities, 2,067 linked, 8,919 unresolved, 30 abbreviation source members. This is not native Rust execution; actual planning and publication must be verified locally. The archive snapshot uses LF while its declared historical SHA-256 matches CRLF bytes; unchanged from both supplied bases, and the compiler pins actual bytes in the workspace baseline.
- Authored focused parser, graph, pinned snapshot/provenance, concurrent owner scheduling and cross-window deferral regression cases. Cargo/rustc unavailable; formatting, compilation, native tests, Docs index regeneration and live inference/Windows acceptance not run. ZIP member integrity, unchanged source contents, UTF-8 path encoding and archive naming/layout checked separately. WIP, not accepted.

---

# R816 WIP — Refinement throughput

Archive: `zipeek-R816-WIP-refinement-throughput-20261207-172201.zip`

Base: `zipeek-source-0.1.0-20261207-170258.zip`.

- Bounded concurrent lexical jobs (default four), ordered publication, deterministic local supplementary evidence by default, optional model research, deferred enrichment by default, concurrent difficulty scheduling and combined subjective metrics.
- Optional completion caps, provider exhaustion recovery for supplementary research, bounded structured repair, stage-specific model/reasoning controls, conservative reading normalization, incremental validation and partial-window diagnostics.
- Existing checkpoint envelopes, candidate identity order, journal, source integrity verification, dependency pins and canonical/personal data retained. Existing workspace should be backed up before local acceptance; no restart from zero required by design.
- Regression cases authored. Cargo unavailable: formatting, compilation, tests, Docs generation and validation commands could not execute. No live inference, performance benchmark or Windows recovery acceptance. Archive integrity and unchanged member contents verified separately. WIP, not accepted.
- Remaining: overlapping acquisition/enrichment in one invocation, independent example concurrency, per-metric checkpointing, prompt caching, immutable snapshot hashing optimization, provider benchmarks and quality calibration. Default local evidence changes research selection; opt into model mode when needed. Provider limits and stage deadlines remain.

---

# R816 WIP — Classifier CSV evidence and independent enrichment

Archive: `zipeek-R816-WIP-classifier-csv-enrichment-20261207-164912.zip`

Based on the `162807` validation/enrichment recovery archive.

- Extracted explicit standalone and gloss-local CC-CEDICT classifier annotations from the pinned 125,492-record source: 147 distinct spelling/reading triples, 2,074 evidence rows and 1,538 annotated source records. Added tracked UTF-8 CSV evidence, provenance metadata and CC BY-SA 4.0 attribution. Source checks reconstruct and compare typed rows.
- Added exact form-pair, reading, source-ownership and sense-scope resolution, typed review/usage/provenance states, duplicate detection, editable CSV with pending/accepted/rejected decisions, and digest-bound detached acceptance into existing lexical classifier references. Generated forward/reverse indexes, preserved review metadata and prior identity evidence. Existing canonical data and candidate journal unchanged.
- Added independent per-entry AI classifier suggestions using existing strict structured inference, bounded repair, typed stage/draft errors, shortlist and input-bound immutable checkpoints. Suggestions are pending, not accepted. No mandatory classifier inference gate added to corpus refinement.
- Added cargo-make tasks `db-classifiers-check`, `db-classifiers-export`, `db-classifiers-review`, `db-classifiers-suggest`, `db-classifiers-validate`, `db-classifiers-accept`. See `docs/dictionary-data/vocabulary/classifiers.md` for paths, review workflow and environment settings.
- Authored regression cases for pinned extraction, inline scope, malformed annotations, numbered Pinyin, ambiguity, variant sense constraints, changed evidence, duplicate links, CSV empty optional IDs and invalid AI-selected pairs. Explicit imports used in new code. No dependency changes.
- No compilation, formatting, tests, live inference or Docs index regeneration run per owner workflow. Whole-corpus classifier scheduling, dynamic Classifier Market questions, richer runtime association metadata and browser classifier explorer remain outstanding. No installation or promotion authorized. Local acceptance required.

---

# R816 WIP — Validation and enrichment recovery

Archive: `zipeek-R816-WIP-validation-enrichment-recovery-20261207-162807.zip`

Based on the actual Codex source archive `zipeek-source-0.1.0-20261207-155639.zip`; retains its reconciliation, independent enrichment and incremental 10,000-entry candidate journal.

- Validate JSON Schema before typed and semantic validation. Separate partial-example recovery from validators; invalid schema and fatal errors cannot publish partial results.
- Validate mandatory lexical candidates against canonical constraints before checkpoint/journal publication, classify model-owned validation failures for bounded repair, and revalidate restored lexical outcomes. Candidate payload must match the derived proposal.
- Preserve monotonic retained-example prefixes, cumulative pending-stage attempts and stage-specific failure classification. Reserve examples from interrupted windows against other owners while keeping checkpoint fingerprints separate from current duplicate detection.
- Reject oversized configured model provenance early. Preserve existing data, dependency pins, 20,000-token defaults and compatible stage formats. Authored targeted regression cases.
- Resume active windows with `cargo make db-refine`; `cargo make db-refine-enrich` still revises completed windows only. Full identity migration, cross-source reconciliation, concurrency, exact tokenization and broader error/style cleanup remain outstanding. No compilation, Rustfmt, tests, benchmarks, live inference or Docs-index regeneration performed. Static implementation only; local acceptance required.

---

# R816 WIP — Deterministic lexical reconciliation and typed group outcomes

- Builds the complete pinned CC-CEDICT reference graph before inference, resolving unambiguous same-reading sole-gloss variants (including forward references and chains) and exact duplicate records. Keeps the definition-bearing preferred form distinct from the earliest source ordinal used for group scheduling. Does not merge unrelated homographs, changed readings, ambiguous targets or mixed definition/reference records without review.
- Uses typed source reference kinds, reconciliation issues, compiler reconciliation errors, deferral reasons and corpus coverage errors. A successful group produces one identity-free proposal, with all contributing CC-CEDICT records assigned by the compiler to their exact preferred or variant forms; variant HSK evidence is form-local. Model proposals cannot assign form identities. Existing source/protocol/physical search infrastructure already supports alternate forms; no database is regenerated here.
- Persisted version-2 `reconciliation.json` and digest-bound corpus/run manifests. Group-aware record checkpoints distinguish proposed, deferred and linked members; complete windows validate owner and provenance, duplicate spellings and cross-window deferred ownership. Status reports entity and source counts separately.
- Actual pinned pair `72160 犯怵` and `72163 犯憷` (the quoted 72283/72286 are not the pinned ordinals). Authored regression fixtures for the pair, chains and forward targets, missing/ambiguous targets, cycles, different readings, exact duplicates, conflicting homographs, provenance tampering and linked members across windows.
- Cargo-make defaults move to `target/dictionary-refinement-reconciled` with `target/dictionary-refinement-reconciled.log`. Stop the old run; `cargo make unpack`, `cargo make db-refine-init`, `cargo make db-refine`. Old workspace and existing canonical JSONL are retained, not migrated. 20,000-token context, dependency pins, 50-source-record windows, and 10,000-entry explicit candidate JSONL export remain unchanged.
- Not implemented: ambiguous/sense-specific/homograph merge adjudication, cross-source entity reconciliation, form-specific difficulty profiles, incremental JSONL materialisation or active identity migration. No compilation, tests, Rustfmt, live inference or Docs regeneration performed at user request. The WIP is not compiler-verified.

---

# R816 WIP — Scoped lexical validation and optional-research consistency

- Addresses the reported record 1 failure after a schema-valid lexical response: optional research no longer controls access to the authoritative active taxonomy. Compiler deterministically ranks up to 24 complete category definitions, includes their exact IDs in the lexical schema, and requires empty unsupported reference arrays. Grammar/source claims still require eligible correlated evidence and pinned catalogue/source matching; never fabricate references.
- Added typed semantic lexical errors for invalid categories, grammar/source pairs, invalid shape, blank/duplicate values and unsupported expression subtypes. All model draft validation runs inside one bounded repair loop before stage checkpoint publication. Difficulty rationale and example validation share this contract; schema authoring, transport, deadlines, context budgets and repeated empty stops remain distinct hard failures.
- Removed the stale mandatory positive tool-call count at record commit. Zero calls with empty tool metadata are valid, with the exact pinned primary reference and canonical validation still mandatory.
- Invalid model drafts after repair are explicitly deferred with the diagnostic; stop before deferring the third consecutive generated-record repair exhaustion in an invocation. No automatic approval or omission; prior checkpoints retained. Readiness probe now covers integer enums and forced empty arrays as well as the original correlated marker.
- Existing record 1 research checkpoint can resume (lexical draft was rejected before publication). Lexical prompt/schema fingerprint changes; stale saved lexical drafts from older incomplete workspaces are deliberately not overwritten. Category shortlist is heuristic; linguistic correctness remains an editorial review responsibility. Canonical data, dependency pins, 20K context and 10K export capacity unchanged. Incremental JSONL materialisation is not implemented by this fix.
- Authored regression cases for actual first-record taxonomy candidates, zero-tool commit metadata, no-evidence category/grammar/source scope, valid correlated links, duplicate/mismatched pairs and typed rejection. No compilation, formatting, tests, live inference or Docs index regeneration performed at user request.

---

# R816 WIP — Optional supplementary research

- Fresh-corpus record 1 failed after two identical clean reasoning-only stops before any tool call, despite a passing strict preflight.
- Added explicit optional supplementary evidence collection with typed `NoSupplementaryEvidence` termination. The compiler can continue from its pinned primary source and deterministic match metadata without inventing tool results or repeating a clean empty request. Empty supplementary transcripts are durable; prior checkpoint fingerprints are unchanged. Strict chat and mandatory preflight remain strict; rejected-only sessions, transport failures and invalid lexical references still fail.
- Added HTTP JSON/SSE regression fixtures for initial clean stops and mandatory-evidence rejection. No compilation, tests, formatting or live inference performed. Existing corpus workspace can resume; canonical data, dependencies and JSONL export behavior unchanged.

---

# R816 WIP — Fresh corpus refinement tasks and 10,000-entry JSONL batches

- Implemented `corpus-init`, `corpus-refine`, `corpus-status`, `corpus-validate` and `corpus-accept`, with matching `cargo make db-refine-*` tasks and automatic native log configuration.
- Fresh detached seed excludes existing lexical data, omissions, examples and difficulty assessments; preserves source inventory, taxonomy, grammar, methodology and reserves all previous entry/sense/sentence IDs. No active dataset changes.
- Continuous sequential scan from CC-CEDICT record 1 uses one source index and inference runner, bounded 50-record checkpoint windows, completed-prefix reconstruction, cross-window duplicate evidence checking, rolling example fingerprint and OS workspace lock. Typed corpus, record, cancellation and runtime errors preserve failure context.
- Exact reviewed collection digest required for detached candidate export. Reuses existing proposal validator and candidate exporter; all new rows remain pending. Numbered JSONL load/export/candidate capacity is now 10,000 entries.
- Regression tests authored. No compilation, test execution, Rustfmt, Docs-index regeneration or live inference performed per user request. Cross-reference merges, review amendments, five-source closure and active identity migration remain outstanding. Existing dependency versions and active canonical JSONL unchanged.

---

# R816 WIP — native file logging and canonical example repair

Archive: `zipeek-R816-WIP-native-logging-example-repair-20261207-140526.zip`

- User-reported local Qwen3-14B trace confirms successful native research, lexical structured output and both vocabulary difficulty groups under the configured 20,000-token context budget. Three stage checkpoints were written. Final example validation failed at record 2976 because the Pinyin used noncanonical tone-mark notation, despite a structurally valid JSON response. No proposal was completed by that run.
- Shared `zipeek-logging` configures terminal tracing and an optional native append-only UTF-8 text or JSON-lines file. Independent file filter, automatic parent creation, exact-file mode or hourly/daily rotation, bounded non-lossy asynchronous writer and shutdown guard. CLI, compiler and AI server use the same setup; completion and realtime server diagnostics now use tracing. No raw reasoning, credentials or prompt/result dumps added. File appender is the existing lockfile version 0.2.5; no dependency version changes. File rotation does not automatically delete logs, and forced termination does not guarantee flushing.
- Structured inference now supports application validation before success, with a single corrective retry using the actual validation diagnostic. Generated examples require separate numbered Pinyin syllables (1–5, v for ü), target presence in both scripts, valid sense indices, nonblank content and uniqueness against canonical/earlier staged examples. Explicit example format in the prompt. No automatic tone guessing or stripping. Validated examples have their own immutable checkpoint. Earlier research, lexical and difficulty fingerprint inputs and run manifest identity unchanged. Final canonical validation remains mandatory; no automatic semantic acceptance.
- Reuse the existing batch directory and set `ZIPEEK_LOG_FILE=target/refinement-2976-native.log` (new filename avoids appending UTF-8 to an older PowerShell-encoded file). Run the normal refine command without shell redirection. File logging controls documented in the editorial workflow. Existing server binaries can be used for compiler refinement; rebuild the server/CLI to enable their new native logging.
- Unit regression cases authored for file append/UTF-8/filter/JSON/guard flushing and generated example validation. No compilation, formatting, test execution, live inference or Docs index regeneration performed as requested. Canonical data unchanged.

# R816 WIP — Context budgeting and stage recovery

Archive: `zipeek-R816-WIP-context-budget-stage-recovery-20261207-134852.zip`

- User-approved configured context limit: 20,000 tokens (default), 1,024-token safety/template reserve, 2,048 research completion tokens by default. Shared client estimator accounts for serialized conversation and schemas; a separate research wire cap remains. Estimates are not exact tokenizer counts and the model's actual configured window must agree.
- Evidence-only context compaction in AI Tools preserves initial instructions, prunes redundant assistant prose and then complete older tool-call/result groups, and retains all exact correlated results and repeated-call detection outside the provider window. Explicit budget termination requires successful evidence; strict ordinary tool/chat paths remain strict.
- Compiler persists completed research tool envelopes/results, lexical draft and difficulty draft with input fingerprints using existing immutable atomic checkpoint publication. Resume completed stages within a record without repeating earlier inference. Stored research prose and private reasoning are excluded. Existing run/record/batch formats preserved. In-flight research and individual rubric-group recovery remain pending.
- Structured inference reserves output/context allowance, retries an invalid JSON/schema/type response or clean empty stop once with an explicit correction, and fails clearly if exact retained evidence cannot fit. Provider errors and output-limit failures remain explicit. Added typed text completion outcome, shared count-only stream progress, context/compaction logging and preflight context reporting.
- Authored unit and deterministic HTTP/SSE regression fixtures for context estimates, complete-round compaction, strict empty-stop behavior, lexical checkpoint serialization, immutable stage records and input mismatches. Updated owning AI Client/Tools, editorial workflow and current-state documentation. No canonical dataset, dependency pin, server or generated artifact changes.
- Exact tokenizer integration, provider capability discovery beyond live preflight, provider reasoning-state continuation, in-flight round journaling and large structured-evidence partitioning remain outstanding. Rust compilation, tests, formatting, live inference and Docs index regeneration were not executed per user instruction.

# R816 WIP — recoverable refinement lookups

Archive: `zipeek-R816-WIP-refinement-lookup-recovery-20261207-133319.zip`

- Addresses the user-reported record 2976 trace: local Qwen3-14B returned two tool calls; canonical lookup completed, but source lookup omitted both written form and Pinyin. The compiler incorrectly aborted the entire evidence session. This is a domain-input failure, not a transport or native tool-calling failure.
- Compiler source lookup now explicitly describes the required written form/Pinyin selector and the separate ordinal tool. Shared validation returns typed correctable rejections; direct CLI validation stays strict. Added selector-presence DEBUG fields and rejection reason/count tracing without logging raw prompts or model reasoning.
- AI Tools separates successful handler results from correctable rejections and genuine handler/provider errors. Evidence sessions return bounded correlated `tool_error` messages for invalid schemas, missing selectors, repeated identical lookups and oversized results; no redispatch for repetitions. All attempts count toward call limits. Rejected-only sessions cannot satisfy evidence requirements, and normal final-text sessions remain strict. No rejected results or identities reach structured lexical input. Preflight locates successful correlated results.
- Authored regressions for mixed success/rejection, corrected schema, rejected-only termination, repeat prevention, attempt/result budgets and compiler lookup/evidence projection. No canonical writes, checkpoint-format changes, server changes or dependency changes. Rebuild the compiler and resume the same batch. No compilation, tests, live inference or Docs index regeneration performed at the user's request; later structured-generation stages remain unverified.

# R816 WIP — refinement evidence handoff

Archive: `zipeek-R816-WIP-refinement-evidence-handoff-20261207-131406.zip`

- Fixes the user-reported local Qwen3-14B refinement trace at CC-CEDICT record 2976: successful `lookup_curated_entry`, then `finish_reason=Stop` with reasoning and zero assistant content. Client transport exposes a typed clean empty stop separately from provider errors; the ordinary tool completion API still requires final text.
- `ToolExecutor::collect_evidence` accepts a clean empty stop only after completed tool invocations, retains correlated history without a synthetic assistant message and records explicit termination. Ordinary `run` remains strict. Existing argument, context, result, cancellation and deadline validation is unchanged.
- Compiler retains the exact pinned primary source and actual supplementary tool results, discards assistant research prose, and supplies a fresh system/user structured request. A canonical lookup alone is sufficient supplementary evidence; related source, category and grammar identities still require retrieved evidence. No canonical acceptance or source coverage changes.
- `refine-check` now tests the actual native tool-to-structured-evidence handoff, not a separate prose conclusion. Added Hanzi codepoint and lookup-count diagnostics and removed the unused `SourceKind` import. Authored JSON/SSE clean-stop, strict-mode, no-tool, provider-error and compiler evidence-projection regressions.
- Existing checkpoint identity and file format, dependency pins, canonical JSONL and server contracts are unchanged. Rebuild the compiler and resume the same command; no server rebuild is required for this fix if the earlier generic-schema server changes are installed. Rust compilation, formatting, tests, live inference and Docs index regeneration have not been executed at the user's request. The subsequent structured-generation stage remains unverified.

# R816 WIP — compiler tracing and local inference readiness

Archive: `zipeek-R816-WIP-refinement-tracing-local-inference-20261207-125730.zip`

- Compiler owns a stderr tracing subscriber using the existing workspace tracing pins. Record/stage/round spans, lookup names and byte counts, HTTP status, finish reason, provider-reported token usage, reasoning character counts and timings are reported without logging prompts, tool arguments/results, API keys or private reasoning text.
- Added read-only `refine-check` for plain text, an actual correlated synthetic tool round trip and custom strict JSON Schema output. It does not load the dictionary or create proposals.
- Corrected a separate local server incompatibility: application-owned strict object schemas are accepted through shared bounded schema validation, while named exercise schemas remain exact. The existing native SDK constraint and final-output validation paths are reused. Rebuild/restart the server before refinement.
- Added configurable SSE/buffered transport, optional Zipeek reasoning mode, output-token and context-byte budgets, first-round tool selection, one bounded empty-turn retry and contextual record/stage errors. Actual source evidence and canonical acceptance rules remain mandatory. Existing checkpoint identity is preserved.
- Existing dependency versions and canonical JSONL are unchanged. Existing workspace tracing dependencies were wired into the affected crates and lockfile. Regression cases authored; compilation, tests, live inference and documentation generation have not been executed, as requested.

# R816 WIP — resumable lexical refinement and difficulty persistence

Archive: `zipeek-R816-WIP-refinement-orchestration-20261207-120118.zip`

- Fixed SHA-256 hexadecimal encoding for pinned sha2/hybrid-array, including proposal digests. No dependency changes.
- Separated indexed source records, baseline freshness, exact HSK evidence, tool registration, proposal validation, candidate export and inference orchestration into focused modules. The compiler retains data ownership; shared AI tools retain bounded execution and correlated history.
- Added `refine OUTPUT_DIRECTORY START_RECORD COUNT` (1–50 CC-CEDICT ordinals). Uses configured AI endpoint/model, read-only research tools, separately schema-constrained lexical, subjective difficulty and sentence proposals, immutable per-record checkpoints and explicit deferrals for merges/ambiguous forms. Resume with identical arguments. No automatic canonical writes.
- Included previously unarchived candidate export and typed ZDF canonical sidecar, Protobuf codec and DuckDB projection changes. Included 19 staged entries covering 2941–2960 and 15 additional agent-authored proposals covering 2961–2975, with 13 new example candidates and provisional difficulty profiles. All remain pending editorial review. No active canonical entries changed.
- New regression cases authored. Compilation, formatting, tests, live inference, generated database acceptance and Docs index regeneration not performed. Runtime tools, personal pedagogy and Living Panorama remain outstanding. Automated merges and promotion are not implemented.

# R816 WIP — lexical proposal validation

Archive: `zipeek-R816-WIP-lexical-proposal-validation-20261207-110342.zip`

Continues the 20261207-103733 source checkpoint. Compiler lookup handlers and registry completed in the working tree, read-only proposal validation command added, six staged lexical entries covering CC-CEDICT 2941–2947 with five sentence proposals and six difficulty profiles. Existing numbered JSONL, metadata, dependency pins and lockfile unchanged. No canonical acceptance or persisted ZDF integration. No compilation, tests or Docs index regeneration performed at user request.

# R816 WIP: Native tool-calling integration

Archive: `zipeek-R816-WIP-native-tool-integration-20261207-102113.zip`. Baseline: the current checkout including the user's staged Living Panorama, Difficulty Framework and earlier application work. This is a tool-transport implementation checkpoint, not full AI/pedagogy/refinement acceptance.

## Changes

- Added transport-neutral tool definitions, selection, assistant calls, correlated results and backend capability status to AI Core, retaining its zero-dependency manifest. Core checks message sequences, identities and bounds.
- Connected the pinned mistralrs native tool APIs to the local adapter. The server validates the shared wire contracts and returns actual SDK-parsed calls as JSON or UTF-8-safe SSE fragments with `tool_calls` completion. Tool-only assistant messages are valid. Unknown/prohibited/malformed calls, duplicate or reused IDs, missing required calls and incomplete/late events fail explicitly. Application handlers remain in `zipeek-ai-tools`; the inference server does not execute tools or enable SDK autonomous rounds.
- `/v1/models` reports backend tool status. Unsupported backends reject tool requests/history before generation. Local SDK support remains advertised as `unverified` at runtime because the adapter cannot infer arbitrary GGUF/template support; the tested configuration below passed. Tool use and constrained final output require separate turns; correlated evidence history can precede a constrained final request without tool definitions. Binary realtime rejects unexpected tool events.
- Gated the native executable lifecycle test to its required inference feature, preventing no-inference tests from accidentally using a stale executable. Resolved focused lint findings in the affected AI Core/realtime code without suppressions.
- Preserved existing user work, canonical dictionary data, private learning data and dependency pins. No manifests or lockfile changes in this increment. No runtime dictionary/personal handlers or personalised exercise flows have been enabled.

## Verification

- Five AI Core tests, 64 no-inference Server unit tests and seven HTTP exercise contract tests pass. New tests cover JSON/SSE calls, correlated history, malformed/duplicate/unknown/prohibited calls, required choice, orphan input, separate constrained-output policy and exact reassembly of an 18 KB Mandarin argument across SSE events.
- Client: 13 unit plus 10 HTTP tests pass; Protocol: 81 unit plus three analysis tests pass; Tools: two schema plus four HTTP/session tests pass. Provider/model tests remain ignored in this deterministic run.
- Strict Clippy for AI Core, Server, Client and Tools passes with `--no-default-features --all-targets --no-deps -- -D warnings`. Standalone AI Core/Tools `wasm32-unknown-unknown` check passes.
- `cargo fmt --all` runs successfully; focused AI Core/Server Rustfmt check passes. Sixteen unrelated files with existing formatting differences were preserved, so whole-workspace formatting acceptance is not claimed.
- Docs generation and source asset validation pass for 208 maintained documents. No frontend code changed; browser tests were not rerun.
- Full native server `cargo check`, `cargo check --tests`, 70 native Server unit tests and strict native AI Core/Server Clippy (`--all-targets --no-deps -- -D warnings`) pass against the pinned CUDA SDK. This includes the SDK tool-selection/history mapper test. Initial sandboxed compilation failed because the SDK build script needed Cargo-cache write access; the authorized elevated retry passed.
- Real model acceptance: `cargo test -p zipeek-ai-server --lib --offline native_tools_round_trip_with_real_gguf -- --ignored --nocapture` passes (one test, 26.01 seconds). It loads the configured local GGUF, requests a native function call, checks its parsed JSON arguments and ID, returns a correlated synthetic test marker and verifies that the final answer uses it. This is a backend tool/result test; HTTP JSON/SSE and application executor checks remain deterministic fixtures, not a complete live personalised-exercise acceptance.
- Tested model: `Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf`, 5,627,044,224 bytes, SHA-256 `2ca636d9e81d3d23ca9b60c234fe185d30ec082eeba69ce770fdb0c76559a4f5`. Configuration: 32 GPU layers, 4,096 context tokens, NVIDIA RTX 5080 Laptop GPU. No model download or modification; weights are excluded from this source ZIP.
- Native linking retains warning LNK4098 (`LIBCMT` conflicts with other CRT libraries). The native executable tests and real-model test run successfully; the warning has not been suppressed or resolved. Whole-workspace/browser and broader provider acceptance are not claimed.

## Remaining work

Application-owned dictionary, grammar, difficulty and compiler-source lookup handlers, consent-gated personal evidence, tool-aware exercise generation, editorial refinement/acceptance and broader live-provider acceptance remain outstanding. Earlier unrelated UI, methodology and dataset checks retain their separately documented status.

## Included earlier checkpoint notes

# R816 WIP: Living Panorama and Zipeek Difficulty Framework

Archive: `zipeek-R816-WIP-panorama-difficulty-framework-20261207-010007.zip`. Baseline: `zipeek-source-0.1.0-20261207-003326.zip` (Codex's tool-calling and shared example checkpoint). This is a methodology/design implementation increment, not a compiler-verified or accepted release.

## This handoff

- Documented approved Living Panorama/Knowledge Profile concept in `docs/product-ux/foundation/living-panorama.md`; all six existing presets, 20 independent discoveries per theme, a 120-detail JSON design inventory, non-spatial random unlocks, persistent theme-independent discovery count, accessible hover/tap/keyboard and radar/category profile. Linked owning product, appearance, header and KP docs. Actual SVG production assets, component, durable KP projections and unlock persistence are not implemented. Exact thresholds and reward retention/reset policy remain open; design preview numbers are not actual scores.
- Added `data/difficulty/` to the compiler with six authoritative v1 JSON definitions: framework, scale, Hanzi, vocabulary, grammar and calibration. Ten levels, 19 metrics, 190 rubric anchors, four clearly illustrative profiles. Weights are provisional; 100% known weight required for overall score; unknown is not easy. Frequency and stroke bands have explicit criteria; no corpus data or accepted assessment was fabricated.
- Added typed Rust methodology validation, integer weighted scoring/half-up levels and pure objective frequency/stroke helpers in `zipeek-data-protocol/src/difficulty.rs`; `zipeek-data-compiler difficulty-validate [DIRECTORY]` loads and validates the six files. Three authored Rust unit tests cover canonical validation, partial/malformed scores, rounding, invalid definitions and objective boundaries. No ordinary dictionary compile/export or binary/schema behavior changed. Protobuf and DuckDB projection, actual entity-level assessment storage, reviewed corpus profiles, tool registrations and cold-start integration remain pending, documented in `docs/learning-practice/pedagogy/difficulty-framework.md`.
- Preserved Codex's AI executor, shared example schema and all existing app features. No dependency changes or canonical numbered JSONL edits. No personal-data writes, source licensing changes or generated database changes.

## Verification this handoff

- Python static checks passed: six valid JSON methodology documents, 10 scale anchors, 19 distinct metrics across three entities, 190 rubric anchors, weights total 100 per entity, four calibration profiles with valid metric keys/ranges/coverage, six valid appearance keys × 20 unique detail IDs, changed-doc relative link targets, unchanged baseline corpus JSONL, Cargo.toml, Cargo.lock and Protobuf bytes.
- `cargo run -p zipeek-data-compiler -- difficulty-validate`, `cargo test -p zipeek-data-compiler`, `cargo test -p zipeek-data-protocol`, `cargo make docs`, `cargo make docs-validate`: each attempted, failed at command lookup (`cargo: command not found`). Rustfmt, native/WASM, E2E and real-model tests not executed here. Generated Docs index not rebuilt. Do not treat these tests as passing.
- Source ZIP CRC, root layout, file inventory and UTF-8 non-ASCII filenames checked after packaging. Native unpack parser inspected; native CLI cannot be executed here.

## Next steps

Connect typed assessments/provenance and deterministic source extraction to canonical serialization and DB generation; then rubric/difficulty and personal evidence lookup tools, tool-aware generation/cold-start, and reviewed refinement pilot. Native mistralrs tool support remains outstanding from Codex. Implement the six SVG assets and actual Knowledge Profile only with authoritative live KP and approved reward policy; keep current header and catalogue access until ready. Existing E2E and historical acceptance limitations remain in project state.

## Previous checkpoint verification (Codex; not rerun here)

# R816 WIP: AI tools crate and shared dictionary examples

Archive: `zipeek-R816-WIP-ai-tools-examples-20261207-002617.zip`. Baseline: the current working checkout, including the user's Complete the Chat, Conversation Practice, Speech, Icon Pairs and previous Browse work. This is a partial implementation of the expanded AI/pedagogy/refinement request, not full acceptance.

- Introduced `zipeek-ai-tools` as a workspace/default member. It owns registered async handlers, supported JSON Schema argument validation, bounded multi-step execution, correlated results, duplicate/repeated-call prevention, cancellation/deadlines and caller-owned final response validation. Dependency direction is tools → client → protocol. It contains no dictionary, personal-data, filesystem, shell or privileged model handlers. Web/compiler data tools are not yet connected.
- Protocol owns typed OpenAI-compatible tool definitions, auto/none/required/specific selection, calls, nullable assistant messages, result correlation and bounded sequence checks. Client owns JSON/SSE transport and fragmented function-name/argument assembly by call index/ID. Ordinary text APIs reject unexpected tool responses. Native and WASM share the transport; deadlines are supplied by the caller's runtime, with no production Tokio dependency in tools.
- The local server recognizes tool requests but explicitly returns HTTP 501 unsupported capability until AI core/mistralrs integration is connected. The exact pinned SDK source exposes native tool APIs; no model/template support or real inference acceptance is claimed. No prose/JSON extraction emulates tool calling.
- Shared canonical example storage is implemented across protocol version 2, strict JSONL sentence/association sidecars, Protobuf and physical dictionary schema version 3. Stable sentence IDs and retirement/high-water checks, many-to-many links, optional sense ownership, null-safe association uniqueness, source/model provenance separation and review status are validated. Reviewed sentences require both scripts, numeric reading and translation. Pending examples do not appear in Browse. Joins deduplicate by identity and display at most three without a storage quota.
- Corpus remains unchanged: 2,854 entries, 3,808 senses, zero canonical sentences/associations, 108 pending entries. Only required schema/high-water metadata changed; numbered JSONL bytes were preserved. Example fixtures are explicitly synthetic and were not accepted as editorial work. Source snapshot identities, existing licensing restrictions and source coverage remain intact.
- User approved disabling unused OS/thread RNG defaults in Core's existing Rand dependency. Pinned version and seeded ChaCha behavior are retained. No dependency version upgrades; Cargo.lock adds the internal tools package. Client's existing Protocol dependency moved from development-only to runtime for shared wire contracts.
- Corrected one Complete the Chat fixture JSON-macro expression, two stale Matching test expectations that still included forbidden generated Pinyin, and one pre-existing client test lint. Exercise contracts and scoring were not changed.

Verification actually run:

- `cargo test -p zipeek-ai-tools --offline`: six integration tests passed, including real loopback HTTP tool requests/results and final SSE, schema/limit rejection, repeated-call prevention, oversized results, cancellation and deadlines.
- Client: 13 library tests and 10 HTTP integration tests passed; its live-model test remained ignored. Protocol: 81 library tests and 3 analysis-contract tests passed. Data Protocol: 17 passed. Data Compiler: 13 passed. The combined native test invocation passed.
- `cargo test -p zipeek-ai-server --no-default-features --offline --lib`: 60 passed, including explicit unsupported tool capability and ordinary HTTP/SSE/realtime regressions. No GPU/model was loaded.
- `cargo test -p zipeek-core --offline --lib`: 52 passed, including seeded/golden round behavior after the approved feature change.
- Generator: all 34 library tests passed, including sentence sharing, FK/key rejection, exact Browse projection, artifact copying and read-only reopening. `cargo make db-full` regenerated, validated, compressed and installed the schema-3 dictionary; `cargo make db-browse-check` passed. Generated bundles and their backups remain local and are excluded from this source ZIP.
- Focused root and `/zipeek/` Chrome scenarios passed for Browse Back/search context, stroke replay, reduced motion, script switching, mobile light/dark, stable-ID sentence navigation, and synthetic stored examples (0/1/3) with traditional text/audio and zero inference requests. An initial permission-review attempt did not execute due to a usage-limit review failure; a later authorized run reached Chrome and passed. These are fixture/UI checks, not canonical linguistic review.
- Standalone `zipeek-ai-tools` WASM check passed. Combined tools/web WASM check passed (211 existing web warnings).
- Strict tools/client Clippy with all targets and `--no-deps -- -D warnings` passed. `cargo fmt --all` ran; unrelated baseline formatting differences were restored to preserve user work, and explicit changed-file Rustfmt checks passed. Whole-workspace strict lint/format acceptance remains open.
- Docs generation/validation passed for 205 documents; `git diff --check` passed. Prior handwriting matcher failures and broader grammar-route acceptance remain unresolved; they were not represented as passing here.

Remaining: AI-core/native mistralrs tool transport and capability reporting; actual GGUF/external-provider acceptance; task-specific runtime vocabulary/grammar/teaching/example tools; consent-gated personal evidence and attributable assessment integration; tool-aware Complete the Chat and other exercises; source indexes, resumable refinement/proposals/acceptance and a reviewed pilot; canonical example generation/backfill. Provider-enforced structured final requests and transient retry policy are also unfinished. No private learner records or credentials were sent to a model, and no AI-authored proficiency writes were enabled.

Prior user-provided Complete the Chat checkpoint notes are preserved below as source context.

---

# R816 WIP: Complete the Chat and E2E coverage

Archive: `zipeek-R816-WIP-complete-the-chat-e2e-20261206-234907.zip`. Baseline: `zipeek-source-0.1.0-20261206-233513.zip`.

Separate EX-11 exercise, two or three AI-generated choices, vocabulary and grammar inputs, contextual feedback, existing session scoring and speech integration. Conversation Practice remains separate. Deterministic narrative HTTP fixture and browser scenarios cover both counts, correct/incorrect review, reply order after reload, audio-control presence and continuation at root and Pages base paths.

Attempted `cargo test --release -p zipeek-e2e --test narrative_practice -- --test-threads=1 --nocapture`: blocked before compilation (`cargo: command not found`). Rustfmt, native/WASM compilation, live-model acceptance and Docs regeneration remain outstanding. No dependency pins, canonical dictionary or Icon Pairs changes.

---

# R816 WIP: Icon Pairs mapping pass 32

Baseline: zipeek-R816-WIP-icon-mapping-pass-31-20261206-232016.zip

Pass 32 activates 30 previously empty icons, adds 9 distinct spellings and 30 associations (11 direct, 19 conceptual). 18 candidates deferred; 741 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 31

Baseline: zipeek-R816-WIP-icon-mapping-pass-30-20261206-224842.zip

Pass 31 activates 30 previously empty icons, adds 5 distinct spellings and 30 associations (18 direct, 12 conceptual). 16 candidates deferred; 452 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Timestamped WIP checkpoint; static checks only. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 30

Baseline: zipeek-R816-WIP-icon-mapping-pass-29.zip

Pass 30 activates 28 previously empty icons, adds 10 distinct spellings and 28 associations (6 direct, 22 conceptual). 12 candidates deferred; 1057 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 29

Baseline: zipeek-R816-WIP-icon-mapping-pass-28.zip

Pass 29 activates 32 previously empty icons, adds 10 distinct spellings and 32 associations (3 direct, 29 conceptual). 10 candidates deferred; 808 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 28

Baseline: zipeek-R816-WIP-icon-mapping-pass-27.zip

Pass 28 activates 5 previously empty icons, adds 2 distinct spellings and 5 associations (1 direct, 4 conceptual). 37 candidates deferred; 165 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 27

Baseline: zipeek-R816-WIP-icon-mapping-pass-26.zip

Pass 27 activates 28 previously empty icons, adds 7 distinct spellings and 28 associations (6 direct, 22 conceptual). 22 candidates deferred; 440 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 26

Baseline: zipeek-R816-WIP-icon-mapping-pass-25.zip

Pass 26 activates 28 previously empty icons, adds 12 distinct spellings and 28 associations (3 direct, 25 conceptual). 16 candidates deferred; 242 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 25

Baseline: zipeek-R816-WIP-icon-mapping-pass-24.zip

Pass 25 activates 18 previously empty icons, adds 3 distinct spellings and 18 associations (6 direct, 12 conceptual). 38 candidates deferred; 396 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 24

Baseline: zipeek-R816-WIP-icon-mapping-pass-23.zip

Pass 24 activates 16 previously empty icons, adds 8 distinct spellings and 16 associations (5 direct, 11 conceptual). 34 candidates deferred; 62 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 23

Baseline: zipeek-R816-WIP-icon-mapping-pass-22.zip

Pass 23 activates 26 previously empty icons, adds 8 distinct spellings and 26 associations (10 direct, 16 conceptual). 24 candidates deferred; 140 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 22

Baseline: zipeek-R816-WIP-icon-mapping-pass-21.zip

Pass 22 activates 26 previously empty icons, adds 5 distinct spellings and 26 associations (13 direct, 13 conceptual). 24 candidates deferred; 259 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 21

Baseline: zipeek-R816-WIP-icon-mapping-pass-20.zip

Pass 21 activates 20 previously empty icons, adds 3 distinct spellings and 20 associations (2 direct, 18 conceptual). 41 candidates deferred; 110 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 20

Baseline: zipeek-R816-WIP-icon-mapping-pass-19.zip

Pass 20 activates 28 previously empty icons, adds 2 distinct spellings and 28 associations (20 direct, 8 conceptual). 21 candidates deferred; 222 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 19

Baseline: zipeek-R816-WIP-icon-mapping-pass-18.zip

Pass 19 activates 26 previously empty icons, adds 0 distinct spellings and 26 associations (22 direct, 4 conceptual). 24 candidates deferred; 275 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 18

Baseline: zipeek-R816-WIP-icon-mapping-pass-17.zip

Pass 18 activates 28 previously empty icons, adds 2 distinct spellings and 28 associations (17 direct, 11 conceptual). 22 candidates deferred; 172 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 17

Baseline: zipeek-R816-WIP-icon-mapping-pass-16.zip

Pass 17 activates 18 previously empty icons, adds 1 distinct spellings and 18 associations (11 direct, 7 conceptual). 25 candidates deferred; 113 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 16

Baseline: zipeek-R816-WIP-icon-mapping-pass-15.zip

Pass 16 activates 29 previously empty icons, adds 4 distinct spellings and 29 associations (13 direct, 16 conceptual). 25 candidates deferred; 172 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 15

Baseline: zipeek-R816-WIP-icon-mapping-pass-14.zip

Pass 15 activates 23 previously empty icons, adds 4 distinct spellings and 23 associations (13 direct, 10 conceptual). 34 candidates deferred; 68 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 14

Baseline: zipeek-R816-WIP-icon-mapping-pass-13.zip

Pass 14 activates 34 previously empty icons, adds 5 distinct spellings and 34 associations (19 direct, 15 conceptual). 23 candidates deferred; 199 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 13

Baseline: zipeek-R816-WIP-icon-mapping-pass-12.zip

Pass 13 activates 20 previously empty icons, adds 7 distinct spellings and 20 associations (7 direct, 13 conceptual). 25 candidates deferred; 89 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 12

Baseline: zipeek-R816-WIP-icon-mapping-pass-11.zip

Pass 12 activates 24 previously empty icons, adds 1 distinct spellings and 24 associations (16 direct, 8 conceptual). 35 candidates deferred; 196 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 11

Baseline: zipeek-R816-WIP-icon-mapping-pass-10.zip

Pass 11 activates 38 previously empty icons, adds 2 distinct spellings and 38 associations (27 direct, 11 conceptual). 18 candidates deferred; 169 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 10

Baseline: zipeek-R816-WIP-icon-mapping-pass-09.zip

Pass 10 activates 39 previously empty icons, adds 11 distinct spellings and 39 associations (17 direct, 22 conceptual). 34 candidates deferred; 241 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 09

Baseline: zipeek-R816-WIP-icon-mapping-pass-08.zip

Pass 09 activates 36 previously empty icons, adds 10 distinct spellings and 36 associations (11 direct, 25 conceptual). 44 candidates deferred; 163 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 08

Baseline: zipeek-R816-WIP-icon-mapping-pass-07-20261206-200033.zip

Pass 08 activates 40 previously empty icons, adds 6 distinct spellings and 40 associations (22 direct, 18 conceptual). 71 candidates deferred; 144 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 06

Baseline: zipeek-R816-WIP-icon-mapping-pass-06.zip

Pass 07 activates 91 previously empty icons, adds 1 distinct spellings and 91 associations (86 direct, 5 conceptual). 59 candidates deferred; 342 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 06

Baseline: zipeek-R816-WIP-icon-mapping-pass-05-20261206-193932.zip

Pass 06 activates 158 previously empty icons, adds 17 distinct spellings and 158 associations (133 direct, 25 conceptual). 21 candidates deferred; 404 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only.

Preserves previous mappings and unrelated Codex work. Native/WASM builds, Rust tests, browser tests, runtime HSK and Docs checks not run.

---

# R816 WIP: Icon Pairs mapping pass 05

Archive: `zipeek-R816-WIP-icon-mapping-pass-05-20261206-193932.zip`. Baseline: user-supplied `zipeek-source-0.1.0-20261206-193201.zip`, including Codex Browse detail work.

- General pass 05 adds 70 distinct dictionary-attested spellings (46 direct, 24 conceptual), activates 3 previously empty icons and extends 67 existing representatives. 29 specific deferred decisions and 5 confusion groups are recorded. Actual vendor contact sheets reviewed; 240 full, direct-only and pass-only analogue boards passed. No runtime eligibility or compiler verification.
- Registry remains 8,970; mapped 1,217, empty 7,753, spellings 2,373, associations 2,389. Prior icon keys, constants, associations and order retained; newly active entries moved to owning domains.
- Static checks: exact original keys/constants and prior per-icon word sequences retained; all new words and numeric readings attested in CC-CEDICT; unique spelling per new word and unique icon/word pairs; Python selection analogue passed 240 boards. Added Rust assertions for new associations and symmetric confusion pairs. Not native Rust execution.
- Not run: Rustfmt, native/WASM builds, Clippy, Rust tests, browser tests, Docs generation/validation, runtime dictionary/HSK and WASM size checks (toolchain unavailable). Local checks: `cargo fmt --all -- --check`, `cargo test -p zipeek-games`, `cargo check -p zipeek-web --target wasm32-unknown-unknown`, `cargo make docs`, `cargo make docs-validate`.
- Codex Browse, AI and compiler source, canonical data, dependency pins and personal data unchanged. Prior Codex verification below is reported historical evidence, not repeated in this environment.

---

# R816 WIP: Browse dictionary detail

Archive: `zipeek-R816-WIP-browse-detail-20261206-191525.zip`. Baseline: the user's working checkout with staged R816 Speech providers, Icon Pairs Pass 04 and Simulator work. This is the first functional increment of `zipeek-codex-dictionary-ai-refinement-prompt.md`, not completion or acceptance of the full prompt.

- Browse has large responsive headwords, Back inside the entry card, a local simplified/traditional switch, numeric pronunciation identity, and consistent tone-mark display for alternate forms and stored examples. No global script preference existed in the inspected settings.
- Read-only miniature stroke previews use packaged validated geometry, bounded sequential acquisition (first twelve Hanzi), repeated-character lookup reuse, individual replay and sequential Play all. Shared SVG masks and timing are extracted from handwriting replay. Unmount, script changes and motion/speed changes cancel visual playback; previews do not create practice sessions or attempts.
- One Example sentences section displays at most three existing stored examples with audio and meaning context, including an honest empty state. One More sentences action navigates to the existing Generate workspace by stable dictionary entry ID. Optional stable sense IDs validate ownership; invalid/missing IDs, unsupported long targets and stale responses are handled. Navigation makes no inference request. Existing text query links continue to work.
- The existing numeric Pinyin display conversion and its regression moved from the generator into Core. No dependencies, pins, SQL schema, generated database, canonical data or personal learning data changed. Speech and Icon Pairs worktree files still match the user's staged baseline.

Passed checks:

- `cargo check -p zipeek-web --target wasm32-unknown-unknown --offline`; E2E Trunk builds for both base paths also passed (211 existing web warnings).
- `cargo check -p zipeek-db-gen --offline`.
- `cargo test -p zipeek-core --offline --lib pinyin`: six passed.
- `cargo test -p zipeek-e2e --offline --test browse_interactions --no-run`.
- `ZIPEEK_E2E_OFFLINE=1 cargo test -p zipeek-e2e --offline --test browse_interactions browse_detail_ -- --nocapture --test-threads=1`: both root and Pages cases passed in Chrome outside the sandbox. Verified search-context restoration through Back, actual sourced stroke replay, reduced-motion cancellation, traditional switching, mobile light/dark width, stable-ID prefill, invalid entry/sense handling and zero inference requests on navigation. Screenshots and recordings remain in local `target/e2e`, excluded from this source archive.
- Compiler `validate`, `audit` and `compile target/browse-dictionary-wip.pb --wip`, with source verification. Corpus remains 2,854 entries, 3,808 senses and zero examples, with 108 entries pending. No editorial records accepted or changed. Source 1's first unaccounted ordinal remains 2941. Existing unverified idiom/historical-source rights remain publication blockers.
- `cargo make docs` and `cargo make docs-validate`: 204 documents. `git diff --check` passed.
- `cargo fmt --all` ran successfully. Pre-existing formatting differences in 23 unrelated files were restored byte-for-byte to preserve user work; all changed Rust files pass a focused Rustfmt check. The whole-repository formatting gate remains open.

Failures and limits:

- Initial sandboxed Chrome setup crashed before assertions; the subsequent outside-sandbox runs reached the app. Early test-selector ambiguities were corrected and the focused final flows passed.
- Broader `browse_metadata_pages`: the new Browse flow and both catalogue cases passed; grammar navigation to `/courses/grammar/topic/30` failed with the application startup error. The grammar runtime was not modified; the existing grammar selector now targets the unique fourth-sense link. This broader suite does not pass.
- `cargo test -p zipeek-hanzi-writing --offline`: 42 passed, two failed in unchanged matching code (`extra_hook_in_candidate_is_rejected`, `short_hook_is_not_lost_between_uniform_samples`). No matching thresholds were altered.
- Strict WASM Clippy fails in existing Exercises/Pedagogy code, including unnecessary-map-or and checked-division lints. No global warning suppression was added.
- The shared canonical sentence protocol/store, traditional example texts, generated example backfill, genuine AI tool transport/loop, indexed source tools, compiler refinement/acceptance operations and live/mocked pilot remain unimplemented. The current example section still reads the original nested example table. No real-model or linguistic acceptance is claimed. Comprehensive release acceptance and the original full prompt remain open.

The prior user-provided Speech checkpoint notes are preserved below for source context.

---

# R816 WIP: Speech provider selection

Archive: `zipeek-R816-WIP-speech-providers-20261206-183324.zip`. Baseline: `zipeek-R816-WIP-icon-mapping-pass-04-20261206-182218.zip`.

- Speech Settings uses responsive icon cards with a single descriptive label: Browser synthesis, Local speech engine, Recorded Mandarin audio, Browser speech recognition and Local transcription engine. Existing browser/local preferences retain their serialized values; recorded is a new pronunciation preference only.
- Pronunciation fallback priorities: Browser → Recorded → Local; Local → Recorded → Browser; Recorded → Local → Browser. Sources are filtered for language and availability; existing cancellation and pre-start-only fallback lifecycle retained. Playback sample reports the actual successful source with ticket-scoped lookup, and includes an authored numeric reading for recorded syllables.
- Explicit Check assets validates the existing audio index and full shared archive length and reports lookup counts, size, revision or failure. Opening Settings/selecting Recorded does not fetch the archive. A requested check may continue loading into the shared cache after leaving the panel; obsolete UI updates are suppressed. The existing `cargo make audio-install` pipeline and generated assets remain unchanged and recordings are not distributed here. Individual MP3 decode and upstream licensing acceptance remain outstanding.
- Specialized local Matching audio, recording-reference and transcription requirements retained. STT remains independent. No new dependencies, schema changes, migrations or personal-data changes. All Icon Pairs Pass 04 catalogue and review files preserved (8,970 registered icons, 1,214 mapped, 2,303 spellings).
- Regression cases authored for explicit fallback orders, recorded preference serialization/reload, missing assets, icon presence and actual browser fallback source. Static checks verified labels, fallback order declarations, vendor icon constants, unchanged manifests/lockfile and game files, source archive inventory and UTF-8 filename encoding. These checks do not substitute for Rust or browser execution.
- Not run: Rustfmt, Clippy, native tests, WASM compilation, browser E2E, Docs generation/validation, real recorded-audio installation/playback and actual visual rendering. Toolchain unavailable. This is a WIP source checkpoint, not an accepted release. Local checks: `cargo fmt --all`, `cargo test -p zipeek-e2e --test speech_provider_selection`, `cargo check -p zipeek-web --target wasm32-unknown-unknown`, `cargo clippy -p zipeek-web --target wasm32-unknown-unknown -- -D warnings`, relevant speech Settings browser E2E and `cargo make docs-validate`.
