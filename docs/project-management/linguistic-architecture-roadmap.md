# Linguistic architecture implementation roadmap

Fixed supplied WASM E0382 ownership errors in preset and translation component properties by cloning owned strings at both use sites. Writing character policy, mode, prefill, guidance and assistance now consume catalogue options and validate typed candidates. Matching column-order visibility uses catalogue relations and selected format codes. Build Hanzi assembly mode, distractors and complexity, Word Mosaics length and pairs, and narrative counts and story pinyin choices consume catalogue options through shared controls. Existing typed numeric bounds and story gap constraint remain. Boolean switches, remaining authored/phrase controls, global option admission, exact material suitability, presentation metadata, live recovery admission and aliases remain pending. No schema, dependency or storage changes. Cargo/rustc unavailable; compiler and runtime acceptance deferred.

## Objective and scope

Zipeek remains a Mandarin product today. Future independent language products should share the same monolingual dictionary schema and reusable application infrastructure, not require a multilingual dictionary or speculative implementations for every language. Each database has one target language; optional linguistic domains may be empty. Linguistic properties, dataset coverage and executable product capabilities are distinct. The [linguistic blueprint](../dictionary-data/schema/linguistic-blueprint.md) owns the intended relational contracts; the [physical schema](../dictionary-data/schema/schema.md) and [lexical protocol](../dictionary-data/schema/lexical-protocol.md) describe current implementation. This article owns the remaining implementation sequence, not a second schema specification.

## Baseline and execution policy

E1–E4 have source WIP implementations for shared collections, monolingual registries, proficiency and graphic normalization. The E2C classification blueprint is isolated, not production execution. E4 still requires Rust/DuckDB/native/WASM and full handwriting geometry acceptance. The exercise catalogue foundation exists, but its runtime cutover is pending. No new language product is included in this programme. Current status and the next ready item are linked from [current state](current.md).

A checkpoint is a coherent source change, not necessarily a separate release. Do not activate a table without aligning its immediate writer, reader, admission and snapshot dependencies in the same checkpoint. Later domain-wide compiler and repository cutovers consolidate these changes; they are not permission to break existing consumers temporarily. Reuse shared queries, services, UI components and the existing refinement scheduler. Avoid duplicate authoritative representations, speculative dependencies and legacy compatibility shims. Preserve source evidence, reviewed work, licensing, stable identities, saved collections and mastery; disclose any unavoidable data-impact decision before applying it. The existing project development and regeneration policies apply.

Status vocabulary: **Ready** means dependencies are sufficiently understood to begin source inspection; **Pending** means implementation is outstanding; **Source WIP** means edits exist but acceptance is outstanding; **Accepted** requires applicable execution evidence. Linguistic tasks below are pending except E5-A1 (ready for implementation). The handwriting and plugin workstreams have their own explicit statuses. Approval of a roadmap is not approval of unrelated destructive changes or dependencies.

The [declarative presentation roadmap](presentation-roadmap.md) coordinates descriptor, context and profile cutovers with E5/E7 and the product/plugin boundary. DP1/DP2 use the existing compact Mandarin projection in source; they do not complete or replace the canonical lexical normalization below.

## E5 — Lexical foundations

