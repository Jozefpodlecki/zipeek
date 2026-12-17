# Foundations

Approved product and shared-domain decisions. Each entry links back to the
[index](index.md) and to its owning document. Bodies are the approved requirement
as recorded on the date shown; they do not imply the feature is implemented.

---

## D01 Shared crate

**Status:** Approved 2026-10-26.
**Owner:** [ARCHITECTURE](../../architecture/architecture.md).
**Index row:** [D01](index.md#current-approved-policies).

Use `zipeek-core` for shared domain/query types. The old `zipseek-core`
reference is a typo; implementation and dependency changes remain separate work.

`zipeek-core` must compile on both `wasm32-unknown-unknown` and native targets,
and must not import `web_sys`, `js_sys`, or `wasm_bindgen`. It holds types and
pure logic only; queries take data as arguments, never a database handle. Public
API is versioned by the repository, not semver; breaking changes are acceptable
during development (D10).

Implementation status: Word/WordId, HSK system/levels, all 42 PartOfSpeech values,
practice URL state and the pure deterministic round builder are implemented.
SQL query and playable exercise integration remain future work.

---

## D02 Round generation

**Status:** Approved 2026-10-26; amended by D12 and D13.
**Owner:** [PRODUCT](../../product-ux/product.md), [ROUND_GENERATION](../../games/round-generation.md).
**Index row:** [D02](index.md#current-approved-policies).

Originally random correct four from HSK + PoS; **D13 supersedes unseeded selection
with deterministic ordered slices.** The following remain in force:

- Same-pool reserve candidates.
- Eight-unique-candidate target (four correct pairs + four distinct-label reserves).
- Widen HSK level ±1 within the same system, then drop PoS.
- Bounded resampling; typed insufficient-pool error.
- Four visible cards per side; internal reserves never render.

D12 refines the algorithm ([ROUND_GENERATION](../../games/round-generation.md));
D04's later refinements (membership retries, typed pool failure replacing the
unfiltered escape hatch) also apply.

---

## D03 Practice progression

**Status:** Approved 2026-10-26.
**Owner:** [PRODUCT](../../product-ux/product.md).
**Index row:** [D03](index.md#current-approved-policies).

Offer Endless and Fixed on setup.

- **Endless:** Next round between rounds. No summary, no persisted scores. A
  running streak/tally in the header is allowed.
- **Fixed:** choose N rounds up front (D13 fixes counts to 5/10/20, default 10).
  After round N, show a summary of correct pairs, total mistakes, and time taken,
  with Play again and Back to setup actions.

---

## D04 Random tile

**Status:** Approved 2026-10-26; amended by D12.
**Owner:** [PRODUCT](../../product-ux/product.md), [ROUND_GENERATION](../../games/round-generation.md).
**Index row:** [D04](index.md#current-approved-policies).

Shared generator, random variant and whole-DB seed, seed-anchored HSK/PoS,
ignore remembered filters, always Endless.

D12 refines membership retries/preference and replaces the original unfiltered
escape hatch with a typed pool failure. The seed's attributes become the
effective filter; there is no separate Random-specific round-building
implementation.

---

## D05 Word of the Day

**Status:** Approved 2026-10-26; parameters fixed by D14.
**Owner:** [PRODUCT](../../product-ux/product.md), [DB](../../dictionary-data/schema/db.md),
[TESTING](../../testing-quality/e2e/word-of-the-day.md).
**Index row:** [D05](index.md#current-approved-policies).

Full-pool pick using browser-local `yyyy-mm-dd`, date hash modulo count,
deterministic SQL ordering, neutral empty state, load-failure retry, and
debug-only `wotd` override.

- Select from the full word pool, independently of practice HSK/PoS filters.
- Read the browser's local calendar date using `js_sys::Date`; format as
  `yyyy-mm-dd`. Do not substitute a UTC date.
- Count with `COUNT(*)`; when zero, show "No word available" without modulo or
  offset work.
- Otherwise use D14's 64-bit FNV-1a over the UTF-8 date bytes, reduce modulo the
  count, and pick that offset in a deterministically ordered query.
- Ordering: `ORDER BY simplified, pinyin` (D07). Never `LIMIT 1 OFFSET n` without
  deterministic ordering.
- DB load failure shows the same placeholder plus Retry. An empty successfully
  loaded pool does not require the failure-only retry state.
- Debug override `/?wotd=2026-10-26` forces that local calendar date; release
  builds ignore `wotd` entirely. Invalid overrides silently use the real local
  date. No testing Cargo feature in v1.

D14 fixes FNV-1a exactly and forbids `DefaultHasher` here.

---

## D10 Development lifecycle

**Status:** Approved 2026-10-26.
**Owner:** [agent workflow](../../engineering/agent-workflow.md), [DB](../../dictionary-data/schema/db.md).
**Index row:** [D10](index.md#current-approved-policies).

Breaking changes are acceptable during development; regenerate data/artifacts.
No app/database versioning or backward-compatibility requirement for old
generated outputs. Existing dependency controls still apply.

Narrow exception: D12/D19's explicitly versioned round-seed encoding must
preserve replay-format compatibility. A future v2 format requires a canonical
prefix bump, a URL parameter selecting it, and a documented compatibility path,
all with explicit approval. No v2 format, version-selection parameter, or
compatibility parser exists today.

This does not relax dependency pins, approval requirements, source licensing,
COMPLETED history preservation, or the rule against hand-editing DuckDB files.

---

## D11 HSK abstraction

**Status:** Approved 2026-10-26.
**Owner:** [PRODUCT](../../product-ux/product.md), [DB](../../dictionary-data/schema/db.md),
[ARCHITECTURE](../../architecture/architecture.md).
**Index row:** [D11](index.md#current-approved-policies).

Distinct HSK 2.0 (1-6) and HSK 3.0 (1-6 plus advanced tier 7-9) memberships.
A word may be in both at different levels, or only one.

- HSK 2.0 has levels 1-6.
- HSK 3.0 has levels 1-6 plus a combined advanced tier 7-9.
- Stored as `Hsk3Level::SevenToNine`, mapped to integer 7 in storage and canonical
  URLs. Values 8 and 9 are not separate stored levels.
- A single universal integer level cannot represent independent memberships.
- Do not infer membership or convert a level from one system to the other.

D16 resolves conflicting within-system levels to the lowest value with a warning;
identical repeated tags are deduplicated.
## D47 - Exercise definitions, instances and shared sessions

**Status:** Approved 2026-11-04.
**Owner:** [ARCHITECTURE](../../architecture/architecture.md), [sentence exercises](../../architecture/modules/sentence-exercises.md).

- Separate reusable, versioned `ExerciseDefinition` (description, learner-visible input contract, expected output contract, scoring authority) from an `ExerciseInstance` (a concrete visible exercise with its own ID). Do not require a central `ExerciseKind` enum: definitions are selected by stable IDs, allowing future exercise families without modifying exhaustive enum matches.
- Put reusable session orchestration and exercise contracts in `zipeek-exercises`, a pure native/WASM crate depending only on `zipeek-core`. Existing Matching/MCQ reducers remain responsible for interactions while session transitions are incrementally bridged to the shared domain.
- `zipeek-ai` consumes definition/instance prompts; it does not own exercise definitions or scoring. An AI learner only receives public data; no hidden solution, internal matching word IDs, or pass/fail oracle may be embedded in its input.
- Keep normal E2E deterministic. An autonomous simulated learner is future opt-in work and may only propose answers; the test harness determines correctness.
- No changes to canonical practice seed v1, classification v3 prompt/cache, DuckDB schema or live generator.

## D48 - Visual theme domain and static-first background provider

Approved 2026-11-04: Introduce a separate `zipeek-themes` crate for deterministic
category/topic resolution and image asset provider contracts. Keep its domain
independent of Yew, quiz sessions, dictionary access, image-generation SDKs and
HTTP clients. Initially load the existing generic Chinese-inspired wallpaper
through an asynchronous static provider, without blocking exercises. AI-image
providers, actual category-specific artwork, caching and image retention are
explicit future work, not dependencies of the first implementation. The web
UI owns accessible rendering, fallback and transition behaviour.

## D52 - Strict Hanzi recognition acquisition foundation
Approved in the R333 planning conversation: introduce a pure Rust `zipeek-pedagogy` domain crate, with no new third-party dependencies and no production storage changes in the initial milestone. Historical recognition acquisition for each Hanzi requires ten correct qualifying observations across at least three completed sessions (originally at most four per session; superseded in R818 by one qualifying success per item per session) on each of seven consecutive qualifying local dates, with 24 hours between qualification timestamps. Daily mistakes allowed are 0, 1 or 2 (default 0), fixed for a given assessment date. Exceeding the allowance resets the streak; successful day qualification locks immediately. Historical awards persist while current retention is separate. Learners may explore HSK 1-9 freely; selected HSK target determines the future dragon denominator. Multi-choice evidence needs an independent validated assessment gate before eligibility. The existing R259 full multi-skill proficiency contract is not silently replaced. See [pedagogy](../../dictionary-data/schema/pedagogy.md).

## Local quiz module ownership
The user approved modularizing the large local quiz component and asked whether it should be reconciled with `local_session`. Source review confirms different lifetimes: `local_session` is the full saved-session host; `local_quiz_session` is one Matching/Multiple Choice exercise, mounted by the host registry. Preserve that integration boundary and public imports while separating quiz state, loading, audio, assessment and typed views. No merging of schedulers, persistence or reducers, no dependency changes, and no UI/scoring/storage behavior changes are part of this refactor. See [UI architecture](../../architecture/ui-architecture.md#practice-host-and-quiz-exercise-ownership).
