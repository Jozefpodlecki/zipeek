# Sense-level visual representation

**Status: R845-C WIP — normalized physical visual storage, generator, native/WASM reads and native transactional proposal admission implemented in source.** Physical dictionary schema remains 1. Regeneration and compilation/runtime acceptance are required. Native visual scheduling, exercise policy and measured corpus coverage remain outstanding.

## Purpose and ownership

Visual assessment answers whether an exact lexical meaning can be depicted faithfully. A representation is a reusable semantic visual subject; an assessment membership establishes whether that subject is appropriate for one particular sense. A visual family describes visual confusability. Generated assets and exercise eligibility are separate runtime concerns.

These are canonical, non-personal editorial data. The [Zipeek Difficulty Framework](../../learning-practice/pedagogy/difficulty-framework.md) (ZDF) independently measures vocabulary visual memorability difficulty. The `visual` metric remains in `difficulty_assessment_values`, not in the visual representation schema. HSK membership, overall difficulty, lexical identity and learner evidence remain distinct.

The assessment target is the exact stable `lexical_senses.id` and its owning `lexical_entries.id`. 花 meaning flower and 花 meaning spend are different targets. One meaning may have several valid depictions; two compatible meanings may independently link to the same depiction. A noun is not automatically visual and a verb is not automatically excluded.

## Classification and assessment vocabulary

| Representation kind | Meaning | Illustrative subject |
| --- | --- | --- |
| `object` | Concrete object, animal, person or place | A red apple |
| `action` | Observable activity or movement | A person swimming in a pool |
| `attribute` | Visible property of a subject | A bright red color swatch |
| `scene` | Event, situation or relationship | Two people waiting at a bus stop |
| `metaphor` | Indirect or symbolic depiction | A balanced scale suggesting justice |

`standalone` means that the intended meaning can be recognized from a depiction without linguistic explanation; `contextual` requires surrounding cues. Interpretation belongs to the sense/representation association, not the reusable depiction. Metaphors are contextual only. Standalone links require at least one applicable visual family. A contextual link may have none. The subject is concise English semantic content, not a renderer prompt, and must not require written captions, labels, lettering, logos or answer hints.

Assessment outcomes are `representable` (one or more valid depiction links) or `not_representable` (zero links and a rationale). A missing assessment or unresolved inference is unknown, not an explicit negative. There is no `none` representation. A model must not generate a placeholder depiction for an unrepresentable meaning or invent more alternatives to fill a quota.

For example, the sense of 经济 meaning economy can link to scenes of production and commerce, while 金融 can link to banking and financial transactions. These are contextual alternatives, not automatically suitable image-only assessment answers. 苹果 may link to a whole apple and a sliced apple. These examples are illustrative, not seeded corpus data.

## Canonical relational schema

The canonical model is normalized around two many-to-many relationships: assessments to representations and representations to families. A sense can have one current assessment per pinned methodology/version. The methodology is separately versioned from ZDF and the physical schema. R845-C implements version 3 of the visual methodology and input contract, including canonical pronunciation normalization; dictionary interchange remains version 2. Current development does not require old-format readers or migrations.

| Table | Primary identity and important fields |
| --- | --- |
| `visual_methodologies` | `(methodology_id, version)`; definition SHA-256, description, fingerprint contract, bounded proposal limits |
| `visual_representation_kinds` | Numeric ID and unique code: object/action/attribute/scene/metaphor |
| `visual_methodology_kinds` | `(methodology_id, version, kind_id)`; versioned classification description; FKs to methodology and kind registry |
| `visual_interpretation_types` | Numeric ID and unique code: standalone/contextual |
| `visual_assessment_outcomes` | Numeric ID and unique code: representable/not_representable |
| `visual_assessments` | `(methodology_id, version, sense_id)`; owning entry ID, outcome FK, rationale, input SHA-256, derived input currency, provenance and review status |
| `visual_representations` | `representation_id` (canonical SHA-256); kind FK, subject, provenance and review status |
| `visual_assessment_representations` | `(methodology_id, version, sense_id, representation_id)`; interpretation FK, sense-specific rationale, rank, independent review status; unique rank within an assessment |
| `visual_families` | `family_id` (canonical SHA-256); label, unique normalized label, definition, provenance and review status |
| `visual_family_aliases` | Unique normalized alias; family FK and alias text |
| `visual_family_members` | `(representation_id, family_id)`; FKs to shared representation and family |

