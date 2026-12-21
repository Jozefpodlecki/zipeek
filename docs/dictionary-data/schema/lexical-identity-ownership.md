# Lexical identity ownership

This inventory describes the current producer-to-reader path for E5-A1. The [lexical protocol](lexical-protocol.md) owns current interchange; the [blueprint](linguistic-blueprint.md) owns the replacement design. This inventory does not activate E5 tables, allocate identities or establish merge/split policy.

## Identity and cardinality

| Identity | Current authority and allocation | Ownership, cardinality and lifecycle |
| --- | --- | --- |
| Entry | `zipeek-core/src/canonical_identity.rs`: positive `LexicalEntryId`; `zipeek-data-protocol/src/model.rs`: `LexicalEntry.id`; dictionary high-water and retired-ID ledgers. | One `lexical_entries` row per canonical ID. Duplicate spellings are possible; spelling is not an entry key. Generator copies IDs without assigning replacements. Active plus retired allocation must account for the high-water domain. |
| Representative spelling | `LexicalEntry.simplified`, `traditional`, `pinyin`; `entries_rows` in generator `lexical/repository/entries/rows.rs`. | Exactly one supplied representative pair and reading per entry in the current model. Neither spelling has an independent canonical form or representation ID. Numeric pronunciation normalization is a derived projection, not an identity allocator. |
| Additional form | `LexicalEntry.forms: Vec<LexicalForm>`; `forms_rows` enumerates from one. | Zero or more forms per entry. Physical key is `(entry_id, form_order)`. The vector supplies ordering; reordering changes this key. `FormKind` distinguishes variant, alternative reading, abbreviation and full form. Simplified/traditional variants are still fields, not orthography-qualified representation identities. |
| Sense | `LexicalSense.id`, positive `SenseId`, independent sense high-water and retired-ID ledgers. | One owning entry per sense. `senses_rows` derives display order from the vector, independent of the globally unique sense ID. An entry has zero or more senses in the model; validation and publication impose the applicable content requirements. |
| Form applicability | `LexicalForm.sense_ids`; generator `form_senses_rows`; `lexical_form_senses`. | Zero or more explicit links per additional form. Compound ownership rejects another entry's sense. Empty restrictions must retain their protocol meaning; they are not fabricated links to every sense. |
| Source snapshot | `SourceSnapshot.id` and its pinned kind, hash, filename, count and licensing evidence. | One source snapshot identity, many raw records; source identity does not become a lexical identity. Replacing source bytes is not permission to renumber canonical entries. |
| Raw record | `(SourceReference.snapshot_id, record_id)`; generator `insert_raw_records`. | Record ordinal is scoped to its snapshot. The raw table preserves line/content/hash. A source resolution has at most one current `entry_id`; evidence references can independently attach the same source record to multiple canonical targets. |
| Evidence attachment | `LexicalEntry.sources`, `LexicalForm.sources`, `LexicalSense.sources`; generator `source_references_rows`; `lexical_source_references`. | Entry-owned ordered evidence, optionally form-owned or sense-owned, never both form and sense in one row. Compound FKs enforce the target's entry. The physical reference has no separate canonical evidence identity. |
| Runtime word | `zipeek-db/src/dictionary/projection.rs`: `WordProjection`; `WordId` and `Word` consumers. | A runtime dictionary word is projected from the entry, not allocated independently. Derived summaries, search documents, keys and character associations must be regenerated with their owning entry/form data. |
| Sentence occurrence | `DictionaryLexicalReference`, `VocabularyObservation`, scalar `TextSpan`; `dictionary/lexical_reference.rs`. | Each occurrence belongs to its exact sentence form and scalar span. Optional entry/sense reference is scoped to the dictionary fingerprint. Repeated surfaces remain distinct; homographs and multisense ambiguity are not resolved by choosing the lowest ID. |

## Producer and reader chain

