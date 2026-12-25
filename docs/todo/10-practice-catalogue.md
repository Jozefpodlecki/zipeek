# Practice catalogue admission and settings

Status: partial R859 source implementation; acceptance pending.

The assessed-image cutover is explicitly approved and coordinated with TODO-11 and the visual representation specification. It remains incomplete: native outcome-changing reassessment has a reproduced DuckDB foreign-key transaction blocker. Retain the existing image path until coordinated current reviewed-assessment admission, exact sense/representation transport, family compatibility and cache identity are implemented and accepted. Do not count existing gloss/POS eligibility as assessed-image implementation.

Type, Character Builder and Word Mosaics use exact population loading, suitability and deduplication before the 128-candidate bound, prior assessed vocabulary counts and seeded ranking; ranked preparation avoids a second random offset. This does not cover all exercise paths or presentation-only exposure.

R889 partial WIP: vocabulary-generated Sentence Builder. Added selectable generated source, vocabulary planning, conditional AI admission, generated challenge persistence and local rendering using the existing validated Translation sentence generator. Built-in and saved paths remain. Dictionary reference catalogue adds a vocabulary preparation and AI service row; regenerate/install dictionary before use. No DDL or dependency changes. Grammar-only/combined generation, unified source selector and lexical/grammar evidence remain outstanding. No Rust compilation, live AI, browser, dictionary generation, Docs generation or native unpack acceptance performed.

Configuration resolution and saved configuration validation now reject disabled definitions and mismatched catalogue code, implementation, version or core/plugin ownership. Matching and Multiple Choice typed configurations reject duplicate formats. Cache/refill defaults are now approved; complete exposure ownership, source-selector unification and runtime admission/performance acceptance remain open.

## Dependencies

Sentence Bank material contracts settled; inspect P18/P19

## Source entry points

Paths below are relative to `crates/` unless prefixed with `docs/`. Inspect actual consumers and tests before editing.

`zipeek-services/src/practice/`, `zipeek-web/src/practice/components/setup/`, catalogue definitions and presentation roadmap.

## Implementation

Complete session-scoped candidate caching, bounded database refill, presentation-time and cross-session exposure tracking, other exercise paths, exact live admission and performance verification. Align catalogue-driven settings with typed bindings. Preserve dependent Matching/Type/Multiple Choice transitions until declarative equivalents are proven. Audit aliases and presentation metadata; reuse shared UI.

## Acceptance criteria

Invalid material/modality cannot launch; valid configurations survive setup and launch; dependent options update coherently; browser E2E and no frontend unit tests in zipeek-web.

Follow the approved scope, execution profile and data safety rules. Record deferred checks without claiming acceptance.

## Detailed remaining-work contract

**Objective:** Complete exact catalogue admission and bounded, deterministic session selection.

### Owning specifications

- [linguistic-architecture-roadmap.md](../project-management/linguistic-architecture-roadmap.md)
- [practice-session-builder.md](../learning-practice/practice/practice-session-builder.md)
- [settings-workspace.md](../learning-practice/practice/settings-workspace.md)
- [practice-exercise-matrix.md](../testing-quality/e2e/practice-exercise-matrix.md)

### Verified source entry paths

- `crates/zipeek-services/src/practice/selection.rs`
- `crates/zipeek-exercises/src/vocabulary_round/preparation.rs`
- `crates/zipeek-web/src/practice/session_ui/vocabulary_exercises/round.rs`

### Implementation sequence and requirements

1. Inventory each exercise path and catalogue binding across setup, launch, resume, replay and simulation; identify structural versus live admission and remaining specialized controls.
2. Preserve exact source composition (explicit words, filters, union, filtered collection), suitability and deduplication before the existing 128 candidate bound for ranked vocabulary paths.
3. Specify cache owner, identity, lifetime, invalidation and asynchronous fencing using existing session/service boundaries; specify bounded refill, exclusion of already selected identities and deterministic seed behavior before coding.
4. Distinguish presented, skipped and assessed targets; specify the presentation event and cross-session evidence ownership before changing persistence. Do not count preparation as exposure.
5. Measure query count, candidate volume, memory and latency for representative small, large and rare eligible populations; compare against R859 behavior and report actual results.

### Acceptance test matrix

- [ ] Same seed and inputs reproduce ranking.
- [ ] rare eligible candidate not lost by prefilter limit.
- [ ] union deduplication.
- [ ] exhausted pool.
- [ ] changed configuration invalidates cache.
- [ ] stale refill ignored.
- [ ] presentation versus skip/assessment.
- [ ] unavailable plugin or material blocks launch.
- [ ] saved profile and resume.
- [ ] dependent controls.

