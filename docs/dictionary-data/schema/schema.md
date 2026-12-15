# Generated dictionary schema

The authoritative DDL is `crates/zipeek-db/src/dictionary/schema.sql`. The current lexical schema is normalized; there is no flattened `words` table or separate legacy proverb table.

## Practice exercise catalogue

The generated database includes the [canonical Practice exercise catalogue](exercise-catalogue.md): stable exercise definitions, independent compiled execution contracts, named stimulus/presentation/interaction/response roles, capability and host associations, exact modality variants and separate preparation/assessment service requirements. The current catalogue has no revision-history or active-version indirection. The production Mandarin Practice definitions are imported as reference data and preserved in dictionary snapshots. The compiled catalogue still owns execution and admission until coordinated runtime cutover.

## Canonical lexical data

| Table | Purpose |
| --- | --- |
| `lexical_entries` | Entry identity, simplified/traditional forms, display and numeric pinyin, kind, HSK levels, frequency rank, editorial status, character counts |
| `lexical_senses` | Stable sense identities, order, definitions and usage notes |
| `lexical_glosses` | Ordered English glosses |
| `lexical_sense_pos`, `lexical_sense_categories` | Sense-level grammatical and semantic classification |
| `lexical_sense_qualifiers`, `lexical_sense_regions` | Usage and regional properties |
| `lexical_forms`, `lexical_form_senses` | Alternative forms and optional sense restrictions |
| `lexical_classifiers`, `lexical_grammar_links` | Classifier sense references and grammar pattern roles |
| `lexical_relations` | Lexical relations |
| `example_sentences`, `entry_example_sentences`, `example_sentence_sources` | Shared sentence content, explicit entry/sense associations and source evidence |
| `lexical_metadata`, `lexical_source_snapshots`, `lexical_source_references`, `lexical_source_omissions`, `lexical_retired_ids` | Provenance, coverage and identity ledger |

Numeric lexical and sense IDs are stable positive identifiers. Category IDs are explicit in `categories.csv`; `category_ancestry` resolves hierarchical membership. Grammar pattern IDs may include zero.

The current physical dictionary schema replaces `lexical_examples` with shared sentence tables. Example evidence moves out of the old composite `(sense_id, example_order)` source foreign key; entry/sense/form evidence remains in `lexical_source_references`. Sentences retain review status, both scripts, numeric Pinyin, translation and separate model provenance. A checked `sense_key = coalesce(sense_id, 0)` prevents nullable association duplicates. Composite foreign keys enforce sense ownership; display orders are positive and unique within each entry. The sentence ledger participates in metadata and retired identities. All tables participate in dependency-ordered copying, deterministic logical snapshots and runtime table/column checks. Regenerate and install the dictionary; bundles missing the required structure are rejected. Personal learning storage is unchanged.

## Grammar catalogue presentation metadata

The current physical dictionary schema extends `grammar_patterns` with `short_label`, `pattern` and `function`. The descriptive `label`, pinyin, explanation and provenance remain authoritative and unchanged. The three new columns are either all present and nonblank (with a recognised grammatical function) or all null for editorial work not yet completed. The first enrichment tranche covers 111 of 543 stable pattern IDs; the remaining 432 are explicitly pending. Null metadata is not a legacy schema fallback. Regenerate and install the dictionary; artifacts missing the required columns are rejected by the shared physical schema contract. The authored CSV and compiled pedagogy projection must agree with database rows on all three fields. No personal-data migration is required.

## Authored course content

| Table | Purpose |
| --- | --- |
| `courses` | Catalogue identities, titles and presentation metadata |
| `course_modules` | Ordered modules within a course |
| `course_lessons` | Stable lesson IDs, order, titles and explanations |
| `course_lesson_examples` | Ordered example text, explanation and available Hanzi, pinyin and translation |
| `course_lesson_grammar` | References to existing grammar patterns |

