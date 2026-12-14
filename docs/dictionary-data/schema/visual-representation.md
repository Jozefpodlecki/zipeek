# Sense-level visual representation

**Status: approved design direction; proposed schema and implementation contract.** The physical dictionary schema version is always 1 during development. The tables, interchange fields, query policy and enrichment stage described here are not yet implemented. Do not activate the proposed DDL until the complete compiler, protocol, generator, artifact and runtime contract is ready.

## Purpose and ownership

A visual representation describes how a particular lexical meaning can be depicted. It is canonical, non-personal editorial metadata, not an exercise result or a generated image. It complements the existing [Zipeek Difficulty Framework](../../learning-practice/pedagogy/difficulty-framework.md) (ZDF), whose vocabulary `visual` metric measures the difficulty of associating a meaning with one unambiguous mental image. That metric remains in `difficulty_assessment_values`; it is not copied into the representation table. HSK membership, overall difficulty, lexical identity, learner evidence and exercise eligibility remain distinct.

The authoritative target is a stable `lexical_senses.id` with its owning `lexical_entries.id`, not a spelling, first English gloss, category or model-generated identifier. 花 meaning flower and 花 meaning spend are different targets. The representation must be faithful to the specified sense without requiring a written caption. A scene can represent an action, adjective or relationship; nouns are not automatically visual and verbs are not automatically excluded.

Existing source: `crates/zipeek-db/src/dictionary/schema.sql` contains sense ownership and difficulty tables; `crates/zipeek-data-protocol/proto/dictionary.proto` already carries a `DifficultyDataset`; `crates/zipeek-exercises/src/image_questions/eligibility.rs` still uses noun/gloss and English concept-family heuristics. There is no populated visual representation dataset in this checkpoint. Canonical sense-level visual score coverage on the user's installed dictionary has not been measured.

## Classification vocabulary

| Kind | Meaning | Illustrative subject | Initial assessed policy |
| --- | --- | --- | --- |
| `object` | Concrete object, animal, person or place | A red apple | Candidate |
| `action` | Observable activity or movement | A person swimming in a pool | Candidate |
| `attribute` | Visible property of a subject | A bright red color swatch | Candidate if self-contained |
| `scene` | Event, situation or relationship requiring context | Two people waiting at a bus stop | Candidate if unambiguous |
| `metaphor` | Indirect or symbolic depiction | A balanced scale suggesting justice | Contextual only |
| `none` | No faithful standalone visual representation | No subject | Excluded |

The representation kind is not a part of speech. The subject is concise English semantic content, not a complete image prompt; renderer-specific framing and negative instructions remain in image preparation. A non-`none` subject must describe one intended interpretation, not a list of alternative meanings. No text, logos, lettering or answer hints should be needed for an assessed representation. An editorial rationale records why the subject communicates the meaning, including relevant ambiguities. Classification does not certify the actual pixels returned by an image generator.

`standalone` means the intended meaning can be recognised from the depiction without a linguistic explanation. `contextual` means the depiction may support learning but requires surrounding cues or explanation. `not_representable` corresponds only to `none`. This is a representation property, not a stored `is_eligible` flag. A revised exercise policy can use the same canonical data without rewriting the dictionary.

## Proposed normalized DuckDB schema

Use a separately versioned representation methodology. Its version is independent of ZDF version and of physical dictionary schema version. The compiler pins one active representation methodology and one active ZDF version for the runtime projection. Version history is editorial provenance, not a compatibility reader for obsolete physical formats. IDs below are proposed canonical strings scoped to a methodology; family IDs are stable curated slugs, not generated from English glosses during a query.

The following DDL is a design candidate, not an executable change to `schema.sql`. Insertion, copying and snapshot order must follow foreign-key dependencies. Domain validation adds the semantic and cross-row checks described below.

