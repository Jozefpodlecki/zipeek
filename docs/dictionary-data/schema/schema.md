# Generated dictionary schema

**Implementation contract:** [`crates/zipeek-db-gen/src/schema.sql`](../../../crates/zipeek-db-gen/src/schema.sql) is the exact DDL. The installed manifest's `tables`, `columns`, `constraints`, `indexes` and `rows` report the generated artifact. This document summarizes the implementation; it does not replace the SQL.

## Compatibility projection: `words`

The ten original display/query columns still exist: `id`, `simplified`, `traditional`, `pinyin`, `pinyin_numeric`, `english`, `part_of_speech`, `hsk2_level`, `hsk3_level`, and `frequency`. `id` is a generated integer PK, `(simplified, pinyin)` is unique, and HSK level indexes are `idx_words_hsk2` and `idx_words_hsk3`. `english` and `part_of_speech` are compatibility/display fields; do not assume they fully model sense provenance or taxonomy.

HSK 2.0 permits levels 1-6; HSK 3.0 stores combined 7-9 as 7. A nullable HSK level is valid for the **extra CC-CEDICT readings**: the old rule that every word must belong to an HSK set is obsolete.

## Normalized source and enrichment relations

The generator DDL defines `dictionary_versions`, `vocabulary_identities`, `characters`, `character_readings`, `word_characters`, `word_hsk_membership`, `word_pos_membership`, `word_senses`, `sense_display`, `sense_relations`, `classification_runs`, `sense_pos`, `sense_categories`, `parts_of_speech` and `categories`. The last two are controlled seed/taxonomy tables. **Installed-manifest evidence:** `character_readings` is present in the top-level table list. This verifies the manifest declaration, not the physical contents of a database binary that is absent from the source archive. Enrichment is not inferred to be complete merely because the tables exist.

- `character_readings` stores source-explicit readings separately from vocabulary-word characters and supports polyphonic characters.
- `vocabulary_identities` records candidate keys/status; it does **not** establish portable learner WordIds across regeneration.
- `word_senses` and relation/category tables distinguish provenance and sense-level metadata from the legacy pipe-separated English projection.
- `sense_display.sense_kind` is the generator-owned, non-null classification (`lexical`, `usage_reference`, `cross_reference`). The source `word_senses.gloss` remains unchanged. A usage-only pronunciation such as 上 shǎng is retained for lookup but is not an ordinary meaning-recognition exercise candidate. This column requires a completely regenerated dictionary; there is no migration.
- `word_hsk_membership` preserves HSK associations independently of the compatibility level columns.

See [`schema.sql`](../../../crates/zipeek-db-gen/src/schema.sql) for each key, foreign key and check constraint. The prior single-table/HSK-only and “no CHECK constraints” declarations are historical plans and must not be applied to the installed database.

## Scope and verification

[`generator.rs`](../../../crates/zipeek-db-gen/src/generator.rs) imports HSK and expands with verified CC-CEDICT. [`artifact/writer.rs`](../../../crates/zipeek-db-gen/src/artifact/writer.rs) copies normalized tables and verifies a reopened snapshot before publication. The installed manifest currently reports **120,970 `words` rows**; see [database index](db.md) for exact installed metadata. Generated artifacts are replaceable read-only data. Personal Word Sets, temporary Practice progress and any future evidence ledger are separate browser-owned data.

Proposals for further FTS, index or learning schema redesign belong in [schema review](review.md) and [personal data](personal-data.md), not here as already-implemented columns.

## Source-backed lexical knowledge model

The generator's current SQL is the authority for exact types, constraints, and foreign keys. The source schema includes `data_sources`, `radicals`, `radical_forms`, `character_radicals`, `character_components`, `character_stroke_references`, `character_stroke_counts`, `classifiers`, `word_classifiers`, `expressions`, and `expression_examples`. These are source definitions, **not** evidence that the installed browser dictionary has been regenerated.

### Classifiers and lexical references

`classifiers` stores written forms, numeric Pinyin, source provenance, and an optional link to a `words` entry. `word_classifiers` links an attested classifier to a word and optionally one `word_senses` meaning. It also retains source ordering, original annotation, and optional usage note. A word classified with part of speech `classifier` does not itself establish which nouns it classifies. The generator must validate explicit CC-CEDICT `CL:` references; noun/classifier pairs must not be guessed from substring patterns. The importer has not yet populated these tables.

Existing `word_senses`, `sense_qualifiers`, `sense_relations`, and `sense_display` own lexical meaning and relationship data. Manual CC-CEDICT refinement happens in a separate session and will enter the regenerated dictionary through a validated lexical input contract. There is no `sense_curations` overlay, schema-version system, or migration layer. The generator will derive full-text search keys and canonical abbreviation groupings from authoritative lexical data; an `abbreviation_of` relation connects shortened to full form, not the reverse.

### Radicals, components, and strokes

