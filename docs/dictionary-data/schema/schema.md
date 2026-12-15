# Generated dictionary schema

The authoritative DDL is `crates/zipeek-db/src/dictionary/schema.sql`. The current lexical schema has normalized entry/sense associations, but entry and form spellings and readings remain Mandarin-specific. Proficiency is stored through framework-scoped assignments. There is no flattened `words` table or separate legacy proverb table.

## Practice exercise catalogue

The generated database includes the [canonical Practice exercise catalogue](exercise-catalogue.md): stable exercise definitions, independent compiled execution contracts, named stimulus/presentation/interaction/response roles, capability and host associations, exact modality variants and separate preparation/assessment service requirements. Plugin identities and single implementation ownership are independent of executable registration. Additional plugin dependencies are prohibited; exercises require functional capabilities. The current catalogue has no revision-history or active-version indirection. The production Mandarin Practice definitions are imported as reference data and preserved in dictionary snapshots. The compiled catalogue still owns execution and admission until coordinated runtime cutover.

Static relational registries are seeded from `crates/zipeek-db-gen/src/reference_data/reference_data.sql` through one parser-backed batch call without an explicit transaction. Source-derived learning targets, coverage and CSV imports remain separate. Failed generation discards the in-memory database before installation. The generator domain repositories own the target SQL, source values, row ordering and batch size. `DatabaseSession::execute_insert` owns direct parameterized multi-row execution, without requiring cacheable plans. `DatabaseSession::bulk_sql` constructs the reusable placeholder layout. `GraphicRepository` owns graphic-unit and representation registration. Lexical streaming can reuse its full-size prepared statement; shorter initial and final batches execute directly. Bulk errors preserve the typed database source and identify the operation and dimensions without logging bound values.


## Canonical lexical data

| Table | Purpose |
| --- | --- |
| `lexical_entries` | Entry identity, simplified/traditional forms, display and numeric pinyin, kind, frequency rank, editorial status, character counts |
| `lexical_senses` | Stable sense identities, order, definitions and usage notes |
| `lexical_glosses` | Ordered English glosses |
| `lexical_sense_pos`, `lexical_sense_categories` | Sense-level grammatical and semantic classification |
| `lexical_sense_qualifiers`, `lexical_sense_regions` | Usage and regional properties |
| `lexical_forms`, `lexical_form_senses` | Alternative forms and optional sense restrictions |
| `lexical_classifiers`, `lexical_grammar_links` | Classifier sense references and grammar pattern roles |
| `lexical_relations` | Lexical relations |
| `example_sentences`, `entry_example_sentences`, `example_sentence_sources` | Shared sentence content, explicit entry/sense associations and source evidence |
| `lexical_metadata`, `lexical_source_snapshots`, `lexical_source_references`, `lexical_source_omissions`, `lexical_retired_ids` | Provenance, coverage and identity ledger |

Imported English glosses are ordered child rows in `lexical_glosses`; `definition`, `definition_zh` and `usage_note` remain nullable and are not filled with duplicate glosses or fabricated editorial text. Meaning projections prefer nonempty aggregated glosses, then authored English and Chinese definitions. The compiler attaches idiom source evidence to existing matches and may supply a Chinese explanation when creating an unmatched idiom sense. The protocol validator currently requires glosses or an English definition; E5 must reconcile that rule with the Chinese-only import and projection contracts. A sense with no nonblank gloss or definition in either language is a data-integrity concern, unlike a gloss-backed sense with NULL editorial fields.

Numeric lexical and sense IDs are stable positive identifiers. Category IDs are explicit in `categories.csv`; `category_ancestry` resolves hierarchical membership. Grammar pattern IDs may include zero.

The current physical dictionary schema replaces `lexical_examples` with shared sentence tables. Example evidence moves out of the old composite `(sense_id, example_order)` source foreign key; entry/sense/form evidence remains in `lexical_source_references`. Sentences retain review status, both scripts, numeric Pinyin, translation and separate model provenance. A checked `sense_key = coalesce(sense_id, 0)` prevents nullable association duplicates. Composite foreign keys enforce sense ownership; display orders are positive and unique within each entry. The sentence ledger participates in metadata and retired identities. All tables participate in dependency-ordered copying, deterministic logical snapshots and runtime table/column checks. Regenerate and install the dictionary; bundles missing the required structure are rejected. Personal learning storage is unchanged.