- [ ] Write Hanzi single-character completion, deterministic resume and distinct consecutive words within a stable configuration pool; standalone Studio unchanged.

### Scope, decisions and closure

Cache/refill limits beyond the existing 128 bound, exposure persistence semantics and quantitative performance thresholds require documented decisions; do not invent them. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.

## Approved shared sentence material extension

- [ ] Unify sentence material selection for Sentence Builder and Translation; support vocabulary, grammar and combined generation, retaining supported offline sources. Coordinate planner, AI validation, generated challenge persistence, resume, evidence and mixed-session admission. Preserve Translation directions and Builder local grading.
- [ ] Verify material UI without redundant implementation captions; R888 removes the sentence generation and vocabulary deduplication captions and Builder source descriptions. Keep actionable validation and existing selection limits.

R890 pronunciation assistance source WIP: verify Multiple Choice configuration save/replay, prompt and option rendering, no answer disclosure, manual playback without selection, autoplay, cancellation and optional service failure. Verify unaided recognition and recall-review defaults; verify Matching Hanzi/meaning pronunciation and no Pinyin/listening answer leakage. Native/WASM and browser gates remain open.

R901 Pronunciation WIP: verify regenerated catalogue contract v3, fixed/endless host admission, local TTS readiness without fallback, selected-vocabulary seeded cycle and recording disposal. Verify automatic local STT check, mismatched/failed checks, preference-controlled continuation, permission recovery and compact theme-aware controls. Generic Catalogue presets UI removed; ensure catalogue defaults and saved Practice configurations still work. AI sentence/character-specific prompt modes and calibrated multilingual assessment remain separate outstanding work.


## Approved work package: adaptive material selection and pedagogical reinforcement

Status: approved design and implementation backlog (R920); not implemented or accepted. Coordinate with the existing catalogue, caching, exposure and refill work above and TODO-07 overview presentation. This section owns the implementation task; consolidate the final normative policy into the owning Practice vocabulary-selection specification and a shared pedagogy material-selection article, indexed in Docs.

### Objective and development constraints

Replace exposure-only ranking with a shared deterministic policy that reacts to actual performance. Avoid unnecessary repetition of successful material, not all repetition. Incorrect, confused, assisted and revision-due material may deliberately recur. A failed Matching exercise must cause some eligible failed material to appear in the next eligible Matching exercise, including when preparation lookahead is enabled. Apply the policy across exercise families where evidence and modality permit; do not build a Matching-only workaround.

Active development: zero backward compatibility. Replace obsolete algorithms, domain models, persistence schemas, session encodings and seed formats when justified; no legacy readers, migrations, dual writers or compatibility shims solely for old formats. Dictionary regeneration is approved; physical dictionary schema version remains 1. Keep independent personal storage/interchange contracts independent. Document affected stores, reset/regeneration commands and consequences before implementation; dictionary regeneration does not itself authorize deletion of personal learning data. No dependency changes without approval. Preserve deterministic current-format behavior, validation, licensing and private-data boundaries.

### Audit and ownership

- Inventory candidate sources, ranking, selection, generation, presentation, assessment and persistence for every catalogue family, including games, generated sentences, simulation, resume and replay. Record family-specific exceptions and unsupported evidence explicitly.
- Inspect `zipeek-services/src/practice/selection.rs`, `zipeek-exercises/src/vocabulary_round/{sampling,selection,preparation}.rs`, `zipeek-web/src/practice/session_ui/vocabulary_exercises/round.rs`, `zipeek-exercises/src/word_mosaics/state.rs`, and `zipeek-application/src/practice/session/transitions.rs`. Current ranked vocabulary paths count assessed exposures, not success quality; the 128 limit is after suitability/distinctness. Matching attributes a wrong connection to both involved pairs; transitions queue generation with argument 3.
- Inspect pedagogy evidence, recognition, diagnostics, persistence and crate manifests before settling interfaces. Pedagogy owns portable learning priority and evidence interpretation; Exercises owns suitability, distinctness and deterministic construction; Application owns session lifecycle, selection orchestration and pending reinforcement; Services owns retrieval; Web owns presentation only. Prefer a cohesive `material_selection` domain module in Pedagogy if dependency direction permits; do not introduce cycles or browser/SQL dependencies into portable policy.
- Reconcile [round generation](../games/round-generation.md), [vocabulary selection](../learning-practice/practice/vocabulary-selection.md), [practice outcomes](../learning-practice/practice/practice-outcomes.md), [AI Tutor learning policy](../learning-practice/ai-tutor/learning-policy.md) and declarative pedagogical diagnostics. Remove contradictory unconditional non-repetition language wherever it governs the new policy. Distinguish within-round uniqueness, cross-round intentional reinforcement and delayed revision.

### Evidence contract

