# Lexical editorial workflow

This is the continuing data refinement task for agents. The goal is one authoritative canonical dictionary, manually reconciled across the five pinned source datasets. The compiler performs structural checks and serialization only.

AI-assisted semantic proposals are approved. They must remain outside canonical numbered files until explicit editorial acceptance, deterministic validation, source verification and freshness checks succeed. Schema validity does not certify meaning, classification or natural examples. The model must not allocate permanent entry, sense or sentence IDs, mark its own output reviewed, or write canonical data. Indexed compiler lookup and read-only staged proposal validation are authored; model-driven generation and canonical acceptance operations remain outstanding; existing reviewed records and accepted ranges retain precedence. This approval does not authorize automatic promotion, dependency upgrades or changes to source licensing.

## Sources and authority

Read [source inventory](schema/sources.md) and [lexical protocol](schema/lexical-protocol.md). Inspect all relevant records from CC-CEDICT, proverbs, idioms, HSK evidence. Do not treat October classification ordinals as current CC-CEDICT line numbers. Preserve source record contents, ordering and locations; line-ending normalization is permitted. Recorded SHA-256 values are informational provenance. The manually reviewed JSONL takes precedence over source disagreements; Protobuf is its compiled representation and DuckDB its generated read model.

## Review procedure

1. Read `AGENTS.md`, the compiler model and validator, and the current checkpoint in [Current state](../project-management/current.md). Run `cargo run -p zipeek-data-compiler -- audit` when tooling is available.
2. Treat an explicitly accepted classification checkpoint as the editorial baseline; do not repeat completed backfill. Start sequential acquisition at the audit's first unaccounted source record, preserving recorded pending decisions. If a classification backfill is explicitly outstanding, complete its recorded review range first. Retrieve related headwords, alternate readings and variants from all five sources. Check already curated entries to prevent duplicates. Exact lookup and structural counting are permitted. AI-assisted semantic classification and merge proposals require the review gates above; automatic acceptance is not permitted.
3. Decide each canonical entry, distinguish unrelated readings and homographs, group equivalent glosses by sense, and attach genuine abbreviations and variants. Preserve context-specific sense restrictions. Do not infer idiom meanings from constituent Hanzi.
4. Explicitly assess the grammatical function and semantic classification of every sense. Read inclusion and exclusion criteria in `crates/zipeek-db-gen/data/categories.csv`; choose meaningful specific categories, remove incorrect or redundant assignments, and assign independent domains only where each applies. Categories describe sense meaning, not POS, register, regional usage or expression kind. Inspect the sixteen-class POS taxonomy and actual grammar pattern definitions. Review HSK levels, qualifiers, regions, classifiers and grammar references where supported. Do not invent IDs, source records or unverified provenance. Do not copy historical classifications automatically or derive classifications from English gloss keywords.
5. Append one complete entry per JSONL line. Each numbered file holds at most 10,000 entries; do not open the next file until the current one is full. Allocate stable positive IDs from the metadata high-water marks. Existing IDs are never reassigned. Preserve source references, and document explicit omissions using the compiler contract.
6. Update metadata high-water marks when allocating identities; preserve metadata bytes when no supported value changes. Update the single current checkpoint with the exact contiguous classification review range, exceptions, next entry/sense, coverage and unresolved decisions. Preserve untouched JSONL lines byte for byte and never renumber identities. Validate source inventory, record counts, identifiers and relationships. Source checksum equality is not required for compilation. Run compiler validation and audit, then WIP compile after each substantial increment and generator verification where relevant. Report actual checks and blockers. Do not claim manual review of records not inspected.

## Classification and review status

Reviewed status requires explicit assessment of all applicable lexical fields, including semantic categories and POS. An earlier reviewed label is not evidence that classification backfill has occurred. Keep unresolved readings, source conflicts, sense correspondence and classification decisions pending; record the specific uncertainty in the affected sense's supported `usage_note` field. Complete supported corrections even when another aspect of the entry remains pending.

An empty category list can be appropriate for grammatical particles, classifiers, opaque bound components and meanings outside the taxonomy. Do not assign a word the category of the things it counts or the compound in which it occurs. A surname component is not itself a surname. Bare numerals are not automatically mathematical terminology; mathematical notation is a separate sense. Likewise, use anatomy for body parts and physiology for functions, rather than clinical specialties merely associated with them. Leave POS absent for symbols or bound components without an independently supported grammatical function; expression kind is not a POS.

The current protocol has no per-sense classification review flag or reason enum. Empty categories alone cannot distinguish reviewed absence, unresolved classification and unreviewed data. Preserve a concise review range and exceptional uncertainties in Current state, with meaningful sense notes where needed. Do not add unsupported JSONL fields or make semantic categories universally mandatory. Counts of empty fields across the entire corpus are not counts of editorial defects.