```sql
CREATE TABLE visual_representation_methodologies (
    methodology_id VARCHAR NOT NULL CHECK (length(trim(methodology_id)) > 0),
    version UINTEGER NOT NULL CHECK (version > 0),
    definition_sha256 VARCHAR NOT NULL CHECK (length(definition_sha256) = 64),
    description VARCHAR NOT NULL CHECK (length(trim(description)) > 0),
    PRIMARY KEY (methodology_id, version)
);

CREATE TABLE visual_families (
    methodology_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    family_id VARCHAR NOT NULL CHECK (length(trim(family_id)) > 0),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    definition VARCHAR NOT NULL CHECK (length(trim(definition)) > 0),
    PRIMARY KEY (methodology_id, version, family_id),
    FOREIGN KEY (methodology_id, version)
        REFERENCES visual_representation_methodologies(methodology_id, version)
);

CREATE TABLE lexical_sense_visual_representations (
    methodology_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    entry_id UINTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    representation_kind VARCHAR NOT NULL CHECK (representation_kind IN
        ('object', 'action', 'attribute', 'scene', 'metaphor', 'none')),
    interpretation VARCHAR NOT NULL CHECK (interpretation IN
        ('standalone', 'contextual', 'not_representable')),
    visual_subject VARCHAR,
    rationale VARCHAR NOT NULL CHECK (length(trim(rationale)) > 0),
    origin VARCHAR NOT NULL CHECK (origin IN ('editorial', 'ai_assisted')),
    model_provider VARCHAR,
    model_name VARCHAR,
    proposal_sha256 VARCHAR CHECK (length(proposal_sha256) = 64),
    input_sha256 VARCHAR NOT NULL CHECK (length(input_sha256) = 64),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    PRIMARY KEY (methodology_id, version, sense_id),
    FOREIGN KEY (methodology_id, version)
        REFERENCES visual_representation_methodologies(methodology_id, version),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id),
    CHECK ((representation_kind = 'none' AND interpretation = 'not_representable'
            AND visual_subject IS NULL)
        OR (representation_kind <> 'none' AND interpretation IN ('standalone', 'contextual')
            AND visual_subject IS NOT NULL AND length(trim(visual_subject)) > 0)),
    CHECK (representation_kind <> 'metaphor' OR interpretation = 'contextual'),
    CHECK ((origin = 'editorial' AND model_provider IS NULL AND model_name IS NULL
            AND proposal_sha256 IS NULL)
        OR (origin = 'ai_assisted' AND model_provider IS NOT NULL AND model_name IS NOT NULL
            AND length(trim(model_provider)) > 0 AND length(trim(model_name)) > 0
            AND proposal_sha256 IS NOT NULL))
);

CREATE TABLE visual_family_members (
    methodology_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    family_id VARCHAR NOT NULL,
    PRIMARY KEY (methodology_id, version, sense_id, family_id),
    FOREIGN KEY (methodology_id, version, sense_id)
        REFERENCES lexical_sense_visual_representations(methodology_id, version, sense_id),
    FOREIGN KEY (methodology_id, version, family_id)
        REFERENCES visual_families(methodology_id, version, family_id)
);

CREATE INDEX idx_visual_representation_selection
    ON lexical_sense_visual_representations(methodology_id, version, review_status,
        interpretation, entry_id);
CREATE INDEX idx_visual_family_lookup
    ON visual_family_members(methodology_id, version, family_id);
```

A family describes a specifically confusable visual concept, not an entire broad lexical category such as animals or food. Multiple memberships permit overlapping confusion risks. Dog and puppy may share one family; dog and cat need not share it merely because both are animals. Family definitions must be reviewed and reused rather than invented ad hoc by each generation response. Identical or near-equivalent depictions must never be separate alternatives solely because their glosses differ. Existing lexical synonym and sense relations also inform compatibility. At least one reviewed family is required for standalone representations; contextual and nonrepresentable records may have no membership, and `none` must have none. Cross-row constraints are validated by the compiler and generator. Family sharing conservatively prohibits pairing for the initial policy; no claim that absence of a shared family guarantees distinguishability.

## Missing, pending and reviewed states

| State | Meaning | Runtime consequence |
| --- | --- | --- |
| No representation row | Not classified | Unknown, not an explicit negative |
| Pending record | Proposed or awaiting review | Not eligible for assessment |
| Reviewed `none` | Explicit editorial finding | No visual subject |
| Reviewed contextual | Faithful with surrounding cues | Discover or optional illustration |
| Reviewed standalone | Suitable representation candidate | Still requires score, format and compatibility checks |
| Missing sense-level ZDF score | Visual difficulty unknown | Not eligible under initial strict policy |

A pending record is a persisted editorial/enrichment checkpoint, not a completed classification. The production projection must never treat pending metadata as reviewed. Whether pending records are included for diagnostics or omitted from the packaged projection must follow existing dictionary publication rules; in either case the strict query must explicitly require reviewed metadata. Do not treat lack of a row as `none`, score zero or score ten. An entry-level ZDF score cannot be substituted for a missing sense-level visual score. A reviewed `none` does not manufacture a ZDF score.

`input_sha256` binds the proposal to a canonical serialization of the sense's meaning-bearing fields and pinned methodology definition, including relevant lexical/semantic links, not transient batch order or learner data. Domain validation checks digest encoding and recalculates the fingerprint. A meaning change or methodology revision invalidates the old classification for current publication until reassessed. Changing an unrelated presentation field must not unnecessarily invalidate the classification. Define and test the exact canonical fingerprint serialization before implementation.