The assessment has a composite foreign key `(entry_id, sense_id)` to `lexical_senses(entry_id, id)`. Its junction references the exact assessment and shared representation. Family membership never references a sense directly. Numeric reference IDs stay private to the database; typed domain enums and stable content identities cross the protocol boundary. Insert/copy methodology and reference registries before assessments, shared subjects and families before their junctions. Include every table in canonical artifact snapshots and native/WASM structural verification. Use small structural constraints, foreign keys and unique indexes; shared domain validation owns cross-row outcome/link counts, rank continuity, provenance, aliases and semantic applicability. Do not rebuild domain identifiers in DDL. All eleven tables are included in the canonical DDL, generator and structural verification.

A shared representation ID is generated by the application as SHA-256 of `zipeek-visual-subject-v2`, newline, canonical kind code, newline, and whitespace-normalized subject. Family ID is SHA-256 of `zipeek-visual-family-v2`, newline and whitespace-normalized lowercase label. These canonical content identities are not supplied by the AI. The label and subject are immutable identity components; alternative labels use aliases, material subject changes receive a new identity. Exact subject reuse never implicitly approves the sense link. Existing family definitions and representation memberships cannot be changed by inference. Editorial consolidation must update junctions and reassess affected review decisions transactionally. The initial model supports aliases; a dedicated family merge/review operation remains pending.

## Dynamic families and shared subjects

No visual families or representations are seeded. Only the pinned methodology and closed classification vocabulary are authoritative reference data. A family describes a specifically confusable depiction, not a broad semantic category. A representation can belong to several families; a family can contain several representations. Dog and puppy may share a family; dog and cat need not share it merely because both are animals. Shared families conservatively prohibit pairing in the initial assessed policy, but their absence is not proof of image distinguishability.

The AI receives bounded candidates from the current registry, including reusable visual subjects, associated family IDs, labels and definitions. It may reference only supplied family IDs or propose a new label and definition. The compiler uses deterministic lexical overlap over the selected gloss/definition context and the registry's subject, label, aliases and definition; at most 24 families and eight subjects, with a combined 12,000-byte text budget. This is bounded candidate discovery, not a semantic-equivalence guarantee. The current detached implementation scans its registry; native storage provides bounded textual discovery and exact-key proposal admission; native worker orchestration remains pending. On-demand native family lookup tools remain pending.

Application code normalizes labels, validates unique names and aliases, generates IDs and rejects conflicting definitions. Repeated exact labels with identical definitions can reuse an existing family. Exact subject/kind reuse must retain existing family memberships. Existing records are not overwritten or silently merged. Newly created families, shared subjects, assessments and sense links remain pending review. Semantic duplicates require explicit editorial consolidation; exact identity checks alone cannot resolve them.

## Canonical contract and compiler workflow

The interchange and domain contracts reside in `zipeek-data-protocol/src/visual/`, `src/visual_codec.rs`, `src/wire.rs` and `proto/dictionary.proto` (dictionary field 19). The methodology is in `zipeek-data-compiler/data/visual/methodology.json`. Strict JSONL sidecars are `families.jsonl` (family records including aliases and provenance), `representations.jsonl` (reusable subjects and family IDs) and `assessments.jsonl` (sense assessments with ranked association records). All three supplied sidecars are empty. Nested wire association lists are normalized into junction tables at generation. Canonical order is methodology kind, family ID, representation ID, entry/sense, association rank and sorted family IDs/aliases. The schema is intentionally incompatible with earlier visual sidecars/checkpoints; use new detached workspaces and preserve existing editorial outputs before replacing them.