| ID | Bounded deliverable | Depends on | Completion evidence |
| --- | --- | --- | --- |
| E5-A1 | Inventory entry/form IDs, spelling fields, source relationships, all SQL and typed consumers; document exact cardinalities, ownership and replacement map. | E4 | Concrete producer/consumer inventory, representative source fixtures, no unresolved identity assumptions hidden in DDL. |
| E5-A2 | Establish canonical form identity and form-type registry; make the representative form explicit, preserve existing entry and sense IDs, and define deterministic form allocation. | A1 | Form ownership, representative selection and stable identity regressions; existing alternative-form ordering retained. |
| E5-A3 | Move simplified/traditional spelling to orthography-qualified representations, with explicit preferred representation selection. | A2 | Same search/display spellings, exact-form proficiency preserved, shared native/WASM projection parity. |
| E5-A4 | Align lexical write transactions, search indexes, graphic attestation, fingerprints and snapshot admission with the new form/representation authority. Remove superseded stored spelling fields once all consumers are cut over. | A3 | Import/search/refinement round trips; no orphaned representations or duplicate authoritative spelling. |
| E5-B1 | Normalize sense identity, display ordering and explicit entry ownership; preserve current semantic taxonomy separately from grammatical categories. | A4 | Existing sense IDs and ordering, rejection of cross-entry ownership. |
| E5-B2 | Normalize definitions and glosses with explanation-language identity; preserve distinctions between missing and supplied content. | B1 | Multilingual-definition fixture, exact existing English/Chinese display parity. |
| E5-B3 | Align grammatical category registry and sense-category associations; retain qualifiers, regions and source evidence independently. | B1 | Multi-category senses and no inferred classifications without evidence. |
| E5-B4 | Normalize form/sense applicability and entry/form/sense relationship endpoints; review classifier and grammar references. | B2, B3 | Unrestricted versus restricted form semantics, ownership validation, no dangling references. |
| E5-C1 | Reconcile existing lexical snapshots, raw records, resolutions, omissions and references with blueprint source-record identity; avoid parallel evidence stores. | B4 | Raw record inventory and licence/omission coverage parity. |
| E5-C2 | Activate typed source-to-entry, form and sense evidence links. | C1 | Many-to-many mapping, source ordinals not mistaken for canonical IDs. |
| E5-C3 | Define explicit provisional versus accepted canonical identity and the publication/lookup eligibility rules; retain existing reviewed curated entries. | C2 | Unclassified data remains discoverable without pretending it is classified. |
| E5-D1 | Specify and activate reconciliation proposal and participant/candidate relations; proposal insertion cannot alter canonical data. | C3 | Validated ownership and proposal-only mutation test. |
| E5-D2 | Specify stable identity allocation and approved merge/split consequences for saved targets, progress, sense references and refinements. | D1 | Complete mapping fixtures, explicit ambiguity handling; no destructive reassignment. |
| E5-D3 | Implement atomic canonical settlement and affected-reference admission in the owning domain/repository. | D2 | Rollback on invalid or stale proposal, reviewed-data protection, reference integrity. |

E5 is complete in source only when the lexical schema, its immediate generator and query adapters agree. Pronunciation text currently carried on legacy lexical fields must retain a single current authority until E7 replaces it; do not model spelling as pronunciation or create fake inflected forms for orthographic variants.

## E6 — Grammatical features and productive morphology

| ID | Bounded deliverable | Depends on | Completion evidence |
| --- | --- | --- | --- |
| E6-1 | Feature dimensions, values, roles and validated bundles. | E5 | Lexical gender versus agreement; role-specific Swahili fixture. |
| E6-2 | Lexical inherent features and form/slot applicability; explicit unknown, defective and not-applicable states. | E6-1 | Polish aspect and gender constraints. |
| E6-3 | Paradigm classes, licensed slots and entry assignments, without Cartesian expansion. | E6-2 | Shared declension classes; no per-noun exhaustive slot storage. |
| E6-4 | Stems, roots, patterns, ordered operations and typed realizer contracts. | E6-3 | Shared regular rules and discontinuous Arabic analysis fixtures. |
| E6-5 | Sparse replace/supplement/block exceptions and explicit attested inflections. | E6-4 | Regular generation, irregular alternatives and blocked slot precedence. |
| E6-6 | Analytical form composition and validated generation/analysis interfaces. | E6-5 | Multiword Polish future and Japanese conjugation fixtures; only registered realizers executable. |

Optional morphology tables may be empty for Mandarin. Do not claim a production inflection engine from test-only evaluation.

## E7 — Pronunciation and phonology

| ID | Bounded deliverable | Depends on | Completion evidence |
| --- | --- | --- | --- |
| E7-1 | Sound units, pronunciation identities and language-variety associations. | E5 | Distinguish phonemes, phones and pedagogical lessons. |
| E7-2 | Transcription representations and form/representation pronunciation associations. | E7-1 | Preserve existing numeric Pinyin and alternative readings. |
| E7-3 | Sense-specific reading restrictions, segments, syllables and prosodic associations. | E7-2 | Multiple readings, lexical tone and stress fixtures. |
| E7-4 | Written-to-spoken alignment and current pronunciation consumer cutover. | E7-3 | Thai nonmonotonic alignment; search, TTS, audio and Pinyin lesson parity. |