## Canonical compiler and interchange contract

Proposed authored sources in `crates/zipeek-data-compiler/data/visual/`: `methodology.json` (version, classification definitions, validation limits and fingerprint rules), `families.jsonl` (curated family registry), `representations.jsonl` (one record per sense and methodology version, including family IDs). These are new planned source paths, not existing files. The JSONL and wire contracts must use typed enums, strict field validation, explicit IDs, explicit review status, provenance and deterministic order. Do not introduce a second lexical identity ledger. AI must receive known entry/sense identifiers and meaning context; it must not allocate IDs or assign unsupported family IDs.

Example record shape (IDs and hashes are illustrative placeholders, not valid corpus data):

```json
{
  "methodology_id": "zipeek-visual-representation",
  "version": 1,
  "entry_id": 123,
  "sense_id": 456,
  "representation_kind": "action",
  "interpretation": "standalone",
  "visual_subject": "a person swimming in a pool",
  "family_ids": ["swimming"],
  "rationale": "The swimming action is observable without written explanation.",
  "origin": "editorial",
  "input_sha256": "<canonical 64-character SHA-256>",
  "review_status": "reviewed"
}
```

Extend the existing `Dictionary` envelope in `dictionary.proto` with one typed visual dataset at a newly allocated field number after inspecting all current fields and reserved tags. Add matching Rust domain/wire types, explicit enum decoding, deterministic encoding and validation to `zipeek-data-protocol`. Do not publish a partial wire change. Validate duplicates, invalid identifiers, sense ownership, retired targets, unknown family IDs, empty subjects, noncanonical strings, invalid provenance, stale fingerprints and invalid kind/interpretation combinations. Bound strings and record sizes using the existing compiler input limits and a documented subject budget; avoid arbitrary unbounded model output. Normalize whitespace deterministically without collapsing distinct meanings.

Extend the existing data compiler's independent enrichment workflow with a visual stage. Reuse structured response validation, typed AI failure handling, pending reasons, bounded repair, independent circuit breaker, input-bound checkpoints and deterministic ordered publication. Lexical acceptance must not depend on successful visual enrichment. A failed or interrupted request remains pending; it is not proof of nonrepresentability. Do not duplicate the `visual` ZDF rubric or silently assign a score from the representation kind. The existing difficulty enrichment remains responsible for metric assessment. Calibrate both against representative nouns, actions, attributes, idioms, polysemy, close distractors and abstract meanings; require review before assessed use. Do not report model classifications as objective fact.

## Query and exercise policy

For the initial policy, a sense is an assessed-image candidate only if its current representation is reviewed, standalone, one of object/action/attribute/scene, and its current reviewed sense-specific ZDF `visual` score is 1–3. Scores 4–5 are candidates for later calibrated conditional formats, not automatically accepted today. Scores 6–10 do not meet the initial strict policy. This threshold is an initial implementation decision for evaluation, not a new difficulty rubric or a psychometrically validated cutoff. Overall ZDF score may remain unknown if other metrics are missing; do not require a complete overall score when the reviewed individual visual metric is known. Discover is not bound by this threshold and can use reviewed contextual subjects, including abstract concepts; unknown representation metadata must not disable its existing contextual learning aids.

The database query applies source membership, HSK filters, global exclusions and other vocabulary constraints before eligibility, then joins the exact sense to both reviewed classification and reviewed metric. Apply candidate limits only to the resulting eligible rows. Bind pinned methodology and ZDF versions explicitly. The following illustrates the join shape; `selected_entries` is the existing filter projection to be adapted, not an existing table or literal runtime SQL.

```sql
WITH eligible_senses AS (
    SELECT s.entry_id, s.id AS sense_id, r.visual_subject, v.score
    FROM selected_entries e
    JOIN lexical_senses s ON s.entry_id = e.entry_id
    JOIN lexical_sense_visual_representations r
        ON r.entry_id = s.entry_id AND r.sense_id = s.id
    JOIN difficulty_assessments a
        ON a.entry_id = s.entry_id AND a.sense_id = s.id
    JOIN difficulty_assessment_values v
        ON v.framework_id = a.framework_id AND v.version = a.version
        AND v.entity_type = a.entity_type AND v.target_key = a.target_key
    WHERE r.methodology_id = $visual_methodology
        AND r.version = $visual_version AND r.review_status = 'reviewed'
        AND r.interpretation = 'standalone'
        AND r.representation_kind IN ('object', 'action', 'attribute', 'scene')
        AND a.framework_id = $difficulty_framework AND a.version = $difficulty_version
        AND a.entity_type = 'vocabulary' AND a.review_status = 'reviewed'
        AND v.metric_id = 'visual' AND v.score BETWEEN 1 AND 3
)
SELECT * FROM eligible_senses;
```