Record genuine uncovered semantic domains in Current state with representative sense IDs for later taxonomy review. Keep known meanings without a suitable category distinct from unresolved meanings or readings. Do not redesign the taxonomy or force a nearby category to increase coverage. Restrict form-specific HSK membership and sense associations to supported readings and usages; a generic variant cross-reference alone does not resolve every polysemous usage.

The compiler audit reports entry and sense category coverage, reviewed entries lacking categories, POS coverage, active taxonomy representation and category sense frequencies independently of source coverage. It requires structural validation first: invalid/retired category references, duplicate category references and unsupported POS values fail before a successful audit. Successful audits therefore report zero invalid references. Coverage percentages measure field population, not the linguistic quality of assignments. Human review remains necessary.

The final deliverable is a Protobuf dictionary. Temporary JSONL files can be removed only after complete source reconciliation, licensing clearance and verified lossless export/recompile. The compiler's export command restores editable batches.

## Staged new-entry proposals

`data/proposals/cedict-2941-2947.json` contains six identity-free entry proposals (seven CC-CEDICT records), five AI-authored example candidates and six provisional vocabulary difficulty profiles. The two traditional stainless-steel spellings share one proposed entry. Frequency difficulty remains unknown. No permanent IDs or reviewed status are assigned.

`cargo run -p zipeek-data-compiler -- proposal-validate crates/zipeek-data-compiler/data/proposals/cedict-2941-2947.json` loads the pinned source index, checks the canonical/source content baseline, rejects already-accounted CEDICT records and duplicate headword/readings, validates vocabulary metrics and rationale, and constructs a temporary in-memory dictionary using the existing protocol validator. It never writes canonical data. This initial operation supports new entries only; existing-entry merges, acceptance transactions, model-driven generation, persisted difficulty assessments and publication are not implemented. Semantic review remains mandatory. A changed baseline requires re-review; the staged pilot is not a permanent regression fixture across future editorial changes.

## Commands

```powershell
cargo run --release -p zipeek-data-compiler -- validate
cargo run --release -p zipeek-data-compiler -- audit
cargo run --release -p zipeek-data-compiler -- compile target/dictionary-wip.pb --wip
```

Compilation validates current inputs, reuses byte-identical output and safely replaces changed output through a synchronized temporary sibling. `cargo make db-compile` invokes the standard WIP compile; `cargo make db-full` includes this step automatically. Do not edit generated Protobuf directly. WIP compilation does not authorize publication of incomplete or unlicensed data. See [regeneration](schema/regeneration.md) for DuckDB generation.

## Grammar presentation enrichment

Author each compact `short_label`, canonical `pattern` and primary grammatical `function` in `data/grammar/patterns.csv`, keeping the original stable pattern ID, title, explanation, pinyin and provenance. Use consistent notation (`S`, `V`, `O`, `N`, `Adj`, `Adv`, `CL`, `…`, optional parentheses, `+` and numbered placeholders). Distinguish separate uses of the same particle; avoid truncating descriptive labels mechanically or assigning functions from English keywords. The function vocabulary is declared in the pedagogy catalogue and checked by database schema constraints. UI icons belong to the web presentation mapping, never the authored CSV. Leave all three fields empty until an entry is editorially enriched. The initial 111 entries are authored drafts, not external HSK verification; 432 remain. Review against actual explanations and course examples, preserve source identities and refresh the manifest size and SHA-256 whenever editing the CSV. During R816 WIP the generator does not enforce the compiled grammar SHA-256 against the verified CSV. The metadata digest remains provenance and should be refreshed when practical; the source manifest still requires its actual size and SHA-256. The compiler continues checking the grammar ID inventory, and vocabulary taxonomy pin verification remains mandatory. This temporary policy allows grammar presentation edits without coordinating the lexical fingerprint; restore strict grammar pin enforcement before release acceptance.


## Resumable compiler refinement

The compiler acquires validated lexical entities before attempting independent difficulty and example enrichment. A failed example request cannot discard the lexical candidate or count toward the lexical circuit breaker. Enrichment has pending, partial and complete states; valid individual examples survive failed repair. The [compiler architecture](../architecture/modules/data-compiler.md) owns reconciliation, error, identity, context and persistence contracts.

Configure the existing permitted provider through `ZIPEEK_AI_ENDPOINT`, `ZIPEEK_AI_MODEL` and optional `ZIPEEK_AI_KEY`. Endpoint/model identifiers and keys are not hardcoded in tracked tasks. The approved default context window remains 20,000 tokens, with a conservative safety/template reserve and explicit output allowances. `refine-check` requires real native tools and structured output even though supplementary research during acquisition may return no evidence. It also exercises the actual lexical response schema with synthetic ordinary-word and expression fixtures and verifies the compiler-owned selector translation. When lexical reasoning is configured as disabled, any provider-reported reasoning characters in these lexical probes fail preflight. These are compatibility tests, not a corpus quality assessment. Ordinary conversational completion remains strict.