1. Compiler `editorial.rs` loads and validates numbered canonical records and reports identity high-water values. Detached refinement identity allocation is separate from installed canonical settlement; it does not authorize changing personal references.
2. Protocol `model.rs`, `wire.rs`, `codec.rs` and `validation.rs` carry entry/sense IDs, ordered additional forms, scoped source references and retired allocations. `validate_reference` verifies sense ownership; `validate_dictionary` checks uniqueness and allocated-ID ledgers. Encoding preserves editorial list order while canonicalizing the appropriate top-level collections.
3. Generator `lexical/importer.rs` coordinates the transaction. `lexical/repository/entries/writer.rs` maps each canonical domain to its table; `rows.rs` carries identities and derives only local ordinals. `sources.rs` installs raw source records and resolutions. Artifact tables, ordered copying and logical snapshot queries are separate consumers that must follow future DDL changes.
4. Generator `search.rs::KEY_ROWS` gives the representative reading `form_order = 0` and unions ordered additional forms. `word_search_keys` is a derived search identity, not the future canonical form table.
5. Database `dictionary/{projection,detail_sql,search_sql,vocabulary_sql,membership}.rs` projects entry fields, sense/gloss order, alternate keys and proficiency. Native refinement readers/writers and compiler exports also consume these authorities. Native and WASM Services share the SQL projections.
6. Services dictionary repositories supply Browse, Practice, Word Sets and presentation descriptors. Their `WordId` and lexical-reference carriers inherit dictionary entry identity. Presentation text, search keys and UI positions must not become canonical lookup identities.
7. Sentence Bank `SentenceBankMutation::validate_registry` admits forms and assessments. Native `admit_sentence_change` validates the installed dictionary again at the native request boundary. The shared lexical-reference check requires the fingerprint, entry and optional owning sense; it does not reconcile across a rebuild.

## Replacement ownership and open decisions

| Current field or key | Target owner | Required coordinated consumers and unresolved decision |
| --- | --- | --- |
| Entry representative spelling fields | E5-A2 canonical form selection, then E5-A3 orthography-qualified representations. | Protocol, generator, search keys, projections, lexical refinement and export must change together. Deterministic form allocation and explicit representative selection remain to be specified; no IDs are assigned by this inventory. |
| `(entry_id, form_order)` | E5-A2 persistent form identity with independent ordering. | Form-sense restrictions, form proficiency, evidence references and search projections must stop treating list position as identity. Preserve current form ordering and exact-form proficiency. |
| `pinyin` fields | Current lexical authority until E7 pronunciation identities and representations. | Search, TTS, Practice and reading-specific evidence must preserve the current reading. Do not duplicate pronunciation authority as part of spelling normalization. |
| Sense ID and `sense_order` | E5-B1, retaining existing ID and explicit entry ownership. | Glosses, categories, qualifiers, classifiers, grammar, visual/difficulty targets and relations must retain their exact scope. Definition localization belongs to E5-B2. |
| Snapshot/record evidence and source resolutions | E5-C1/C2 source-record authority and typed target links. | Retain raw content, omissions, licensing and all explicit attachments. Reconcile the single current resolution with many-to-many evidence; do not silently collapse one into the other. |
| Entry/sense references in personal storage, sets and learning evidence | E5-D2/D3 mapping and atomic settlement. | Merge, split, retirement and ambiguity policies remain explicit decisions. A matching spelling, local ordinal or changed fingerprint does not authorize reassignment. |

E4 execution and subsequent E5 foundation acceptance remain outstanding. E5-A1 is an inventory prerequisite, not evidence that E5-A2 or E6-1 can activate storage. Cross-language realization, productive morphology and identity settlement are outside this inventory.

## Representative existing fixtures

- `zipeek-db-gen/tests/fixtures/canonical-regression.jsonl` and `curated_dictionary_preserves_identity_forms_classifiers_and_grammar` in generator `lexical/tests.rs`: canonical entry/sense IDs, the `B?` additional spelling of `B???`, classifiers and grammar references. These are existing source fixtures, not executed results.
- Protocol `tests.rs`: `retired_identity_cannot_be_reused`, `reference_must_resolve_to_the_correct_entry_and_sense`, `unknown_source_is_rejected`, `source_record_bounds_and_allocated_id_gaps_are_rejected`, and `canonical_wire_round_trip_preserves_optional_and_repeated_fields` specify allocation, ownership and source failure cases.
- Native Sentence Bank `canonical_occurrence_resolution_is_batched_scope_checked_and_never_picks_an_ambiguous_entry`: additional spelling `variant` and representative `school` resolve to entry 17/sense 18; `ambiguous` is shared by entries 21 and 22 and remains unresolved. Wrong fingerprint and wrong sense owner are rejected by the shared query. The fixture has not been run in this compilation-only batch.