The final query must use existing deterministic ranking/pagination contracts and bind actual repository parameters. It must not limit the unfiltered dictionary first. Preserve entry-based visitation, learning priority, HSK and Word Set identity; choose at most one sense per entry per answer grid, prevent duplicate visible answer labels, and avoid weighting polysemous entries merely because they have more eligible senses. Carry the selected sense through question, gloss, audio/reading choice and image request; never fall back to the first gloss of an unrelated sense. Apply format-specific compatibility in `zipeek-exercises`, including family intersection, lexical equivalence and visible-label ambiguity. Use bounded deterministic search over further eligible candidates when a first page cannot form a grid. Do not declare exhaustion just because a single bounded page fails. If the pool has truly been exhausted, report it; if a search budget was reached, distinguish that from confirmed exhaustion. Do not silently broaden source filters, reduce the configured answer count or substitute text for essential image answers.

Expose distinct counts: selected-source entries, entries with reviewed representation, entries with unknown/pending/stale data, reviewed eligible entries and compatible candidates for the current grid. Avoid summing overlapping exclusion categories as if they were disjoint. Identify source as HSK/dictionary filters or actual Word Set membership; no implicit Word Set. Only selected subjects proceed to image cache lookup or model inference. Preparation diagnostics include chosen entry/sense, subject, stage, requested answer count and typed service failure; no private learning history or credentials in provider requests. Keep grading and learning evidence contracts unchanged.

## Cache identity and presentation

Image identity must bind stable entry and sense, canonical representation subject, representation methodology/version and image prompt template/version, plus the existing provider/model and generation parameter identity where available. Use the existing cache digest mechanism rather than introducing another store. Changing subject or model invalidates reuse; matching Hanzi alone is insufficient. Keep contextual Discover and assessed illustration purposes distinct when their prompts differ. Do not delete existing images incidentally; use the current bounded cache maintenance policy. Generated pixels remain optional for Discover and essential where the assessed modality requires them. Actual image quality and pairwise distinguishability still require validation; a reviewed metadata row is not proof of image correctness.

Dictionary details may show visual difficulty and representation kind as compact, optional sense metadata, with rationale and provenance available on demand. Unknown scores remain unknown. Do not display an entry-wide eligibility badge that hides sense distinctions or implies every exercise accepts the entry.

## Implementation ownership and acceptance

| Layer | Required change |
| --- | --- |
| `zipeek-data-protocol` | Typed canonical representation dataset, wire mapping and validation |
| `zipeek-data-compiler` | Pinned methodology, family registry, strict JSONL and independent enrichment |
| `zipeek-db-gen` | Insert normalized tables, validate references, include all tables in artifacts and logical snapshots |
| `zipeek-db` | Advance physical schema once coordinated; required table/column checks, native/WASM query projection and count contract |
| `zipeek-exercises` | Portable sense-aware compatibility and deterministic candidate planning |
| `zipeek-application`, `zipeek-services` | Source-aware selection orchestration, typed preparation outcomes and existing image cache integration |
| `zipeek-web` | Concise preparation progress and dictionary sense presentation, no independent classification logic |

Implement in order: canonical methodology and protocol; compiler validation and enrichment; sample reviewed data and coverage audit; database publication and query contracts; assessed exercise cutover and cache identity; UI and diagnostics. Until the classified corpus is available, do not remove the currently functioning heuristic path as an isolated code change or silently treat all unknown senses as eligible. Cut over to one current policy with regenerated assets; no legacy schema reader or migration. A standalone improvement to the existing bounded candidate retrieval remains possible before the full schema cutover, without introducing a permanent duplicate classifier.

Acceptance includes round-trip JSONL/Protobuf, invalid enum and identity rejection, deterministic artifact snapshots and copy order, native/WASM query parity, correct sense joins, missing/pending/stale exclusion, reviewed individual score with incomplete overall ZDF, HSK/Word Set isolation, exclusions, multiple senses without duplicate entry weighting, confusable distractors, candidate-limit-after-filter regression, deterministic seeded rounds, cache identity changes, coverage reporting and contextual Discover regression. Use actual corpus coverage to decide rollout readiness; no fabricated classifications or counts. Verify current schema rejection/installation and personal storage isolation. Follow [regeneration](regeneration.md) and [data compiler](../../architecture/modules/data-compiler.md) for the existing workflow. The eventual physical change requires regenerated dictionary artifacts and the applicable `db-full` workflow, not a personal database migration. This documentation-only checkpoint requires no rebuild.