From the repository root:

```powershell
cargo make db-refine-check
cargo make db-refine-init
cargo make db-refine
cargo make db-refine-status
cargo make db-refine-enrich
cargo make db-refine-validate
```

`ZIPEEK_REFINEMENT_WORKSPACE` defaults portably to `target/dictionary-refinement-reconciled` and can select another workspace. `db-refine-init` remains non-destructive. For an intentional clean run, stop the writer and execute `cargo make db-refine-reset` instead of deleting files manually. This command initialises an absent workspace or rebuilds an existing recognised detached workspace under its writer lock, removing its previous candidates, checkpoints, baseline and plan only after a replacement baseline has been prepared. It refuses active writers, unrecognised manifests, linked paths, unrelated top-level contents, protected data/source paths and detached accepted output such as `canonical/`. Move accepted output elsewhere before resetting. Previous contents are staged temporarily beside the workspace and retained on an incomplete replacement; reset logs and the existing timestamped run logs live outside the workspace. It is not a power-loss-atomic transaction. `db-refine` initializes or resumes the pinned corpus, using 50-source-record scheduling windows. It commits each valid lexical group to the candidate journal before enrichment. Difficulty and example failures have independent three-failure circuit breakers. An open enrichment circuit pauses that stage for the invocation; later lexical entities continue. Explicit `db-refine-enrich` invocations resume pending stages without regenerating successful research or lexical output. Successful difficulty and retained examples are independently durable, and enrichment revisions can record partial recovery.

### Throughput controls (R816 WIP)

`db-refine` defaults to four in-flight lexical jobs with ordered commits. Set `ZIPEEK_AI_CONCURRENCY` to 1–32 according to measured provider throughput. `ZIPEEK_AI_RESEARCH_MODE=local` (default) uses bounded compiler-owned supplementary evidence; `model` restores model-directed tool research. `ZIPEEK_REFINEMENT_ENRICHMENT=deferred` (default) publishes lexical candidates with pending enrichment; `inline` also performs enrichment during acquisition. Resume interrupted windows before running `db-refine-enrich`; the two writer commands must not run concurrently. Explicit enrichment schedules independent difficulty work concurrently, retaining ordered example validation and revision publication.

Unset `ZIPEEK_AI_TOOL_TOKENS` and `ZIPEEK_AI_OUTPUT_TOKENS` to omit completion limits from compiler requests. Provider limits, stage deadlines and conservative context accounting still apply. `ZIPEEK_AI_CONTEXT_TOKENS` defaults to 20,000; configure the actual provider capacity. Optional `ZIPEEK_AI_RESEARCH_MODEL`, `ZIPEEK_AI_DIFFICULTY_MODEL`, `ZIPEEK_AI_EXAMPLES_MODEL` select models at the same endpoint. `ZIPEEK_AI_LEXICAL_REASONING`, `ZIPEEK_AI_DIFFICULTY_REASONING`, `ZIPEEK_AI_EXAMPLES_REASONING` override the shared reasoning setting (`auto`, `enabled`, `disabled`). Provider support and editorial quality must be tested. Existing valid checkpoints are reused; do not delete the workspace. Status now distinguishes completed-window counts from partial-window checkpoint activity.

The compiler keeps its original complete-window prefix, a corpus-wide source/spelling/example duplicate index and separate group-owner outcomes. An alias never receives an independent lexical identity or inference request. Linked records whose owner deferred remain deferred. Status distinguishes source-record counts, lexical entities, pending enrichment, journalled candidates and sealed JSONL partitions. Journal counts can temporarily lead appended rows while a writer is active; status does not claim an integrity pass. Deferred and proposed records are not accepted canonical coverage.

### Structured inference reliability (R816 WIP)

Structured refinement retries transient transport failures (including HTTP 408, 429 and 5xx) and request deadlines up to twice after the initial request, with staggered exponential backoff. Each request retains its 300-second deadline. Model-output repair is a separate bounded attempt. Permanent provider errors, invalid source data and integrity failures remain errors. After exhausted transient lexical preparation failures, already-started jobs can finish their stage checkpoints while new scheduling stops; ordered publication resumes only when the failed source owner is retried. No infrastructure failure is automatically classified as an editorial deferral. `Ctrl+C` still cancels the invocation. The default local research path makes no AI tool requests; model-directed research transport retries and adaptive concurrency remain pending.