## E8–E9 — Grammar, pragmatics and physical consolidation

| ID | Bounded deliverable | Depends on | Completion evidence |
| --- | --- | --- | --- |
| E8-1 | Canonical grammatical constructions and typed construction relationships. | E5, E6-1 | Existing grammar IDs and sense links retained. |
| E8-2 | Ordered expression patterns, literal parts, typed variable slots and bindings. | E8-1 | Idiom versus proverb versus productive construction; no sentence enumeration. |
| E8-3 | Usage registers, pragmatic contexts, participant roles and honorific restrictions. | E8-2, E6 | Japanese polite morphology, respectful construction and honorific lexeme remain distinct. |
| E8-4 | Semantic concepts/relations and source-backed proficiency/learning-target extensions. | E8-3, E7 | No forced cross-language equivalence or invented assignments. |
| E9-1 | Reconcile blueprint with production DDL and registry ownership; remove obsolete authority. | E5–E8 | Complete required-table/column inventories, FK and snapshot dependency checks. |
| E9-2 | Validate semantic constraints beyond foreign keys, optional empty domains and independent language fixtures. | E9-1 | Six fixture suites plus targeted adversarial cases; no claim of universal coverage. |

## R846 — Compiler, classification and deterministic generation

| ID | Bounded deliverable | Depends on | Completion evidence |
| --- | --- | --- | --- |
| R846-A1 | Canonical typed interchange models and ownership validation. | E9 | Shared domain contracts with no SQL routing instructions. |
| R846-A2 | Protobuf/JSONL codecs and deterministic ordering; update all current readers/writers. | A1 | Round trips, malformed payload rejection, stable IDs. |
| R846-B1 | CC-CEDICT parser for pinned source format and explicit annotations. | A2 | All source records accounted for, original evidence retained, malformed rows quarantined. |
| R846-B2 | Other existing source adapters, source reconciliation candidates and provenance. | B1 | Preserve pinned HSK/proverb/idiom data and licence gates. |
| R846-B3 | Deterministic provisional import for unresolved records and reuse of accepted editorial data. | B2, E5-C3 | Fresh offline `db-full` yields usable lookup without inference. |
| R846-C1 | Activate methodology, input, assessment, evidence and coverage contracts from E2C. | B3 | All in-scope records have explicit processing disposition; missing records visible. |
| R846-C2 | Canonical input fingerprints, evidence lookup tools, bounded candidate grouping and validated skip/reuse policy. | C1 | Changed relevant evidence invalidates; familiarity/length never bypasses inference. |
| R846-C3 | Shared AI classification prompt and typed batch results; independent output identity checks. | C2 | Missing/duplicate/unexpected output rejected; unresolved members retried. |
| R846-C4 | Register classification execution with existing persistent scheduler and inference gate in desktop; share contracts with compiler bulk processing. | C3 | Pause/resume/retry, reviewed protection, no duplicate workers. |
| R846-D1 | Reconciliation proposal generation and validated grouping/linking. | C4, E5-D | Ambiguous merges/splits reviewable; AI never allocates IDs. |
| R846-D2 | Admission and transactional settlement with downstream currency/eligibility updates. | D1 | Accepted canonical mapping; stale proposals rejected; affected jobs only. |
| R846-E1 | Generator-wide canonical materialization and source-specific parsing removal from generator where applicable. | D2 | Deterministic artifacts and complete inventory; no AI calls in `db-full`. |
| R846-E2 | Canonical editorial export/import, checkpoint recovery and incremental rebuild. | E1 | Rebuild preserves accepted classifications and reviewed work; changed inputs alone requeued. |
| R846-E3 | End-to-end fresh import, classification, reconciliation, export and rebuild acceptance. | E2 | Measure coverage, failed/unknown states, reproducibility and corpus quality. |

Default: every new unresolved source record or related group is analysed by AI, including 吃. Only complete validated structured/editorial evidence or identical accepted semantic inputs justify skipping inference. Preserve raw evidence and distinguish accepted from human-reviewed. Classification is a prerequisite for dependent enrichment per target, not a global corpus barrier. Bulk compiler and desktop execution use the same semantic contracts; generated DuckDB is not the sole copy of expensive editorial results. See [linguistic blueprint](../dictionary-data/schema/linguistic-blueprint.md) for admission details.

