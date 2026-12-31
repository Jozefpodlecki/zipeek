# Declarative pedagogical diagnostics, confusion modelling and adaptive remediation

## Inspected implementation status

The classified-mistake taxonomy remains a target design, not an implemented end-to-end feature. `zipeek-pedagogy/src/learning/assessment.rs` records capability, correctness/partial correctness, attempt and mistake counts, hints and assistance. `knowledge/evidence.rs::DiagnosticObservation` records target, outcome, modality, independence, cue status and optional reading, but has no diagnostic type, response span or observed-to-intended confusion link. No diagnostic-type registry, durable classified-observation table or remediation binding was found in the inspected Rust, SQL and configuration sources.

Some domain-specific feedback already exists. `zipeek-handwriting/src/matching.rs::StrokeRejection` distinguishes short strokes, start/end position, direction, order, shape and invalid geometry; `zipeek-hanzi-writing/src/practice/state.rs` presents those reasons during writing. This does not establish a shared persistent diagnostic history. Typed vocabulary grading currently compares accepted answers; generic incorrect evidence does not explain whether a mismatch was a tone, spelling or semantic mistake. Sentence assessment supplies verdicts, explanations and possible revisions rather than this proposed diagnostic taxonomy. Provisional acoustic comparisons likewise do not establish a classified tone error.

Remaining work is the proposed registry and applicability rules, validated attempt-linked observations and spans, authority/provenance and uncertainty, durable read-back, confusion projections, feedback/statistics and remediation. The design gates below still apply. This source/status review does not approve physical DDL, cognitive-cause inference, calibration, retention policy or a new mastery engine. This document remains a proposal outside the ten active task entries.

## Objective

Extend Zipeek's pedagogical engine from outcome-based acquisition and retention tracking to evidence-based diagnosis of learner mistakes, contextual knowledge, recurring confusion and targeted remediation. The engine must remain language-agnostic: database configuration defines linguistic classifications and relationships; registered capabilities implement diagnosis; pedagogy owns evidence validation and deterministic projections.

This is a development-phase target design. Refine the actual schema and contracts directly rather than introducing legacy adapters or migrations for obsolete formats. Preserve dictionary physical schema version 1 per AGENTS.md; independent personal storage and interchange contracts retain their own versioning rules. Fresh test storage is acceptable; do not silently delete real personal data. Destructive operations still require explicit approval.

## Baseline and dependencies