## Proficiency, linguistic classification and coverage

`proficiency_frameworks` identifies curricula independently of the target language. `proficiency_levels` has a stable `(framework_code, level_code)` identity, unique ordinal within each framework and display label. Ordinal is not the level identifier. The reference importer seeds HSK 2.0 levels 1–6 and HSK 3.0 levels 1–6 plus the combined `7-9` band.

| Table | Canonical relationship |
| --- | --- |
| `lexical_proficiency_assignments` | Entry to selected framework level |
| `lexical_form_proficiency_assignments` | Exact alternative form `(entry_id, form_order)` to selected framework level |
| `graphic_proficiency_assignments` | Current character identity to framework level |
| `grammar_proficiency_assignments` | Current grammar pattern identity to framework level |
| `lexical_entry_types`, `lexical_entry_type_assignments` | Independent, many-to-many linguistic classifications |
| `linguistic_property_types`, `language_property_assertions` | Property taxonomy and source-backed linguistic applicability |
| `dictionary_capability_types`, `dictionary_capabilities` | Dataset capability taxonomy and coverage state |

There is at most one selected level per target/framework. Entry and alternative-form memberships are independent; neither is automatically inherited by the other. Composite foreign keys reject a level from the wrong framework. Existing protocol HSK memberships are mapped by the generator to level codes; existing entry/form source references retain the HSK evidence. Direct graphic and grammar assignments are unpopulated until source-backed data is available. The existing HSK fields in the typed Mandarin UI/protocol are derived using `lexical_entry_proficiency_projection` and `lexical_form_proficiency_projection`; no HSK columns are stored on either lexical table. A non-HSK framework does not alter the Mandarin read projections. The views, all new tables and the assignment lookup index participate in structure or artifact verification as appropriate.

The existing entry `kind` and `expression_subtype` remain authoritative until classification execution and reconciliation are connected. The new classification assignments and linguistic property assertions are initially empty; the compiler must not fabricate linguistic assertions. Dataset coverage is refreshed after generation: the existence of lexical, radical, decomposition, stroke or pronunciation-lesson data establishes partial rather than complete coverage. Empty implemented data domains are marked absent; unevaluated domains remain unknown. Coverage is distinct from both language properties and executable exercise capability. No UI capability cutover or AI classification is activated by these registries.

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

`word_search_documents` contains aggregated English text for FTS. `word_search_keys` contains searchable canonical and alternative forms, compact toneless and numeric Pinyin keys, and `pinyin_sequence`, the boundary-preserving normalized numeric transcription. The sequence retains observed token boundaries and tone digits, including neutral tone; compact toneless input uses the separate plain key. All three keys derive from the canonical stored numeric reading, including alternative forms. Generation verifies exact projection content and the required-column contract includes `pinyin_sequence`. Regenerate the dictionary after this structural change; physical schema version remains 1. These are generated data, not editorial authorities.

`word_summaries` contains one row for each canonical entry, with nullable all-sense and first non-null display meanings and sorted distinct part-of-speech codes. Canonical headword, pinyin, kind and frequency remain on `lexical_entries`; HSK values are derived from framework assignments. The read model does not duplicate those columns. `word_english_glosses` contains distinct `(word_id, normalized_gloss)` pairs derived from individual glosses, with lowercase text and original spacing. Exact and prefix search trim the stored text; substring matching preserves the original spacing. Neither projection changes lexical IDs. Generation verifies exact content against the canonical relations, copies both tables to the artifact, and includes their contents in the logical snapshot. Debug lexical refinement updates both projections in the commit/revert transaction alongside the FTS dirty marker.

The physical dictionary schema version is always `1` throughout development, irrespective of structural changes. Regenerate and install the dictionary with the current DDL; the shared structure check rejects artifacts missing either required table or its required columns, even when their version is 1. No migration, dual reader or personal database changes are introduced.