Define typed target identity, exercise family/modality, assessed skill, outcome, independent versus assisted success, attempts, mistakes, confusion counterpart, session/step identity and evidence ordering. Use canonical identities and exact sense/representation where applicable; do not merge homographs or transfer evidence across unrelated skills. Separate prepared, presented, skipped, unavailable and assessed states. Preparation is not exposure; skipping is not failure; timestamps alone do not prove presentation. Deduplicate assessment application by stable current-format event identity.

Matching wrong edges are confusion evidence for both endpoints, not proof of two independent knowledge failures. A later correct connection after errors remains a reinforcement candidate. First-attempt unassisted success is positive evidence only for the assessed skill, not automatic mastery. Preserve raw observations separately from derived pedagogical interpretations. Aggregate only under the existing recognition/provenance rules; avoid double-counting when session and persisted evidence overlap. Immediate reinforcement works with recording disabled, missing history or unavailable long-term data; do not silently persist personal evidence when recording is disabled.

### Deterministic selection algorithm

1. Resolve exact configured source composition and filters, eligibility, exclusions, language, modality, sense/representation, and family suitability. Deduplicate before candidate limits. Never broaden user selection to satisfy reinforcement.
2. Build a session-local pending reinforcement set from committed item-level assessments; combine with available long-term revision/weakness evidence and presentation/assessment history. Track last presentation, last assessment, unresolved confusion, reinforcement attempts and independent recovery. A skipped/unavailable round does not create failure or clear pending evidence.
3. Partition eligible targets into immediate reinforcement, due revision, unseen and ordinary fallback. Assign overlapping targets to one highest-priority category; preserve pending targets not chosen. Prioritize recent unresolved failures, then age/waiting time and severity within reinforcement, using deterministic seeded rank and canonical identity as final tie-breakers. Document exact ordering and tie behavior in the owning specification before coding.
4. Initial tunable composition for multi-item exercises: 50% immediate reinforcement, 25% unseen, 25% due revision. For four pairs this is 2/1/1. Redistribute unavailable categories to other eligible categories, then ordinary fallback. For widths >=2 with eligible alternatives, reserve at least one reinforcement slot when pending and at least one non-immediate slot when available; define deterministic rounding and rotation for small widths. For width 1, use bounded alternating priority so pending failure is served without indefinitely excluding other material. These are engineering starting defaults, not empirically validated learning ratios.
5. Select without duplicate identities or ambiguous pair representations within a round. Keep successful recent targets out of immediate reinforcement unless later evidence warrants it; allow reuse for due revision or exhausted pools. Bound consecutive reinforcement and use waiting-age fairness so neither new material nor unresolved targets starve. Define explicit finite retry/cooldown limits and test them; cooldown delays, not deletes, unresolved evidence. Do not fabricate candidates when the pool is insufficient: return typed insufficiency with actionable context.
6. Construct and shuffle using the approved deterministic seed/hash contracts. Identical current-format configuration, evidence snapshot, candidate population and seed produce identical selection; stable ordering must not depend on database return order, hash iteration or asynchronous completion. Keep selection randomness distinct from presentation decisions in the documented draw sequence.
7. On assessment, update pending evidence atomically with session transition; clear or downgrade immediate reinforcement only on qualifying independent success under the skill policy. Keep remaining weak targets eligible for later revision. Fixed sessions must not silently grow beyond configured length; endless sessions continue with bounded state. Carry long-term revision needs forward only when permitted by recording policy.

### Preparation, caching and resume

Separate planned exercise type from committed material. Lookahead may prefetch candidates and expensive reusable assets, but unpresented material must be selected/revalidated against the latest committed evidence before presentation. Fence asynchronous work by session, step, configuration and evidence revision; reject stale results. Do not mutate already presented material. Define atomic commit and idempotent retry semantics; resume reproduces committed rounds and pending reinforcement from current-format state. Replay must use its documented evidence snapshot or explicitly be a fresh practice run, not silently mix both. Audit fixed/endless planning and simulation against the same policy.

Integrate with existing TODO-10 cache/refill work: cache candidate eligibility separately from evidence-sensitive rank; invalidate on relevant source/configuration/evidence changes; ensure rare eligible reinforcement is not lost behind the 128 bound. Use bounded refill and measure database reads, candidate volume, peak memory, preparation latency and stale-result rate. Do not claim bounded database work merely because final candidates are truncated.

### Implementation order and deliverables