The version-5 lexical response contract uses an empty or singleton `proposals` array. A proposal contains a single constrained classification (`word`, `idiom:chengyu`, etc.), one or more senses and optional integer source selectors. The compiler translates the classification to the canonical kind/subtype and maps selectors to exact eligible snapshot/record pairs; raw source identities are not model output. Identical eligible selections are deduplicated, ineligible selections are rejected, and deferrals cannot carry proposal fields. Matching corroborating sources are not themselves grounds for deferral. Mandatory source provenance and semantic validation remain unchanged. Aggregate window diagnostics report newly completed record checkpoints and candidates, excluding recovered final checkpoints; recovered intermediate inference stages are not a measure of new inference work. The reliability-only iteration retained the version-3 workspace. The identity-aware iteration required version 4 because group ownership changed. The current lexical response contract requires version 5 and window run version 3; reset the configured workspace or use a new path. Stop the old writer before installing and testing the updated compiler.

### Existing workspaces

Stop the old writer before upgrading its source. Preserve both `target/dictionary-refinement` and `target/dictionary-refinement-reconciled`.

For a reconciled version-2 workspace containing the earlier raw difficulty/example proposal fields, explicitly upgrade into a separate destination:

```powershell
cargo make db-refine-upgrade
```

The default destination is `target/dictionary-refinement-reconciled-upgraded`; override `ZIPEEK_REFINEMENT_UPGRADE_OUTPUT` if it already exists. The command refuses an existing destination. It copies the baseline, reconciliation plan, windows and completed stages, wraps known complete enrichment values, refreshes copied completion hashes and leaves the original unchanged. The new corpus manifest is published last. An interrupted upgrade leaves an incomplete detached destination for inspection; it never deletes the original or silently blesses that destination. Original completion hashes are checked before their copied hashes change.

Select the upgraded workspace through `ZIPEEK_REFINEMENT_WORKSPACE`, then materialize its completed prefix before continuing:

```powershell
cargo make db-refine-materialize
cargo make db-refine-status
cargo make db-refine
```

`db-refine-materialize` needs no inference connection or model configuration. It recovers the journal or imports completed proposal windows in deterministic order, retaining reserved high-water marks. It does not accept or install candidates.

Older version-1 through version-4 corpus formats cannot be opened or migrated by the current version-5 compiler. It produces a workspace incompatibility error; retain that workspace and its earlier compiler/export path for explicit editorial reconciliation. Historical model-rejection diagnostics lacking a typed stage become an unclassified editorial deferral, not invented lexical success. Historical HSK deferrals without stable source IDs require review and are rejected by upgrade.

Research, lexical and difficulty stage files keep their original input fingerprints during upgrade. Changed prompts, schemas, group membership, methodology or prior-window fingerprints are not silently rekeyed. In particular, an old completed example stage in an otherwise incomplete record may require specific re-review under the new target-pair contract. Preserve the original stage for inspection. This upgrade is not a general checkpoint-format migration or a reason to delete workspaces and repeat the full corpus.

### Typed reference planning (current corpus format)

The current version-6 corpus workspace records directional reference assertions in `reconciliation.json`. It distinguishes direct abbreviation assertions, reverse abbreviation assertions, same-reading orthographic equivalence, see-also and pronunciation references. Only pure and unambiguous abbreviation attachments to a single-gloss terminal can share its inference owner, and a resulting multi-sense proposal is deferred rather than given guessed sense scope. Mixed abbreviation and variant definitions remain explicit review cases. Independently defined see-also, reverse abbreviation and pronunciation records retain their own inference jobs and source evidence; optional references are not automatically promoted to canonical relationships. A later source target can be read from the pinned snapshot without waiting for its candidate to be published.

`db-refine-status` adds `planned_abbreviation_records`, `planned_unresolved_reasons` and `reference_targets_by_kind`. The latter counts reference annotations and their lookup outcomes, not accepted canonical relationships; `planned_abbreviation_records` counts source members, not fully validated published entries. The plan counts include records that may later defer during model validation or HSK review.

Pure same-reading orthographic aliases exclude their own duplicate representative during target lookup; if no other candidate exists, the result is a cycle. Multiple matching candidates can resolve to one common definition-bearing terminal only when all branches resolve independently without abbreviation attachment. Mixed definitions, unresolved branches, distinct terminals and unanchored cycles are not arbitrarily merged. The independent pinned-source audit projects 114,791 groups, 2,391 linked records, 8,310 unresolved records and 30 abbreviation members; native execution must confirm those counts.

The version-6 manifest intentionally rejects earlier lexical contracts, even if the reconciliation digest is unchanged. Use `cargo make db-refine-reset` for a deliberate fresh run of the configured workspace, or choose a new path and run `db-refine-init` to retain previous results. The reset command recognises the version-2 through version-6 manifest shape; corrupted or unknown manifests require explicit review. `db-refine-upgrade` does not migrate an older reconciliation graph or lexical contract. Within a version-6 workspace the existing journal and checkpoint recovery rules still apply.

Bird and chemistry domain markers are passed as sense classification evidence and may be removed from a proposed display gloss only when its assigned category supports that marker; scientific names and meaningful restrictions must be preserved. The scheduler allows up to twice the configured concurrency in ordered slots while limiting active jobs to the configured concurrency. Neither domain classification quality nor scheduler speedup has yet been measured in native execution.