`graphic_units` holds independent written-unit identities; `graphic_unit_representations` stores ordered encoded representations, including multi-scalar sequences. Type and script associations are independent. `lexical_graphic_units` is the lexically attested subset derived from the simplified and traditional entry/form projections, not the entire graphic source inventory. `word_characters`, `character_readings`, `pinyin_syllable_candidates` and `character_gloss_candidates` remain Mandarin character-learning projections. `hanzi_count` counts Han ideographs in the simplified form; `character_count` counts Unicode scalar values. The lossy `MIN(traditional)` grouping in `character_readings` remains outstanding.

Indexing schemes own categories with scheme-local keys. Category forms reference actual graphic units; assignments reference the exact source form and retain signed residual stroke counts and provenance. Decomposition records preserve source operator codes and ordered component occurrences, including unencoded source-scoped intermediate units. Generic layout operators and component roles are available; unverified source mappings remain null. Character composition does not imply compositional lexical meaning. `hanzi_build_layouts` retains the product-specific derived layout and references its exact decomposition owner.

Glyphs are distinct from units and may have style/context metadata. Individual ordered strokes preserve paired path and median geometry. Explicit handwriting selections identify the glyph used by the existing Hanzi consumers; `graphic_handwriting_references` derives the prior geometry shape. Stroke-source coverage does not expand the lexically attested inventory. Admission checks ordered decomposition/stroke completeness and selected handwriting coverage. Canonical nested decomposition interpretation, generalized glyph rendering and full lexical/phonological normalization remain outstanding.

## Language identity and linguistic blueprint

Each dictionary has exactly one target language, declared in `dictionary_language`. Scripts, writing systems, orthographies, transcription systems, language varieties and definition languages are independent registries. Admission checks singleton cardinality. The replacement linguistic domains and cross-language fixture contracts are specified in the [linguistic blueprint](linguistic-blueprint.md); those replacement tables are not yet active.

## Courses world and material sets

The Courses dictionary schema uses stable regions, geographical features, material sets, ordered feature associations and one shared membership relation. `learning_target_types` maps neutral target kinds to existing recognition domains; `collection_types` provides product-facing labels and order; `collection_type_targets` constrains permitted pairs. `learning_targets` uses `(target_type, item_id)` identity. Five typed subtype tables reference the canonical linguistic records through foreign keys; the unresolved-target view checks totality at import and admission. Radical targets represent graphic indexing categories, not graphic components. `material_members` connects collections to these targets, preserving the original set IDs, ordering and homogeneous types. The `material_membership` view derives the recognition-domain projection directly; the five previous membership tables and the duplicated reverse-lookup table are removed. `material_progress_manifest` preserves the existing fingerprint/count semantics. See [Courses world](../../learning-practice/courses/unified-world.md).

This is the physical foundation of a more reusable engine, not a complete language-neutral dictionary. Future work separates lexical entry identity from written forms and orthographies, pronunciation and transcription, and optional morphology. Those changes must update the compiler, search and refinement consumers coherently, preserving stable entry/sense IDs and exact sense ownership. New target types and mixed collections require corresponding typed runtime contracts. Profile tabs and personal collections remain unchanged in the current checkpoint. No other language implementation is introduced.

The ordered `ambient_characters` projection (up to 256 distinct characters) retains the previous HSK/frequency/occurrence ordering. Reverse membership uses the target index on `material_members(target_type, item_id)`. Dictionary generation and artifact validation include the new tables and membership view; regenerate and install. Physical schema remains 1, without compatibility tables or migrations.
## Canonical sense-level visual representation

The approved [visual representation design](visual-representation.md) specifies separate versioned sense assessments, reusable visual representations, assessment/representation and representation/family junctions, dynamic families and a query-time join to the existing ZDF visual metric. Its eleven physical tables, generator and native/WASM reads are implemented in source. Native visual scheduling and learning-policy integration remain pending. Regeneration is required. The physical dictionary schema version remains 1.

## R843 vocabulary difficulty currency

`difficulty_assessments.input_sha256` is nullable and binds vocabulary assessment input to its normalized lexical context and pinned methodology. `input_current` is a required derived boolean, computed by generation and maintained by native refinement commit/reversal. Unbound records and unsupported entity fingerprints are not current. The physical schema remains 1; regeneration is required. Visual assessments independently track input currency.