`radicals` stores 214 Kangxi numbers. `radical_forms` preserves Unicode keys such as `90'` without collapsing variants and records the radical symbol and unified ideograph. `character_radicals` stores `kRSUnicode` assignments, exact Unicode source form keys, **signed** residual stroke counts (Unicode permits negative values), provenance, and potentially multiple analyses. `character_stroke_counts` stores Unihan total strokes separately. Character associations are limited to characters already present in the generated `characters` table, rather than claiming Unicode has no data for other CJK codepoints.

These are not etymological decompositions: `character_components` remains a separate graphical relation. `character_stroke_references` stores validated Hanzi Writer stroke paths and medians imported directly from the original per-character JSON files. It has a one-character primary key, a positive stroke count, paths/medians JSON and source attribution. Its glyph inventory is independent of `characters`: radicals and traditional glyphs can have references without appearing in dictionary vocabulary. This preserves geometry coverage without changing the vocabulary-derived character inventory. Unihan total strokes do not provide drawing geometry.

### Expressions and provenance

`proverbs` holds the approved supplied proverb corpus. Its columns are `proverb_id` (positive BIGINT primary key), `traditional` (nonempty text), `english_translation` (nonempty text), and `source_id` (foreign key to `data_sources`). Cleaned Chinese/English pairs are unique; different translations remain separate. IDs are snapshot-local and assigned in sorted Chinese/English order. This table does not require simplified Chinese, pinyin, HSK membership or a matching dictionary word.

`expressions` and `expression_examples` remain reserved for richer structured idiom/expression material. The two-column proverb corpus does not populate them. Do not infer chengyu status from four-character length or add invented examples. `data_sources` ties source-backed rows to input identity and licensing. Proverb source hashes identify the complete supplied CSV; the two source records distinguish Scarborough material from Wikisource text with supplied ChatGPT translations. See [sources](sources.md) for approvals and [regeneration](regeneration.md) for the Rust import pipeline.

### Pending checks

The Rust/SQL schema and input importer must still pass native DuckDB creation, full regeneration, read-only reopening, row counts, browser/WASM loading, and search benchmarking. Verify Unicode variants, supplementary-plane characters, multiple analyses, negative/zero residual strokes, and invalid classifier/sense foreign keys.

### Spatial character decomposition

`character_decompositions` stores the original token, composition kind, arity and source ID. `character_components` preserves ordered child tokens, including non-Unicode intermediate IDs. `hanzi_build_layouts` stores a validated two- or three-slot projection with glyphs and integer bounds in a 1000-unit coordinate system. Unsupported structures remain in the graph but have no exercise projection. Rectangles approximate spatial structure rather than stroke-level component geometry. The generated database and browser query layer must be upgraded together.

## Grammar catalogue (R718 WIP)

The generator imports 543 grammar catalogue entries directly from four normalized, checksum-pinned CSV files in `crates/zipeek-db-gen/data/grammar/`. `grammar_categories` contains 100 curriculum topics; `grammar_patterns` contains stable numeric IDs, labels, optional pattern pinyin, explanations and source references. `grammar_pattern_categories` joins patterns to topics. `grammar_pattern_relations` is reserved for explicitly authored related/prerequisite associations and is empty initially. Course examples remain in the separate 550-row `zipeek-pedagogy/data/grammar_lessons.csv` teaching source, not the dictionary. No HSK mapping is required. Pattern pinyin covers literal Hanzi in labels (517 entries); English-only rules have no pinyin. Draft transliterations were generated using ICU Han-Latin with contextual particle corrections and require linguistic review.

These tables participate in artifact copying and logical snapshot comparison. The browser grammar query verifies the installed catalogue against the offline course projection generated from the same CSV source before presenting it or selecting a seeded AI target. The course curriculum and synchronous persisted-session validation use the generated offline projection. The database is regenerated, not migrated.

## Taxonomy v3

The canonical vocabulary taxonomy is [`categories.csv`](../../../crates/zipeek-db-gen/data/categories.csv). Version 4 defines 573 categories, including 64 roots and all original 210 categories. `categories` stores explicit positive unique `id` (UINTEGER), stable `slug` (primary key), `label`, nullable numeric `parent_id`, `taxonomy_version`, `status` and `description`. `category_ancestry` is a recursive view exposing self and transitive ancestors by slug. Reference import and artifact publication insert parents before descendants at arbitrary depth. The existing `sense_categories` slug relationship remains until the separate canonical lexical schema revision. Historical source provenance is not rewritten. The generated database must be rebuilt and installed for the changed schema; no migration or dual reader is provided.

## Current canonical lexical schema (R742 source)

R742 WIP consolidates 48 physical tables to 40, merges lexical entry metadata, removes stored flattened English/POS and redundant lexical membership/display/proverb tables, retains search indexes, and extends batch 001 to 50 entries / 92 senses (162 unique source references). No new views or dependency changes. `lexical_entries` replaces `words` and `lexical_entry_details`; normalized lexical senses and their child tables replace legacy sense/display/qualifier/POS/category memberships. The separate proverb table is replaced by expression-kind filtering. Numeric and display pinyin remain available. Existing installed artifacts may not match the source; regenerate. The generator uses only compiled curated lexical input, while raw source datasets remain editorial references.