### Lexical category retrieval and optional metadata

Version 6 combines existing inclusion-text/label overlap with curated whole-word and phrase aliases (including simple plural matching), domain annotations and active taxonomy ancestors. Alias matches and domain roots rank above ordinary keyword matches. Ancestors and retrieved evidence are candidate fallbacks. The search uses independent primary source glosses separately for phrase matching, not historical citations or linked reference targets; it logs the source glosses and ranked candidate IDs at debug level. The 24-candidate cap and strict active-ID scope remain. Aliases are retrieval hints, not deterministic semantic assignments; inclusion/exclusion definitions still control model selection. No embedding provider or new model dependency is introduced. Bird/chemistry gloss cleanup remains limited to the existing explicit markers.

A lexical proposal with independently supported meanings must not be deferred solely because categories, grammar links or matching source selectors are absent or unsuitable, or because a source is flagged for review. Empty optional arrays are valid; multiple independent meanings are preserved as distinct senses. Genuine identity/meaning conflicts remain eligible for deferral, and the compiler retains the separate abbreviation-scope check. These are prompt constraints, not a guarantee that an LLM obeys them. Staged proposals remain unreviewed and canonical acceptance remains explicit.

### Candidate layout and recovery

```text
target/dictionary-refinement-reconciled/
  corpus.json
  reconciliation.json
  workspace.lock
  baseline/
  windows/
    00000001-00000050/
      run.json
      window.lock
      record-00000001-research.json
      record-00000001-lexical.json
      record-00000001-candidate.json
      record-00000001-difficulty.json
      record-00000001-examples_progress.json
      record-00000001-examples.json
      record-00000001.json
      batch.json
      complete.json
      enrichment-00000001.json
  candidates/
    manifest.json
    publication.lock
    commits/
      00000001.json
    entries/
      001.jsonl
      002.jsonl
    seals/
      001.json
  canonical/
```

Stages and optional files appear only when applicable. One unique lexical entity counts as one JSONL entry; senses, aliases, examples and source windows do not consume extra lexical-entry slots. A full 10,000-entry partition is sealed with its checksum, count and byte length, and the next partition begins automatically. The partial final partition remains recoverable through the commit journal. Completed earlier partitions are not rewritten when another candidate arrives.

Candidate publication uses synchronized immutable commits followed by synchronized appends. After process termination, recovery can reconstruct a missing or partial final committed row. Changed rows, unexpected extra data, duplicate source ownership and incompatible manifests stop recovery. Do not edit journal files, seals, run manifests or checksums to force a resume. The protocol requires hard-link support for no-replace immutable publication and OS file locking. Windows behavior and power-loss limitations are described in the architecture; this is not a multi-file transaction guarantee.

### Examples and review

The model receives explicit permitted simplified/traditional target pairs. Both sentences must use one consistent pair; it need not contain every orthographic alternative. Canonical numeric Pinyin and compiler-supplied literal reading tokens remain intact. Incorrect tones, unrelated script pairing, invalid sense indices and duplicates receive bounded repair. Independently valid examples are checkpointed before repair and can remain partial. No Chinese text replacement or pronunciation guessing is performed.

Review the exact effective proposals and all deferrals. Enrichment revisions cannot change lexical contents, replace completed stages or drop retained examples. New revisions change the review digest. Acceptance is explicit:

```powershell
cargo make db-refine-validate
$env:ZIPEEK_REVIEWED_SHA256 = "<review_sha256 after reviewing the exact contents>"
cargo make db-refine-accept
```

Acceptance currently refuses pending enrichment and requires the same reviewed completed-prefix digest. A later candidate from an incomplete window is not silently included. Export creates a new detached `canonical/` directory with numbered files of at most 10,000 entries; new entries, examples and assessments remain pending review. Existing destinations are never overwritten. Use a different destination through the direct `corpus-accept WORKSPACE NEW_DIRECTORY` command when necessary.

Fresh-corpus output reserves every existing lexical, sense and sentence identity. Its `identity-review.json` contains provenance/form-based mapping candidates, including missing or multiple matches. Those mappings are unresolved editorial work. No merge redirect, personal-data migration, active replacement or installation is authorized. Preserve current canonical JSONL, original datasets, notices and learning data.

### Logging and current limits

The capability-check, primary and enrichment tasks configure separate native UTF-8 files per invocation under `target/logs/refinement/`. Each filename contains the task prefix, UTC Unix seconds and fractional nanoseconds, and the process ID: `refinement-<seconds>.<nanoseconds>-<pid>.log`, `check-...log` or `enrichment-...log`. The compiler prints the actual file path at startup; the file is exclusively created and existing logs are never overwritten. Logs are independent of the disposable refinement workspace. There is no mutable `latest.log` alias; select the most recently written refinement log in PowerShell:

```powershell
$log = Get-ChildItem .\target\logs\refinement -Filter 'refinement-*.log' -File |
    Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1
if ($log) { Get-Content -LiteralPath $log.FullName -Tail 30 -Wait }
```

For direct compiler runs, use `ZIPEEK_LOG_FILE`, `ZIPEEK_LOG_FILTER`, `ZIPEEK_LOG_FORMAT`, `ZIPEEK_LOG_ROTATION` and optional `ZIPEEK_LOG_PER_RUN=true`. Per-run mode requires non-rotating output (`ZIPEEK_LOG_ROTATION=never`); otherwise existing explicit append/rotation behavior is preserved. Compiler command start, normal completion or failure and elapsed duration are logged; the refinement startup event also includes the reconciliation digest. Existing text/JSONL, independent filters, non-lossy bounded queue and shutdown flushing remain. Trace fields identify stage, record/group owner, attempts, rejection class, model, request duration, estimated or reported tokens, checkpoint recovery, pending enrichment, committed candidates and sealed partitions. Throughput and remaining-duration fields are runtime estimates, with source records and unique entities counted separately. Credentials, raw private reasoning and private learning data are excluded.

This is an unverified source checkpoint. No compilation, formatting, tests, live inference, benchmarks, Docs generation/validation or archive verification commands were run, as requested. Owner acceptance should include the authored native/HTTP regression suites and Windows interruption cases before a long corpus run. Provider concurrency benchmarking, comprehensive source-error cleanup, exact provider/tokenizer discovery, research-round persistence, large-evidence partitioning, complete five-source reconciliation and approved identity-preserving installation remain outstanding. Explicit review/export still requires memory proportional to the assembled dictionary.

## R816 validation and recovery hardening

The detached lexical journal is published only after mandatory canonical validation. Optional example and difficulty failures retain the lexical entry. Schema-invalid drafts cannot publish partial examples; a separate recovery operation retains valid examples from schema-valid drafts. Retained example prefixes are monotonic. Pending enrichment attempt counts accumulate across revisions, and saved examples in an interrupted window are reserved against duplicate generation by other entities. Run `cargo make db-refine` to resume an unfinished window; `cargo make db-refine-enrich` revises completed windows. Compatible existing checkpoints are reused, subject to fingerprint, integrity and domain checks. Candidate JSONL remains detached and uses 10,000 unique lexical entries per full partition.

## Classifier associations

Maintain classifier evidence and sense-specific relationships using the [classifier CSV workflow](vocabulary/classifiers.md). Source annotations and AI suggestions remain pending until explicit review; no automatic promotion or installed database changes. The compiler materializes accepted relationships through the existing lexical reference contract in a detached dictionary.


## Optional native lexical evidence (R816 WIP)

The native lexical-source crate (`crates/zipeek-lexical-sources/README.md`) adds an optional, read-only source service for desktop and native AI tools. Kaikki uses a persistent sharded binary index of byte offsets into the original local JSONL; no full-file in-memory dictionary, startup network request, generated database import or mandatory source dependency. Written form and script aliases are verified on retrieval, explicitly non-Mandarin senses are filtered, and unqualified senses remain candidates. Desktop status, prepare and lookup IPC commands are available, with optional asynchronous startup indexing. The native refinement worker and diagnostics use the shared evidence service and its AI tool registry adapter.

Baidu Hanyu remote lookup is enabled by default; persistent caching defaults off. The Providers tab exposes independent persisted remote and cache settings. Neither setting establishes provider permission; review applicable access, retention and redistribution terms. No standalone crawling schedule or automatic transport retries. Both sources provide provenance-bearing bounded evidence, not accepted lexical entities. Review licensing and sense identity before operational use. Keep the JSONL and generated indexes/caches outside source archives. The crate README documents commands, source fingerprint/rebuild behavior, resource limits, and verification status.

## Development desktop refinement diagnostics

The Dictionary refinement diagnostics panel opens on **Activity**. Configuration displays the AI endpoint/model and accepts the next-run context window and session deadline (60–1800 seconds, default 600). Providers shows availability, local index preparation, lookup tests and Baidu mode controls. Queue lists running jobs first, then pending and retry-scheduled jobs in scheduling priority order, then blocked source-only records; History lists attempted jobs by most recent update; Errors contains current diagnostic failures and jobs with failed attempts, including historical failures after a successful retry. Normal deferrals and blocked jobs are not errors. A single persistent queue summary above the subtabs shows counts for each state, including blocked; Activity shows run-specific tool calls and failed attempts, not duplicate queue totals. Queue, History and Errors share icon-based state indicators with accessible names and tooltips, backend search/state filters and compact icon navigation with pages of 10 (20/50 selectable). State and page-size changes apply immediately. The visible list refreshes every 2.5 seconds after each response while refinement runs, retaining its last successful data on a periodic refresh failure. The summary and list are independent live queries, not an atomic snapshot. Individual job details replace the table within its full-width panel, with a Back action preserving filters and page position. Raw payloads are expandable; durations use shared human-readable formatting and retain raw millisecond tooltips. Current errors display inline rather than opening another drawer. The detail query returns up to 64 attempts, 64 changes and 128 events for that target, with 10 records displayed per detail page. The current status and Start/Stop controls remain stable across all six tabs; no global expanding error panel. The native worker is independent of the mounted panel.