Canonical course CSVs are in `crates/zipeek-db-gen/data/courses/` and pinned in the generator manifest. The initial import stores six catalogue entries, six Pinyin modules and 12 Pinyin lessons, and 100 grammar modules and 550 grammar lessons. A grammar lesson keeps its original numeric identifier as a string scoped to the grammar course. Pinyin uses its existing slug. All five tables participate in logical snapshot comparison and bulk export. Pinyin lesson and module content is queried from DuckDB; grammar teaching still uses the offline Rust projection from the same authored CSVs. Guided activities and written assessment content have not yet moved to the database.

## Derived data

`word_search_documents` contains aggregated English text for FTS. `word_search_keys` contains searchable canonical and alternative forms and normalized pinyin. These are generated data, not editorial authorities.

`word_summaries` contains one row for each canonical entry, with nullable all-sense and first non-null display meanings and sorted distinct part-of-speech codes. Canonical headword, pinyin, kind, HSK and frequency remain on `lexical_entries`; the read model does not duplicate those columns. `word_english_glosses` contains distinct `(word_id, normalized_gloss)` pairs derived from individual glosses, with lowercase text and original spacing. Exact and prefix search trim the stored text; substring matching preserves the original spacing. Neither projection changes lexical IDs. Generation verifies exact content against the canonical relations, copies both tables to the artifact, and includes their contents in the logical snapshot. Debug lexical refinement updates both projections in the commit/revert transaction alongside the FTS dirty marker.

The physical dictionary schema version is always `1` throughout development, irrespective of structural changes. Regenerate and install the dictionary with the current DDL; the shared structure check rejects artifacts missing either required table or its required columns, even when their version is 1. No migration, dual reader or personal database changes are introduced.

`characters`, `word_characters`, `character_readings`, `pinyin_syllable_candidates` and `character_gloss_candidates` are character-learning projections. `hanzi_count` counts Han ideographs in the simplified form; `character_count` counts Unicode scalar values. Character composition does not imply compositional meaning for idioms or proverbs.

The current character inventory is derived from simplified forms. Traditional character coverage and the lossy `MIN(traditional)` grouping in `character_readings` are outstanding issues, not implemented improvements.

Unicode, radical, stroke, decomposition and grammar tables remain independent of the curated lexical corpus. No new practice-specific views are introduced. Consult the DDL for exact constraints and the repository for insertion order.

## Courses world and material sets

The Courses dictionary schema replaces the former course/module/lesson tables with stable regions, geographical features, material sets, ordered feature associations, five typed membership tables and grammar/Pinyin teaching content. All material references have real foreign keys, and a composite set/kind foreign key prevents kind mismatches. The dictionary is regenerated rather than migrated. See [Courses world](../../learning-practice/courses/unified-world.md) for the complete table and source contract.

R818 material progress extends the dictionary structure. Generated `material_member_lookup` and `material_progress_manifest` provide canonical recognition-domain reverse membership, member counts and membership fingerprints. Regenerate and install the dictionary; no compatibility reader is introduced. Both tables participate in artifact publication and validation.


The current physical dictionary schema includes the ordered `ambient_characters` projection (up to 256 distinct characters) and secondary indexes on `material_member_lookup.item_id` and `material_vocabulary_members.set_id`. Ambient selection retains the previous HSK/frequency/occurrence ordering and is computed during dictionary generation, copied and compared in artifact snapshots. Regenerate and install; artifacts lacking the required structure are incompatible. No authored material or identity changes.

## Canonical sense-level visual representation

The approved [visual representation design](visual-representation.md) specifies separate versioned sense assessments, reusable visual representations, assessment/representation and representation/family junctions, dynamic families and a query-time join to the existing ZDF visual metric. Its eleven physical tables, generator and native/WASM reads are implemented in source. Native visual scheduling and learning-policy integration remain pending. Regeneration is required. The physical dictionary schema version remains 1.

## R843 vocabulary difficulty currency

`difficulty_assessments.input_sha256` is nullable and binds vocabulary assessment input to its normalized lexical context and pinned methodology. `input_current` is a required derived boolean, computed by generation and maintained by native refinement commit/reversal. Unbound records and unsupported entity fingerprints are not current. The physical schema remains 1; regeneration is required. Visual assessments independently track input currency.