## R847–R851 — Remaining application cutover and acceptance

| ID | Bounded deliverable | Depends on | Completion evidence |
| --- | --- | --- | --- |
| R847-1 | Consolidate native and WASM repositories and shared projection contracts. | R846 | Equivalent reads, writes where supported, snapshot admission. |
| R847-2 | Dictionary Browse/search/details and orthographic preferences. | R847-1 | Existing Mandarin lookup and filtering. |
| R847-3 | Discover, flashcards and canonical reading/meaning selection. | R847-2 | Sense-aware presentation and stable target references. |
| R847-4 | Lexical refinement and classification/reconciliation diagnostics. | R847-1 | Accurate coverage and per-target dependency state. |
| R847-5 | Difficulty, visual and example enrichment alignment. | R847-4 | Input currency, reviewed protection and independent capability results. |
| R848-1 | Typed exercise catalogue admission, once per loaded catalogue. | R847-1 | All production definitions admitted; invalid contracts rejected. |
| R848-2 | Switch catalogue consumers, remove authoritative static metadata registry; retain typed execution dispatch. | R848-1 | All 22 existing exercises reachable with correct mechanics. |
| R848-3 | Database-driven configuration controls, presets and saved profile resolution. | R848-2 | Defaults/options/visibility and deterministic format order. |
| R848-4 | Material preparation, modality eligibility, simulation and session evidence contracts. | R848-3 | Existing exercises and authored material acceptance. |
| R849-1 | Personal collections and capability-driven Profile categories. | R847-2 | Preserve saved content and progress; explicit storage decisions before changes. |
| R849-2 | Typed learning evidence, mastery, Courses/Practice and statistics. | R849-1, R848-4 | Competency-specific evidence and stable progress. |
| R849-3 | Representation-aware image exercise policy and cache identity. | R847-5, R848-4 | Reviewed eligible senses, no unapproved distractor generation. |
| R850-1 | Remove obsolete contracts, duplicate metadata and unused paths after consumer cutover. | R847–R849 | No second authority; dependency and ownership review. |
| R850-2 | Audit source/licence boundaries, backup/export, performance and publication gates. | R850-1 | Corpus and artifact checks; no unapproved redistribution. |
| R851-1 | Toolchain acceptance: format, affected Rust tests, DuckDB generation and native/WASM builds. | R850-2 | Executed applicable gates, not SQLite substitution. |
| R851-2 | Full Mandarin user-flow acceptance, Docs publication, native unpack and six-language fixture validation. | R851-1 | Actual browser/native checks and reproducible source handoff; unresolved failures recorded. |

## Maintaining this roadmap

After each checkpoint, update the next ready item in [current state](current.md), record source versus acceptance status and adjust remaining dependencies based on actual findings. Keep detailed semantic requirements in the owning specification and current execution evidence in the root handoff. Do not turn this article into a completed-release chronology. Reassess tooling at each session; deferred checks remain open until actually executed. Smaller independent tasks may be reordered only if their prerequisites and current consumer integrity are preserved.

## W — Handwriting dependency boundary

The standalone Studio is not the handwriting engine. Write Hanzi, dictionary previews and recognition services must remain independently available when Studio is absent. See [handwriting ownership](../architecture/modules/hanzi-writing.md).

| ID | Bounded deliverable | Status / dependency | Completion evidence |
| --- | --- | --- | --- |
| W1 | Inventory handwriting dependencies and consumers. | Source WIP | Module/import and manifest inventory. |
| W2 | Remove unused browser dependencies from the Han domain. | Source WIP | Manifest and lockfile aligned; locked builds pending. |
| W3 | Extract geometry, ink capture and comparison into the portable engine. | Source WIP | Moved modules and tests byte-identical; consumer imports aligned. |
| W4 | Extract elastic matching, scoring and sequential session runtime. | Source WIP | Existing tests and thresholds preserved; execution pending. |
| W5 | Separate reusable recognition ranking from reference orientation, input limits and Han policy. | Source WIP | Explicit reference policy; original ranking regressions retained, execution pending. |
| W6 | Isolate reference conversion and guided activity policies from reusable writing state where warranted. | Source WIP | Portable animation state extracted; Han reference and activity policies remain in adapter. |
| W7 | Extract shared writing UI dependencies without depending on the shell. | Source WIP | Han domain frontend extracted; CSS scan and direct consumers aligned. |
| W8 | Align exercise, preview and Studio consumers. | Source WIP (presentation); remaining host dependency inventory | Existing workspace, callbacks and evidence dispatch retained; plugin extraction and browser acceptance pending. |
| W9 | Native/WASM and behavioral acceptance. | W8 | Locked builds, unit tests, geometry and browser acceptance. |