The authoritative worker lifecycle is Stopped, Starting, Running, Stopping or Failed. The UI separately reports a pending command, initial connection and unavailable status. Running indicates that the scheduler is initialized, not that an AI request is necessarily in flight. The current stage distinguishes queue initialization, local index preparation, inference capacity wait, queue claim/idle, entry loading, evidence lookup, reasoning, validation and settlement. Worker status is polled independently every 750 ms after each response; queue and provider status use separate slower polls. A worker status timeout is shown as unavailable rather than stopped. A command acknowledgement timeout leaves the outcome unconfirmed until a new native status arrives.

The current run's model, context window, acceptance and terminal timestamps, counters and latest 32 events are in memory. Consecutive identical events are deduplicated. Job history remains persisted in the operational dictionary; the live event list is not a durable run log. The three-consecutive-failure protection is retained, but terminal diagnostics name the target, attempt and category. Authentication and explicit provider request rejection pause immediately after settling the attempt; busy/unavailable errors receive a longer retry delay. A full readiness-aware circuit breaker and automatic stale-revision rescheduling remain future work. The independently owned local index build may continue after a worker stops. The AI session budget is independent of shorter per-request transport limits.

Provider tests use the existing native bounded lookup service, not an independent HTTP client. They are manual, show local/cache/remote origin, elapsed UI time, returned evidence and inline typed errors. A failed lookup retains the query, elapsed time, native diagnostic, failure category and guidance for manual recovery; the same current provider issue is visible in Errors and clears after a successful lookup. No automatic retry is added. A cache hit does not verify remote connectivity; disabled providers cannot be tested. Provider status polls report configuration and index metadata, not a full integrity scan or Baidu network probe. A Kaikki index status failure does not disable Baidu configuration. Baidu mode changes persist to app-local data and take effect for subsequent requests after an in-flight lookup finishes. Provider and history results survive switching subtabs while the diagnostics panel remains mounted. Details are loaded only for the selected job. Pagination is a live view, not an immutable run snapshot.

Desktop acceptance: verify all four provider modes, persistence after restart, early event recording below the retention threshold, Queue/History/Errors paging and full-width job details, stable header on failure, and a local lookup, cache-only miss, disabled Baidu, empty evidence, provider errors, history search/filter/pagination, switching tabs during a lookup, initial connection, a disabled Start with an explicit configuration reason, Starting during index preparation, idle with no eligible jobs, waiting for inference capacity during foreground inference, active entry and AI activity, failure after repeated errors, stop during initialization/research, status recovery after a failed command, and switching views without resetting the run.

### Desktop diagnostic logging

The desktop host initializes the existing `zipeek-logging` subscriber during Tauri setup. Default output is daily JSONL in the application local-data directory under `logs/app.log.YYYY-MM-DD` (Windows: normally `%LOCALAPPDATA%/com.jozef.zipeek/logs`); fourteen rotated files are retained by the default writer. Explicit `ZIPEEK_LOG_FILE`, `ZIPEEK_LOG_FORMAT`, `ZIPEEK_LOG_ROTATION`, `ZIPEEK_LOG_FILTER` and related overrides retain their existing semantics. Development diagnostics → Logs reads only recent records from the newest default application log, at most 128 KiB and 200 complete lines, with live refresh and severity/text filtering. It does not read arbitrary paths, older files or custom log destinations. The view is debug desktop-only; the desktop host logger is available in release as well. Native AI sidecar logging remains separately configurable.

Refinement logs correlate job target, attempt, revision, stage, elapsed time, configured session budget and failure class. Persistent attempt errors remain in DuckDB; bounded `failure_context` events store safe diagnostic metadata, and available supplementary provenance is recorded even when the final model response fails validation. Raw AI prompts, hidden reasoning, credentials and raw provider bodies are not added to these new trace events. Logs are not a complete process-wide crash dump or a replacement for service logs.

The model contract `native-lexical-refinement-2` accepts semantic changes only. Entry ID and expected revision are supplied by the application-owned claim and entry snapshot; the database still checks current revision at commit. Supplied identity/revision fields and unsupported senses/evidence are rejected. No new lexical mutation capability is introduced. Baidu missing-errno responses report safe envelope shape flags, not a guessed alternative response contract. A live response is still needed to determine whether the upstream endpoint changed.

## Headless development refinement