1. Audit source and document current family/evidence matrix, contradictory contracts, dependency direction and reset impacts.
2. Write shared normative policy and typed evidence/selection interfaces; update existing owning articles and Docs index. Specify quotas, rounding, fairness, cooldown, success qualification and deterministic seed behavior precisely.
3. Implement portable ranking and evidence lifecycle with focused unit/property tests in owning crates. Replace obsolete exposure-only ranking rather than maintain parallel legacy behavior.
4. Integrate Matching first as the reference scenario, then Type, Character Builder and other eligible families; document deliberate exceptions and cross-family skill mapping. Integrate application lookahead, cache/refill, resume and simulator.
5. Update pedagogical persistence if needed, regenerate/install dictionary if structural changes require it, validate actual schema and document reset commands. No hand editing generated assets.
6. Run applicable native/WASM, domain, integration and browser E2E checks at root and /zipeek/; regenerate/validate Docs, record measured performance and actual acceptance in root handoff. No frontend unit tests in zipeek-web.

### Acceptance matrix

- [ ] Four Matching pairs all produce errors; next eligible Matching round includes failed/confused targets (two under the initial four-pair default when alternatives exist); unselected failures remain pending.
- [ ] One failed pair among successful pairs is prioritized; recent successful pairs are not unnecessarily repeated.
- [ ] Wrong edge records both endpoints as confusion, not two proven independent failures; assisted and recovered success remain distinct.
- [ ] Independent recovery reduces immediate priority without asserting mastery; repeated failure respects cooldown and fairness.
- [ ] All-success, all-failure, mixed, cold-start, no-history and recording-disabled scenarios; no unauthorized persistence.
- [ ] Width one, odd widths, insufficient pool, exhausted pool, no unseen material, no due revision, no reinforcement, overlapping categories and rare eligible failed targets.
- [ ] Explicit selection, filters, union, exclusions, sense/representation, modality and within-round uniqueness are preserved.
- [ ] Same inputs/seed reproduce selection; high seed bits and changed evidence affect ranking appropriately; shuffled input order and asynchronous completion do not change results.
- [ ] Prepared but never presented material is not exposure; skipped/unavailable rounds neither create failure nor clear pending items; duplicate outcome events are idempotent.
- [ ] Lookahead prepared before failure cannot bypass reinforcement; stale requests rejected; presented material remains stable.
- [ ] Fixed session length, endless bounded state, resume, replay and simulation obey documented current-format semantics.
- [ ] Cross-family transfer only for compatible assessed skills; unsupported families have explicit policy and tests.
- [ ] Long-running deterministic simulation demonstrates bounded repetition and no starvation under the documented limits.
- [ ] Query/memory/latency measurements compare against baseline; actual dictionary/schema and reset workflow verified if changed.
- [ ] Owning specs, Docs index, generated Docs, native/WASM and applicable E2E acceptance complete; no legacy compatibility machinery introduced solely for obsolete formats.

## R921 implementation checkpoint and remaining gates

The user approved initial tunable defaults: 128 eligible cached candidates per session/configuration, refill size 64, independent retrieval of pending reinforcement targets, and one eligible cooldown round after two consecutive reinforcement presentations unless alternatives are insufficient. Cross-session ranking uses existing assessments and adds no presentation persistence or personal-data reset. [Shared policy](learning-practice/practice/material-selection.md) owns these decisions.

Pedagogy now owns deterministic item/capability priorities, 50/25/25 allocation with rotating residuals, width-one alternation, alternate-category reservation, cooldown/fallback and idempotent assessment ingestion. Application reconstructs current-session priorities from assessed steps and fences changed committed evidence during preparation. Exercises applies priorities after suitability/distinctness to nonvisual Matching/MCQ and Type/Character Builder/Word Mosaics construction. Both implicated Matching endpoints remain reinforcement candidates after recovery; they are ambiguous evidence, not two proven independent failures.

Services now retrieves latest candidate assessments in bounded batches from existing personal learning observations, validates the returned evidence, and keeps historical assessments from overwriting current-session evidence. Vocabulary candidate retrieval uses seeded pages and a reusable per-session/configuration cache. Pending targets are fetched separately in source-constrained batches; source unions retain their explicit-versus-filtered distinction. No whole-population vocabulary read is used by the three ranked vocabulary exercises.

Still required before closing: independent actual-presentation/exposure tracking for skips and unassessed rounds; typed confusion-edge provenance and complete family/modality/representation scope; candidate-cache support for all exercise families; long-session fairness/resume/replay/simulator coverage; measured query/volume/memory/latency comparison, including low-suitability populations and pending-target volume; unified sentence source selection and grammar/combined generation; coordinated assessed-image cutover with TODO-11. The vocabulary cache currently pages raw eligible dictionary rows and continues filtering/deduplication until the candidate bound or exhaustion; the 64-row retrieval bound does not prove 64 suitable results or bounded total scanning. Current-session presentation reconstruction uses assessed rounds only and must not be described as complete exposure history.
