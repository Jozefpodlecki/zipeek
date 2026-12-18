# Practice catalogue admission and settings

Status: partial R859 source implementation; acceptance pending.

The assessed-image cutover is explicitly approved and coordinated with TODO-11 and the visual representation specification. It remains incomplete: native outcome-changing reassessment has a reproduced DuckDB foreign-key transaction blocker. Retain the existing image path until coordinated current reviewed-assessment admission, exact sense/representation transport, family compatibility and cache identity are implemented and accepted. Do not count existing gloss/POS eligibility as assessed-image implementation.

Type, Character Builder and Word Mosaics use exact population loading, suitability and deduplication before the 128-candidate bound, prior assessed vocabulary counts and seeded ranking; ranked preparation avoids a second random offset. This does not cover all exercise paths or presentation-only exposure.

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

### Scope, decisions and closure

Cache/refill limits beyond the existing 128 bound, exposure persistence semantics and quantitative performance thresholds require documented decisions; do not invent them. Record changed paths, requirement-to-test evidence, actual commands/results and unresolved gates in the root handoff. Existing fixtures are not passing results. Apply the owning execution profile; no task closes until applicable acceptance is demonstrated.