## Direct source reference index

The following paths contain the identity types or physical tables below. This is a reproducible direct-reference inventory, not a claim that a text scan proves behavior. Indirect `WordId`/`Word` carriers require review during each consuming-domain cutover. Paths are relative to `crates/`; the last column identifies the matched types or table names. Existing test sources are listed as consumers, not passing evidence.

| Source path | Direct identity references |
| --- | --- |
| `zipeek-cli/src/database/manifest.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-cli/src/database/mod.rs` | `word_search_keys` |
| `zipeek-core/src/canonical_identity.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/classifiers/links.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/classifiers/mod.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/classifiers/review.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/classifiers/suggestion.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/classifiers/tests.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/main.rs` | `LexicalEntryId` |
| `zipeek-data-compiler/src/refinement/generation/inference/visual.rs` | `SenseId` |
| `zipeek-data-compiler/src/refinement/generation/visual.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/refinement/identity.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/tests.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-compiler/src/visual.rs` | `SenseId` |
| `zipeek-data-protocol/src/codec.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/difficulty/mod.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/difficulty/vocabulary.rs` | `SenseId` |
| `zipeek-data-protocol/src/difficulty_codec.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/examples.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/identity.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/lib.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/model.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/tests.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/validation.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/visual/dataset.rs` | `SenseId` |
| `zipeek-data-protocol/src/visual/input.rs` | `SenseId` |
| `zipeek-data-protocol/src/visual/mod.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/visual/proposal.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-data-protocol/src/visual_codec.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/dictionary/detail_sql.rs` | `lexical_entries`, `lexical_senses` |
| `zipeek-db/src/dictionary/examples.rs` | `lexical_senses` |
| `zipeek-db/src/dictionary/lexical_reference.rs` | `LexicalEntryId`, `SenseId`, `lexical_entries`, `lexical_senses`, `word_search_keys` |
| `zipeek-db/src/dictionary/projection.rs` | `lexical_entries`, `lexical_senses` |
| `zipeek-db/src/dictionary/schema.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses`, `lexical_source_references`, `word_search_keys` |
| `zipeek-db/src/dictionary/schema.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses`, `lexical_source_references`, `word_search_keys` |
| `zipeek-db/src/dictionary/search_sql.rs` | `lexical_entries`, `lexical_senses`, `word_search_keys` |
| `zipeek-db/src/dictionary/visual/mod.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/dictionary/visual/sql.rs` | `lexical_senses` |
| `zipeek-db/src/dictionary/vocabulary_sql.rs` | `lexical_entries`, `lexical_senses`, `word_search_keys` |
| `zipeek-db/src/native/learning_tests.rs` | `lexical_entries` |
| `zipeek-db/src/native/refinement/difficulty/persistence.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/native/refinement/difficulty/sql.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db/src/native/refinement/repository.rs` | `LexicalEntryId` |
| `zipeek-db/src/native/refinement/schema.sql` | `lexical_entries`, `lexical_senses` |
| `zipeek-db/src/native/refinement/sql.rs` | `lexical_entries`, `lexical_senses`, `lexical_source_references` |
| `zipeek-db/src/native/refinement/tests.rs` | `lexical_entries`, `lexical_senses`, `lexical_source_references` |
| `zipeek-db/src/native/refinement/visual/context.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/native/refinement/visual/mod.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/native/refinement/visual/queue.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/native/refinement/visual/sql.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db/src/native/refinement/visual/tests.rs` | `LexicalEntryId`, `SenseId`, `lexical_senses` |
| `zipeek-db/src/native/sentence_bank/tests.rs` | `SenseId`, `lexical_entries`, `lexical_senses`, `word_search_keys` |
| `zipeek-db/src/native/visual.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/practice/vocabulary.rs` | `lexical_senses` |
| `zipeek-db/src/query_export.rs` | `lexical_entries` |
| `zipeek-db/src/refinement/capability.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/refinement/mod.rs` | `lexical_entries` |
| `zipeek-db/src/wasm/duckdb.rs` | `lexical_entries` |
| `zipeek-db/src/wasm/visual.rs` | `LexicalEntryId`, `SenseId` |
| `zipeek-db/src/word_sets.rs` | `lexical_entries` |
| `zipeek-db/src/world.rs` | `lexical_entries`, `lexical_senses` |
| `zipeek-db-gen/src/artifact/queries.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses`, `lexical_source_references`, `word_search_keys` |
| `zipeek-db-gen/src/artifact/writer.rs` | `lexical_entries`, `lexical_senses`, `word_search_keys` |
| `zipeek-db-gen/src/lexical/projections.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db-gen/src/lexical/repository/difficulty.rs` | `LexicalEntryId` |
| `zipeek-db-gen/src/lexical/repository/entries/writer.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses`, `lexical_source_references` |
| `zipeek-db-gen/src/lexical/repository/tables.rs` | `lexical_forms`, `lexical_senses`, `lexical_source_references` |
| `zipeek-db-gen/src/lexical/tests.rs` | `lexical_entries`, `lexical_senses`, `word_search_keys` |
| `zipeek-db-gen/src/reference_data/linguistic_coverage.sql` | `lexical_entries` |
| `zipeek-db-gen/src/search.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses`, `word_search_keys` |
| `zipeek-db-gen/src/world/learning_targets.sql` | `lexical_entries` |
| `zipeek-db-gen/tests/artifact.rs` | `lexical_entries` |
| `zipeek-db-gen/tests/dictionary_contract.rs` | `lexical_entries`, `lexical_senses` |
| `zipeek-db-gen/tests/fixtures/linguistic-blueprint/arabic.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db-gen/tests/fixtures/linguistic-blueprint/domains.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db-gen/tests/fixtures/linguistic-blueprint/japanese.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db-gen/tests/fixtures/linguistic-blueprint/mandarin.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db-gen/tests/fixtures/linguistic-blueprint/polish.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db-gen/tests/fixtures/linguistic-blueprint/swahili.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db-gen/tests/fixtures/linguistic-blueprint/thai.sql` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-db-gen/tests/fixtures/words.sql` | `lexical_entries` |
| `zipeek-db-gen/tests/fixtures/world/seed.sql` | `lexical_entries` |
| `zipeek-db-gen/tests/linguistic_blueprint.rs` | `lexical_entries` |
| `zipeek-db-gen/tests/preparation.rs` | `lexical_senses` |
| `zipeek-db-gen/tests/schema.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-e2e/src/page_objects/sql_terminal.rs` | `lexical_senses` |
| `zipeek-e2e/tests/suites/platform/database.rs` | `lexical_entries` |
| `zipeek-native/src/database/connections.rs` | `lexical_entries` |
| `zipeek-native/src/database/profiling.rs` | `word_search_keys` |
| `zipeek-native/src/database/query.rs` | `word_search_keys` |
| `zipeek-native/src/database/tests.rs` | `lexical_entries`, `lexical_senses`, `word_search_keys` |
| `zipeek-native/src/refinement/integration_tests.rs` | `lexical_entries`, `lexical_senses`, `lexical_source_references` |
| `zipeek-services/src/dictionary/queries/runtime.rs` | `lexical_entries` |
| `zipeek-services/src/dictionary/repository/detail.rs` | `lexical_entries`, `lexical_forms`, `lexical_senses` |
| `zipeek-services/src/dictionary/repository/glosses.rs` | `lexical_senses` |
| `zipeek-services/src/dictionary/repository/meanings.rs` | `lexical_senses` |
| `zipeek-services/src/dictionary/repository/search/mod.rs` | `lexical_entries` |
| `zipeek-services/src/dictionary/repository/search/query.rs` | `lexical_senses` |
| `zipeek-services/src/hanzi/availability.rs` | `lexical_entries` |
| `zipeek-services/src/practice/filters.rs` | `lexical_senses` |
| `zipeek-services/src/simulation/catalogue.rs` | `lexical_entries` |
| `zipeek-web/src/platform/diagnostics/sql_examples.rs` | `lexical_entries`, `lexical_senses` |
| `zipeek-web/src/platform/diagnostics/sql_terminal/state.rs` | `lexical_entries` |