The methodology permits at most five representations per assessment, 240-character subjects, 400-character rationales and 16 family memberships per representation. Family labels are limited to 100 characters, definitions to 1,000 and aliases to 16. Versioned methodology and strict typed validation reject unknown fields/enums, invalid targets, duplicate identities or links, conflicting families, invalid interpretation/kind pairs and inconsistent assessment outcomes. The model cannot assign canonical IDs, ZDF scores, provenance or review states.

The SHA-256 of the canonical Protobuf methodology definition (excluding its own digest) pins the assessment rubric; it excludes the growing family/subject registry. A new family must not invalidate unrelated lexical assessments. `VisualInput` binds the normalized exact lexical sense and methodology, excluding review, frequency and source-administration changes. Proposal and discovery digests bind the inference checkpoint. The compiler checks ownership, methodology hash, deterministic identities and current input fingerprints. A stale sense assessment must be reassessed; its reusable depiction need not be deleted or invalidate another sense's assessment. A changed family or depiction requires review of affected associations, not a corpus-wide lexical rehash.

Run `visual-enrich WORKSPACE FIRST_SENSE_ID COUNT [--data DIR] [--source-root DIR]` and `visual-materialize WORKSPACE NEW_DIRECTORY [--data DIR] [--source-root DIR]` via `zipeek-data-compiler`. Reuse the existing structured response validation, context limits, bounded repair, independent failure circuit and workspace lock. Completed proposals are replayed in original completion order, not sense order, because later proposals may reuse families and subjects created by earlier completions. The saved discovery digest and contiguous ordinal detect inconsistent replay; incomplete work remains independent. A failed or null inference stays unresolved, not nonrepresentable. Materialization exports a detached candidate; no automatic canonical acceptance. Existing assessments are protected against regeneration. Meaning-changed assessments are excluded from detached classifier output while shared data is retained. Non-WIP publication omits pending records and links with unreviewed dependencies and must not publish a representable assessment with no eligible links. Pending status is not editorial acceptance.

The generator imports validated visual datasets through its existing bounded batch writer and recomputes assessment currency against reconciled lexical inputs. Native and WASM typed reads share SQL projections. Native proposal admission checks the exact sense owner, lexical revision, pinned methodology and input/proposal fingerprints in a transaction, reuses existing subjects and families, and protects reviewed assessments and associations. Lexical commit and reversal recompute affected assessment currency without deleting shared subjects. Native visual job settlement and scheduling are not activated; image policy is unchanged.

## Query and learning policy

The initial assessed-image policy requires a current reviewed `representable` assessment, reviewed standalone association, reviewed shared representation of kind object/action/attribute/scene, at least one reviewed family and no unreviewed family dependencies, and a current reviewed exact-sense ZDF `visual` score of 1–3. Scores 4–5 may support later calibrated conditional formats; 6–10 do not meet the initial strict policy. This is an initial evaluation threshold, not a validated psychometric cutoff. Overall ZDF may remain unknown if the individual visual metric is known. Discover may use reviewed contextual depictions, including abstract concepts, and retains its existing contextual learning aids where visual metadata is unknown. No eligibility boolean is stored in editorial metadata.

Filter source membership, HSK, global exclusions and other vocabulary constraints before candidate limits. Bind pinned methodology and ZDF versions; join the exact sense to the assessment, reviewed association, shared subject and difficulty metric. Use entry-level candidate selection and deterministic sense selection before selecting an eligible representation. Do not weight an entry more heavily simply because it has more senses or representations. Carry the selected entry, sense, reading and representation through generation and grading; never substitute the first gloss of another sense. Apply family intersection, lexical equivalence, visible-label ambiguity and actual image quality checks in the question policy. Select at most one sense per entry per answer grid and exclude duplicate visible answer labels. Use bounded deterministic search over further eligible pages and distinguish search-budget exhaustion from true exhaustion. Do not silently broaden vocabulary filters, lower the requested answer count or substitute text for essential image answers.