The development CLI invokes `zipeek-native::NativeRefinement`, including the same evidence tools, proposal validation, revision checks and transaction service used by the desktop host. It does not invoke Tauri IPC. Release CLI builds reject refinement, preserving the development-only mutation boundary.

Always supply `--dictionary FILE` and either an exact `--entry`, an explicit `--entry-id`, or `--limit` (1–1000). An entry selection defaults to one attempt; a limit counts settled attempts, including deferrals and failures. Bounded workers exit when no eligible item is ready; they do not wait through retry delays. Exact Hanzi searches with multiple lexical identities fail and print candidate IDs/readings. Selection is applied inside the transactional claim query, so it cannot fall back to an unrelated entry. Source-only blocked jobs remain excluded.

```powershell
cargo run -p zipeek-cli -- dictionary refine --dictionary C:\work\hanzi.duckdb --entry 负担 --dry-run --verbose
cargo run -p zipeek-cli -- dictionary refine --dictionary C:\work\hanzi.duckdb --entry-id 100000 --dry-run --json
cargo run -p zipeek-cli -- dictionary refine --dictionary C:\work\hanzi.duckdb --limit 10 --benchmark --json
cargo run -p zipeek-cli -- dictionary refine --dictionary C:\work\hanzi.duckdb --status
```

`--dry-run` holds a read-only database connection while copying the source into a unique directory under `target/refinement-runs/`, then executes the normal mutation/validation path only against that detached copy. `--benchmark` implies this isolation. The source checksum is compared after execution; `report.json` records that result, worker state, bounded stage/attempt timings and sample statistics. Copies and reports are retained for inspection and excluded from source archives. No personal database is opened. A source WAL is refused; checkpoint and close the app first. DuckDB's process-level file lock prevents a live GUI writer and CLI from opening the same source concurrently. The CLI refuses `ZIPEEK_NATIVE_DICTIONARY` overrides to keep the explicit source path authoritative. Do not copy an active writable dictionary outside this guarded path.

`--endpoint` and `--model` use the existing compatible-provider configuration and transport; the default is Local AI at `https://localhost:1430/v1/`, model `local-gguf`. Supply an optional API key through `ZIPEEK_AI_API_KEY`, never a command-line argument or capture. Start the existing AI service independently before running the CLI. `--context` is the client admission budget, not a reconfiguration of the running model server. `--timeout` sets the whole AI session budget (60–1800 seconds); the existing per-request HTTP deadline remains independent. `--reasoning auto|disabled|enabled` is an explicit experiment using the provider's existing reasoning control. Unsupported control remains a provider error.

`--data-root` selects the native lexical-source settings/cache directory; the default is `target/refinement-services`. Existing Kaikki indexes may be reused through `ZIPEEK_LEXICAL_CACHE_DIR`. Source availability, Baidu permissions/mode and provenance retain the native service's rules. Ctrl+C requests cooperative cancellation, drops active inference transport, settles the claim as interrupted and closes the database. A provider kernel may finish before cancellation is observed. Independently scheduled Kaikki indexing can continue while the worker stops.

`--capture DIRECTORY` explicitly enables per-turn effective request and assistant-response JSON capture in a unique child directory. Captures include tool definitions, evidence and tool-call history, exclude credentials and hidden reasoning, and refuse file replacement. Parser-invalid assistant responses are captured before validation. Incomplete turns may have only a request file. Normal execution records counts/timings without raw model text. Captures are development evidence and must remain outside source delivery.

Stage timing uses a monotonic clock. Operation status distinguishes preparation, evidence lookup, request construction, awaiting first output, reasoning, answer generation, tools, validation and persistence. "Awaiting first model output" includes provider queueing, tokenization and prefill; it does not assert that all of that interval is active prompt processing. First visible output can differ from backend first output when a provider suppresses reasoning. Local HTTP reasoning progress sends bounded character counts without reasoning text. Token counts and inference throughput are logged only when the SDK reports them; unsupported measurements remain unavailable. Backend load and usage logs distinguish startup, first output, prompt/generation durations and cache hits. Benchmark reports retain at most 128 recent attempts; percentiles are emitted only for samples of at least 20 attempts. Compare validity, provenance and linguistic decisions alongside latency before changing defaults.

## Refinement category research and event inspection

Native refinement preloads bounded semantic category candidates from existing glosses. The supplementary category tool accepts one to four queries, ignores POS-only terms and returns at most twelve distinct active categories with parent metadata and matched queries. Semantic categories are optional when evidence does not justify them. Diagnostic writes are best effort and do not replace required settlement. Activity presents current operation and attempt metrics; Events separates the latest 32 live worker events from retained database history. Recorded events support target/headword and stage filters, newest-first pagination and expandable payloads, including in job details. The newest page refreshes periodically; older pages retain the displayed snapshot until refreshed (offsets can shift when new events arrive). Retention remains bounded by the existing database event policy.