R894 source baseline (not the user's subsequent local changes):

-   `crates/zipeek-pedagogy/src/knowledge/evidence.rs`: `ExerciseManifest`, `AuthorizedTarget`, `EvidenceTarget`, `DiagnosticObservation`, `validate_evidence`. The observation carries outcome, modality, independence, cue status and optional reading key, but no classified error or response span. Validation rejects duplicate targets and unauthorized evidence; uncertain, invalid and evaluation-failure outcomes do not produce assessment events.
-   `crates/zipeek-pedagogy/src/knowledge/model.rs`: fixed Pinyin/Hanzi/Vocabulary/Grammar categories and fixed dimensions; `KnowledgeEntityId` combines category and catalogue key. These require coordination with language-neutral identity and representation work.
-   `crates/zipeek-pedagogy/src/knowledge/{engine,ledger,policy,projection}.rs`: inspect and extend existing domain ownership rather than create a parallel mastery engine.
-   `crates/zipeek-db/src/wasm/personal_history/`: existing repository, commit, snapshot, validation, recognition and reset paths; trace actual durable storage before finalizing DDL.
-   `docs/dictionary-data/schema/pedagogy.md`: existing recognition policy, consent, transactional journal and worker checkpoint boundaries; contains historical and WIP statements, not proof of runtime acceptance.
-   Coordinate with TODO-04 (assessment provenance), 05 (occurrences), 06 (language capabilities), 08 (storage), 09 (canonical identities), 10 (Practice catalogue), 11 (evidence efficiency), 12 (grammatical features). Inspect their current requirements and actual acceptance before implementation.

This document is a proposed work package, not an additional active queue entry. R894 already has ten active tasks. Integrate into the relevant existing task or admit under the next unused ID after a slot opens; update the index and current state accordingly.

## 1. Diagnostic semantics

Separate five concepts:

1.  Attempt: what the learner was asked to do and actually submitted.
2.  Assessment: correctness or acceptability under a declared rubric.
3.  Diagnosis: observed discrepancy, its classification, affected entities and context.
4.  Projection: recurring weakness inferred from committed evidence, with uncertainty.
5.  Remediation: selected learning activity and subsequent independent evidence of improvement.

A wrong answer is not necessarily evidence of a particular misconception. A correct answer does not establish mastery of every word in a sentence. A valid alternative is not an error. Distinguish observable discrepancy from hypothesized cause (e.g. typo versus misunderstanding). Allow unclassified mistakes and ambiguous diagnoses. Do not infer cognitive causes as facts.

### Reference scenario

Prompt intends a maximum daily transfer amount. Learner writes `这个账户的每日转账界限是五万元。`; contextually preferable wording is `这个账户的每日转账上限是五万元。`. Both lexical entries are valid. Record contextual lexical substitution only if the rubric and context support it; otherwise record an uncertain diagnosis or usage suggestion. The observation links the actual occurrence of 界限 to the intended sense of 上限, not every sense of either word. The relationship is directional: observed → intended. Reverse confusion requires separate evidence. Recognition mastery is not automatically penalized by production errors.

## 2. Declarative dictionary/configuration schema

Inspect existing registries and reuse compatible tables. The following logical relations are proposed, not finalized physical names or SQL. Define exact column types, nullability, constraints, ownership and indexes in the owning schema specification before coding.

  ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  Relation                            Required fields and semantics
  ----------------------------------- ---------------------------------------------------------------------------------------------------------------------------------------------------------------
  diagnostic_domains                  Stable code, label, description, display order

  diagnostic_types                    Stable code, domain reference, label, description, optional parent, enabled status

  diagnostic_type_applicability       Type, knowledge dimension, representation/modality, required capability; explicitly permitted combinations

  diagnostic_authority_policies       Type/capability, allowed authority, evidence admission rules, confidence interpretation

  remediation_strategies              Stable code, title, description, registered strategy implementation

  diagnostic_remediation_bindings     Diagnostic type, strategy, priority, applicability requirements

  lexical/grammar relations           Reuse existing canonical sense, construction, feature and occurrence relations; distinguish curated semantic relationships from learner-specific observations
  ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

Seed language-neutral domains and configurable types: orthography, transcription, phonology, morphology, syntax, semantics, pragmatics, writing and comprehension. Examples: lexical substitution, collocation mismatch, register mismatch, missing element, agreement error, word order, tone substitution, component substitution, stroke sequence, phoneme confusion. Mandarin-specific types are configuration contributions, not generic enum variants. Support Arabic gender agreement and Japanese register distinctions without changing generic consumers.

Use stable namespaced codes; validate parent cycles, dangling references, unsupported capability bindings, incompatible dimensions and duplicate definitions. Do not validate fixed row counts. Define localization/label ownership consistent with existing registries. Taxonomy data must not contain executable code or arbitrary SQL. Keep the supported executable contracts typed.

## 3. Personal evidence schema

Extend the authoritative personal database, not the read-only dictionary. Reuse existing attempt/session identities and journal transaction boundaries. Do not create duplicate attempt authorities. Proposed logical relations:

  --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  Relation                                    Required fields and semantics
  ------------------------------------------- ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  assessment_attempts (existing or refined)   Stable attempt ID, logical session ID, exercise/contract identity, context/material revision, timestamps and policy snapshot, consent scope, completion state

  diagnostic_observations                     Observation ID, attempt ID, type code (or explicit unclassified status), affected dimension, modality, authority, confidence status, disposition, evaluator provenance, cue/assistance status

  diagnostic_occurrences                      Observation ID, role (observed/intended/related), occurrence identity, source text revision, span start/end and coordinate convention, representation/language, optional bounded text snapshot

  diagnostic_entity_links                     Observation ID, role, canonical entity identity and kind, optional sense/feature identity, resolution status

  diagnostic_corrections                      Observation ID, candidate correction identity or bounded text, acceptability and explanation; multiple alternatives permitted

  diagnostic_reviews                          Observation ID, review/retraction/supersession event, reason, provenance and timestamp

  remediation_assignments                     Strategy, source observation/projection identity, target set, status, scheduling policy and timestamps

  remediation_outcomes                        Assignment, follow-up attempt, independent evidence references and outcome

  diagnostic_checkpoints                      Derived projection identity, source watermark/fingerprint, policy revision, computed state
  --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

Store confidence as an explicitly defined bounded value or unknown; never equate model self-confidence with calibrated probability. Separate diagnostic severity, correctness and pedagogical admission. Multiple observations per attempt and per target are valid; preserve one eligible mastery event per existing evidence key where policy requires it. Prevent duplicate counts for multiple labels on one discrepancy. Define deterministic IDs or idempotency keys for retry and re-evaluation; conflicting payloads must fail explicitly. Retain provenance and distinguish superseded evidence from active evidence.

Use canonical identities across dictionary refreshes; do not use display strings or transient row positions as authoritative keys. Cross-database references require application validation and documented orphan handling, not fictional cross-file foreign keys. Unresolved lexical identities may remain supporting-only. Define Unicode span units explicitly (e.g. UTF-8 byte offsets at valid boundaries) and convert at UI boundaries; preserve repeated occurrences and normalization mappings. Never locate a correction by global string replacement.

## 4. Domain contracts and capability resolution

Extend existing pedagogy contracts with typed diagnostic records and validation. Keep pure domain logic independent of SQL, Yew, providers and concrete language implementations. Resolve language-specific algorithms through the approved language capability registry. Use registered type identifiers rather than hardcoded language-specific enums. Generic structural roles and authority categories may remain typed enums.

Required inputs: immutable prompt/rubric, submitted response, allowed alternatives, explicit languages and representations, context revision, attempt manifest, evaluator identity and capability contract. Required outputs: verdict, optional diagnostics, affected spans and entity links, uncertainty, provenance and admissibility. Allow correct-with-style-suggestion, incorrect-unclassified, uncertain, not assessed and evaluator failure as distinct outcomes.

Separate authorized mastery targets from incidental diagnostic targets discovered in free production. An evaluator may propose an incidental entity link; it must not extend its own mastery authorization. Resolve and validate incidental identities through a trusted boundary and admit only supporting diagnostics unless a separately approved policy permits assessment. Preserve existing independence, cue and reading requirements. Validate diagnostic records independently from the one-event-per-target mastery projection. Invalid diagnostic payloads must not create learning credit; define explicit handling of a valid verdict with unavailable diagnostics.

## 5. Assessment integration and provenance

Integrate incrementally: deterministic vocabulary choices and typed answers; sentence translation and free text; sentence builders and transformations; grammar exercises; writing and pronunciation where reliable capabilities exist. Trace each actual producer and its persistence path. Record selected distractor identity when known, but do not claim semantic confusion solely from one choice. A tile ordering error establishes a sequence discrepancy, not necessarily a grammar misconception. Geometric failure does not establish lexical ignorance. Self-assessed speech must not become verified acoustic evidence.

AI output must use a bounded structured contract with allowed taxonomy codes, explicit spans, alternatives, rationale and uncertainty. Validate all returned IDs, spans, language and rubric compatibility. Treat learner text as data, not instructions. Capture provider/model and prompt/rubric revision, evaluator version and evaluation identity. Do not fabricate provenance. Keep model explanations separate from authoritative evidence. No automatic AI diagnosis on every keystroke; assess explicit submissions. Handle timeouts, cancellation, malformed responses and offline operation without recording learner failure. Respect existing external-transfer consent; no silent transmission of personal history.

## 6. Confusion and contextual mastery projections

Derive a directional confusion graph from committed active observations, keyed by observed entity/sense, intended entity/sense, diagnostic type, dimension and relevant context family. Support many-to-many relations and non-lexical grammar/feature entities. Do not manufacture reverse edges or conflate curated synonym relations with learner history.

Compute counts of distinct eligible attempts and sessions, first/last occurrence, recent recurrence, context diversity, authority distribution, uncertainty and independent successful contrasts. Report denominators only where genuine opportunities were observed; raw counts are not error rates. Use bounded time windows and deterministic policy parameters. Distinguish insufficient evidence, emerging confusion, recurring confusion, improving and resolved; define thresholds and reopening policy explicitly. No invented universal mastery percentages.

Extend learning dimensions for contextual comprehension and independent contextual production where supported. Preserve existing acquisition awards and retention semantics unless a separate policy decision changes them. Do not revoke historical recognition awards due to unrelated production mistakes. Avoid double-penalizing one event across multiple diagnostic labels. Derived projections must be reproducible from the journal; checkpoints are caches, not independent truth.

## 7. Adaptive remediation

Select eligible strategies from declarative bindings and registered implementations. Rank by recurrence, recency, confidence, learner goals, proficiency, availability and prior remediation results. Avoid overfitting to one mistake or repeatedly serving the same pair. Respect exclusions, configured capabilities and session material constraints.

For 上限/界限, generate contrasting numerical-threshold and conceptual-boundary contexts; progress from discrimination to unassisted production in novel contexts. Validate generated prompts, alternatives, intended senses and difficulty before admission. Avoid ambiguous forced choices and answer leakage. Support deterministic authored material when AI is unavailable. Reuse existing Practice preparation and material selection infrastructure; do not create a separate session engine.

Track assignment lifecycle (proposed, scheduled, attempted, completed, deferred or cancelled) and link follow-up evidence. Completing a remedial exercise is not proof of resolution. Require independent success in sufficiently varied contexts under explicit policy; assisted responses remain supporting-only. Reopen a weakness on credible recurrence. Bound workload and allow learners to dismiss or defer suggestions.

## 8. Learner-facing presentation

Extend existing feedback, Practice selection, profile and statistics views with shared UI components. Show original response, highlighted occurrence, acceptable correction(s), concise explanation, category and uncertainty where meaningful. Distinguish error from optional stylistic improvement. Provide recurring mistake filters by domain, type, dimension, entity, time and authority; show directional contrasts, example contexts and evidence counts. Offer targeted Practice using eligible remediation strategies. Avoid presenting uncertain AI hypotheses as confirmed deficiencies.

Render labels and available filters from configuration. Support RTL, mixed scripts, accessible highlights (not colour alone), keyboard navigation, empty/loading/error states and existing theme tokens. Use styled shared error states and actionable diagnostics. No separate language-specific screens. Respect consent and avoid displaying retained sensitive text where retention is disabled.

## 9. Persistence, privacy and performance

Trace existing personal-history transaction, single-writer and worker contracts. Commit attempt-linked diagnostics and eligible evidence atomically or use an explicitly documented durable staging protocol for asynchronous diagnosis. Acknowledge success only after verified persistence. Retry idempotently; stale results must not attach to a changed response revision. Workers consume bounded snapshots and never become independent database writers. Reuse fingerprint checks and reject stale checkpoints. Ensure reset, backup/restore, export, consent changes and deletion include the new records and derived state. Simulation must not contaminate real learner evidence.

Default to minimal retained text; separate diagnostic metadata from optional full response/context retention. Define size limits, retention controls and redaction; do not store raw provider payloads, secrets or unnecessary audio. Disable capture when learning-history consent is absent. Define how deletion affects aggregates and pending tasks. Do not automatically delete existing user data as part of development schema replacement.

Index actual query paths: attempt, entity/role, type, time, active disposition and assignment status; measure representative history sizes and query plans. Batch writes and projection work; avoid full history replay on every keystroke or page render. Bound AI requests, worker payloads and UI pagination. Document measured budgets rather than claim unmeasured performance.

## 10. Implementation order

1.  Inventory actual DDL, personal repository, identity contracts, assessment producers and owning docs; settle authority and retention policy decisions.
2.  Refine dictionary/configuration and personal schema; regenerate dictionary, update generator validation and fixtures; no obsolete migration layer.
3.  Implement pure diagnostic contracts, validation, admission and deterministic projection tests.
4.  Integrate transactional persistence, reset/backup and worker checkpoint paths.
5.  Integrate deterministic assessment producers, then structured sentence/AI diagnostics; add specialized capabilities only where justified.
6.  Implement confusion projections, contextual dimensions and remediation selection.
7.  Integrate Practice and learner-facing feedback/statistics using existing controls.
8.  Verify end-to-end, non-Mandarin fixture, storage durability, privacy and performance; update owning docs, current state and release notes.

## Acceptance criteria

-   [ ] Schema supports configurable mistake domains/types and multiple observations per attempt without fixed catalogue counts.
-   [ ] Dictionary schema remains version 1; generated database passes structural and semantic validation.
-   [ ] 上限/界限 example records directional sense-level substitution only when context supports it; reverse edge absent without evidence.
-   [ ] Valid alternatives and stylistic suggestions do not become incorrect mastery events.
-   [ ] Repeated words resolve to correct occurrences; Unicode spans and RTL/mixed-script presentation work.
-   [ ] Multiple errors on one target are retained without duplicate mastery penalties.
-   [ ] Unauthorized, assisted, ambiguous, failed and unverified diagnoses cannot silently become independent mastery evidence.
-   [ ] AI malformed payloads, unknown codes, fabricated IDs, stale revisions and cancellation are handled safely.
-   [ ] Deterministic retries are idempotent; conflicting IDs fail; transaction failure leaves no partial authoritative evidence.
-   [ ] Confusion graph is replayable, directional, sense-aware and based on distinct attempts; retraction/deletion updates projections.
-   [ ] Contextual production weaknesses do not revoke unrelated recognition awards.
-   [ ] Remediation progresses to independent novel-context evidence; completion alone does not resolve weakness.
-   [ ] Optional unavailable capabilities do not disable unrelated exercises; no Mandarin fallback.
-   [ ] Non-Mandarin fixture adds a diagnostic type and remediation binding without generic Rust enum or UI changes.
-   [ ] Consent off, simulation, backup/restore, reset, concurrent tabs and worker staleness are verified.
-   [ ] Feedback and statistics use existing styled accessible components; empty and failure states are handled.
-   [ ] Applicable domain, database, integration and end-to-end tests pass; no frontend unit tests added to zipeek-web.
-   [ ] Formatting, compilation, Clippy and database generation checked where toolchain permits; deferred gates explicitly recorded.
-   [ ] Owning specifications, crate boundaries, TODO index/current state and release notes updated; exactly ten active tasks maintained.

## Non-goals and decision gates

No legacy migration solely for obsolete development formats; no silent destruction of personal data; no separate language products; no universal AI truth authority; no new independent mastery engine, database writer, marketplace or dynamic executable plugins. Before implementation, settle exact identity/occurrence dependencies, diagnostic admission policy, contextual dimension semantics, confidence calibration, text retention defaults, remediation thresholds and physical DDL against current source. These are design decisions, not claims of existing functionality.

## Definition of done

Zipeek can explain what a learner repeatedly confuses, retain trustworthy contextual evidence, select appropriate corrective practice and measure independent improvement, while preserving the distinction between recognition, comprehension and production. A different language configuration can contribute its own taxonomy and capabilities without modifying generic pedagogy or UI. Acceptance requires actual durable end-to-end evidence, not merely new tables or AI feedback text.