Expose distinct counts for selected entries, current reviewed/pending/missing/stale assessments, reviewed usable representations and eligible compatible candidates. Do not sum overlapping exclusions as disjoint. Identify actual HSK/dictionary filters or Word Set membership. Keep grading and learning evidence unchanged. Actual generated images still require quality and semantic validation; a reviewed subject is not proof of pixel correctness.

## Asset identity and presentation

Generated assets remain outside the dictionary. A reusable representation may have many rendered variants. Cache identity binds representation ID, canonical subject, prompt purpose and template/version, provider/model and generation parameters including style and seed when applicable. Include the exact lexical sense and additional context when those affect renderer input. Identical renderer input may reuse a rendered asset across independently approved sense links; do not assume synonymy or identical spelling alone permits reuse. Maintain existing cache bounds and maintenance; do not delete existing assets incidentally. Contextual Discover and assessed image requests remain distinct when their prompt purpose differs.

Dictionary details can show optional compact sense-level difficulty, representation kind and multiple reviewed subjects, with rationale/provenance on demand. Unknown scores remain unknown. Do not display an entry-wide eligibility badge that hides sense distinctions or implies all formats accept the entry. Keep feature logic out of shared UI components.

## Ownership, implementation order and acceptance

Native scheduling and the coordinated assessed-image cutover are approved work but remain incomplete. Same-outcome stale pending replacement no longer rewrites the unchanged indexed outcome column. Outcome-changing replacement remains blocked by a reproduced DuckDB foreign-key constraint error when associations are deleted and their referenced assessment's indexed outcome changes in the same transaction. The regression `visual_reassessment_can_change_representability` retains this failing gate. Do not split deletion and replacement across committed transactions or weaken reviewed-record protection. Resolve this prerequisite before activating native visual execution; the existing heuristic image path remains operational meanwhile.

| Layer | Responsibility |
| --- | --- |
| `zipeek-data-protocol` | Canonical domain, shared proposal admission, fingerprints, discovery and typed wire mapping |
| `zipeek-ai-protocol` | Authored structured assessment response and prompt |
| `zipeek-data-compiler` | Pinned methodology, detached inference, checkpoint replay, JSONL and publication |
| `zipeek-db-gen`, `zipeek-db` | Normalized tables, artifact persistence, transactional native writes and shared native/WASM reads; runtime parity unverified |
| `zipeek-native` | Next: existing scheduler capability, bounded family discovery tools, current assessment reconciliation and review-safe commits |
| `zipeek-exercises`, `zipeek-application`, `zipeek-services` | Later: sense and representation selection, compatibility, deterministic preparation and existing asset cache |
| `zipeek-web` | Existing responsive diagnostics and review/presentation; no independent classification |

Acceptance includes deterministic JSONL/Protobuf round trips, empty-registry growth, exact subject reuse across independently validated senses, multiple links and families, explicit negative versus unresolved, duplicate/conflict rejection with no partial mutation, methodology stability under registry growth, completion-order checkpoint recovery, stale input exclusion, pending dependency filtering, referentially complete database snapshots and native/WASM parity. Later exercise acceptance includes pre-limit eligibility, reviewed individual score with incomplete overall ZDF, HSK/Word Set isolation, no duplicate entry weighting, pairwise confusability, deterministic rounds, appropriate cache reuse and contextual Discover regression. Measure actual corpus coverage; do not invent classifications or counts. Preserve personal learning storage.

The existing heuristic image path stays operational until the coordinated cutover. R845-C activates physical visual tables; regenerate the dictionary after preserving local editorial changes and prior workspaces. Follow [regeneration](regeneration.md), [data compiler](../../architecture/modules/data-compiler.md) and [database](db.md). Physical schema remains 1. Rust and runtime verification remain outstanding.