## P — Product composition and feature plugins

Use statically compiled registrations, not dynamic executable loading. Keep plugin metadata independent of frontend types; expose Yew components at a frontend boundary only. Product composition determines registration; dataset/service capabilities and user visibility remain independent. Do not introduce speculative language implementations or duplicate existing exercise dispatch. Validate actual dependency boundaries before creating additional crates. Plugins must never depend on other plugins or be imported by shared crates. Use shared domain and service contracts for reuse; see [plugin architecture](../architecture/plugins/README.md).

| ID | Bounded deliverable | Depends on | Completion evidence |
| --- | --- | --- | --- |
| P1 | Audit shell and Studio dependencies. | W4 | Source WIP: [host inventory](../architecture/plugins/host-inventory.md); final transitive extraction audit in P9. |
| P2 | Implement small portable plugin identity and descriptor contracts. | P1 | Source WIP: portable descriptor, reserved core code and duplicate validation. |
| P3 | Implement frontend component contribution contracts. | P2 | Source WIP: typed route renderer, drawer and workspace metadata; concrete service extraction P9, exercises P17. |
| P4 | Registration and validation. | P3 | Source WIP: atomic registration, path/alias/host namespace and navigation validation; execution gates pending. |
| P5 | Stable extensible drawer destination IDs. | P2 | Source WIP: namespaced IDs and portable visibility/order operations; no previous-format normalization. |
| P6 | Registered navigation contributions. | P4, P5 | Source WIP: the registered product composition supplies drawer and Profile; canonical/alias active paths and product defaults. Browser acceptance pending. |
| P7 | Generic plugin route resolution. | P4 | Deep links, unknown routes and history behavior. |
| P8 | Declarative workspace configuration. | P7 | No Hanzi-specific shell layout branch. |
| P9 | Extract reusable frontend dependencies. | W7, P3 | Source WIP: shared capture, repaint, Yew reducer adapter, writing view state, command callbacks, animation scheduling policy, dictionary request scope and readiness handle, browser scroll capability, typed guided stroke-study loading and offline recognition adapter; portable Word Set state, command identities and snapshot conflict resolution, effective AI provider and matching tolerance policy; shared preference store and Word Set repository in Services with explicit capability features; optional WASM frontend contexts for dictionary/search scope, preferences, Word Sets, browser/scroll and AI runtime/error presentation in `zipeek-plugin-web`; host retains provider lifetime. Optional appearance/theme and Han repository contexts extracted; shared speech execution, notification and speech contexts, clipboard search, diagnostic presentation and playback controls extracted; Studio navigation/query contract, Profile-owned character review and shared resize/timer lifetime extracted. Hanzi feature source has no direct shell imports; P10 separates incoming dictionary preview and hosted writing dependencies. No plugin dependency on the shell or other plugins; shared crates do not import plugins. |
| P10 | Extract Hanzi Studio into the cohesive `zipeek-plugin-hanzi` extension. | P9, P8 | Source WIP: plugin owns writing/recognition and route/drawer declarations; shared frontend owns selected-character workspace and dictionary preview. Existing modes and paths retained. |
| P11 | Register Hanzi at the Mandarin product composition root. | P10, P6 | Source WIP: executable selects typed Mandarin composition, with optional default `hanzi-studio` feature; separate language product build targets remain future work. |
| P12 | Capability-based availability. | P11 | Partial: route-declared Word Sets provider, registration-driven lexical actions and Studio data admission implemented in source. Generalized contribution-level and exercise availability, reduced build/runtime acceptance pending. |
| P13 | Remove hardcoded Studio shell dependencies. | P12 | Source WIP: shared library has no concrete plugin import or Studio lexical link; no-default-features excludes concrete plugin edge. Build/runtime and asset omission checks outstanding. |
| P14 | Native/WASM and responsive navigation acceptance. | P13, W9, P19 | Builds with and without Hanzi, deep links, preferences and browser interaction. |
| P15 | Physical plugin ownership, seed, snapshots and shared projection. | W4 | Source WIP: two owned implementations; no additional plugin dependencies. |
| P16 | Portable registration and plugin-only availability gate. | P15 | Source WIP: missing owner and disabled catalogue state; descriptor work implemented in P2. |
| P17 | Register plugin-contributed exercise implementations in existing execution registry. | P3, P4, P10, P16 | Source WIP: portable identity/version registration and atomic validation; typed registered renderers for Write Hanzi and Build Hanzi, shared Practice vocabulary loading and presentation extracted. |
| P18 | Product-aware catalogue admission and centralized availability in Practice, Quick Practice and simulation. | P17, runtime catalogue cutover | Partial: enabled database catalogue identity, owner, version and Quick admission across selection, launch, replay, preparation, rendering and simulation; catalogue defaults, presets and selected-value admission in source; remaining specialized controls, catalogue-wide option admission, catalogue preparation/service and minimum graphic coverage admission in source; exact material suitability, remaining recovery/profile capability admission and presentation metadata pending. |
| P19 | Saved profiles, session resume and omitted-plugin acceptance. | P18 | Partial: profile save/load and unfinished session recovery admit current catalogue identities and selected configuration values before mutation; preserve completed history; runtime and omitted-plugin acceptance pending. |

