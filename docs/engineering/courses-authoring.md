# Courses authoring and structural validation

The grammar course curriculum and Pinyin lessons are authored teaching content, not verified HSK syllabus coverage or authoritative mastery assessments. This guide explains how to add a course without leaving its registry, teaching activities and assessment formats inconsistent.

## Source ownership

| Source | Authoring responsibility |
| --- | --- |
| `crates/zipeek-db-gen/data/courses/` | Canonical catalogue, Pinyin modules/lessons/examples and grammar modules/lessons; pinned in `data/MANIFEST.toml` |
| `crates/zipeek-db-gen/data/grammar/` | Canonical grammar patterns, categories and relations |
| `crates/zipeek-pedagogy/src/grammar/curriculum.rs` | Offline grammar projection from the same CSV sources and original guided three-choice banks |
| `courses/curriculum_registry.rs` | Stable course and grammar-point IDs, local sequence and prerequisites; official HSK status remains unverified |
| `courses/guided_bank.rs` | Guided sentence-builder and transformation banks, accepted tile sequences and feedback |
| `courses/assessment.rs` | Independent draft multiple-choice item for each registered point |
| `courses/construction_assessment.rs` | Independent unassisted sentence-construction draft for each authored course |
| `courses/authoring.rs` | Cross-format structural validation (`validate_published_courses`) and detailed failures |
| `courses/grammar_lesson.rs`, `courses/grammar_expansion_lesson.rs`, `courses/grammar_lesson_scaffold.rs` | Two teaching engines sharing navigation and progress shell; Yew-only course interaction |

## Data and runtime

`zipeek-db-gen` imports and validates the authored curriculum, including grammar pattern references, and compares course rows after read-only artifact reopening. Update source hashes and byte counts in `MANIFEST.toml` after editing the CSVs. Regenerate and install the dictionary; do not edit the artifact directly. The Pinyin pages load lesson and module content through typed database queries. The ordered Pinyin lesson slugs are still checked against the existing written-check algorithms and progress identities. Grammar and guided activity rendering remain to be migrated from their existing Rust projections and banks.

## Adding or editing a grammar course

1. Author nonempty titles, explanations, examples and translations. Avoid claims of verified HSK syllabus coverage without an independently checked source.
2. Add a stable curriculum registry entry with the same course identifier and one point ID per authored grammar point; verify prerequisites refer to earlier published courses.
3. Author exactly one guided comprehension check and one independent draft MCQ per point. The independent question should not rely on a visible guided answer.
4. Provide guided tile activities with nonempty metadata, a distinct bank and a full display permutation. Every accepted order must use unique in-bounds tile indices and leave at least one distractor.
5. Add an unassisted construction assessment linked to a point in that same course. Do not repeat a tile or include a reference answer during the attempt.
6. Update `GuidedCourse` region mapping, mosaic region/link and course route. Update the E2E scenario and coverage inventory.
7. Run the structural validator's unit test and the existing Courses tests, then compile natively, compile WASM and run Chrome E2E on the pinned toolchain. A passing Node source-contract test alone is **not** Rust or browser acceptance.

The validator catches missing or duplicated authored identifiers, blank content, invalid question keys, duplicate choices, incomplete point coverage, malformed tile permutations, duplicate activity IDs, and cross-course construction-point mismatches. These are **structural safeguards only**: they do not prove pedagogical fairness, meaningful distractors, translation quality, accessible presentation or a qualified review of the Mandarin.

## Explicitly out of scope

No validation result is a mastery grant. Draft scores remain in memory; all 150 mosaic regions stay concealed. Award rules, verified evidence/provenance, DuckDB writes, completed grammar records, and artwork-reveal predicates require their separately approved implementation and browser acceptance.