The Hanzi extension owns Studio and Han-specific exercise contributions; hiding Studio does not disable exercises. The generic handwriting engine remains separate. P1–P8 and P15–P16 have source WIP implementations; the executable composition supplies the drawer, Profile, route rendering, titles, workspace padding and lexical-entry actions. P9 shared frontend dependency extraction and P10 independent Studio plugin extraction are implemented in source. P11/P13 Rust product composition and omission boundaries are source WIP; P12 capability/data-coverage admission is partial; P17 executable contributions are source WIP; P18 runtime identity/ownership admission and P19 profile/session recovery have source implementations; full catalogue configuration and capability admission remain partial. Profile save/load and unfinished-session restore/cross-tab observation now resolve structural catalogue requirements; live service and candidate checks remain pending. Build and omission acceptance remain outstanding. The roadmap contains 88 tasks in total (including source WIP W1–W7, partial W8, P1–P8 and P15–P16).


P18 Setup source increment: translation direction options and writing prefill visibility now consume the catalogue. Image Vocabulary grid and correct-count choices, Listening hint visibility choices, and Type answer/prompt choices now consume catalogue order and titles. Candidate choices are checked through the existing typed catalogue validator, including the existing grid clamp and answer-kind prompt adjustment. Stable diagnostic selectors and shared controls are preserved. Boolean switches and other specialized controls, including Matching visibility, remain outstanding. Compiler and runtime acceptance pending.

R845-P18 WIP: the service-owned ExerciseCatalogueRepository now loads and validates one enabled catalogue snapshot, rejects duplicate identities, and separates optional discovery from required lookup. Native and WASM direct lookups expose find_exercise_definition for discovery and exercise_definition for required records; missing required records are typed errors. Setup panels use required repository lookup. Translation Setup now renders all five scalar bindings through shared catalogue controls: labels, descriptions, order, selected options, visibility and candidate admission derive from the installed catalogue and existing typed configuration adapter. Edits dispatch ApplyCatalogueConfiguration; no direction mapping or Boolean labels remain in TranslationSettings. The existing direction diagnostic attributes remain; the translation E2E selector now targets pressed choice buttons instead of obsolete radio inputs. Other panels, collection controls, group presentation, exact material suitability, live admission and aliases remain pending. Mandarin execution and catalogue data remain unchanged. No schema, dependency or storage changes. Added source regression assertions for required lookup and scalar Boolean edits. Compiler, rustfmt, tests, Docs generation and runtime acceptance deferred under limited-toolchain profile.

