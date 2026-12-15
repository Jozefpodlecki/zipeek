# Dictionary queries

Runtime-dependent typed query execution lives in `crates/zipeek-services/src/dictionary/`, with reusable dictionary SQL and Practice vocabulary query builders in `zipeek-db`. The dictionary remains read-only.

## Browse

`repository/search/query.rs` builds a parameterized filter and separate count query using candidate SQL owned by `zipeek-db`. English relevance uses the existing `fts_main_word_search_documents.match_bm25` macro with a directly bound VARCHAR parameter in a materialized score relation. Dirty entries are excluded from indexed results and matched separately against their current document tokens; the fallback score remains 1.0. Regular English search emits substring candidates from the materialised `word_english_glosses` projection; exact and prefix ranking use that same projection. Unified search adds Hanzi and Pinyin candidates from `word_search_keys`, including alternative forms. The independent branches are combined with UNION ALL and grouped by canonical ID, keeping the maximum non-null relevance score. FTS-only mode requires an indexed or dirty-token match. Existing lexical filters, ranking, counts, and pagination are retained; the selected page returns ranked canonical IDs. A separate parameterized query joins those IDs and their explicit ordinal to `lexical_entries` and `word_summaries`, returning display-ready results in the same order. The repository checks result identity, count and order. The count query remains independent for Browse. No early per-branch result limits are imposed. Requests are limited to 128 text characters and 1-100 results; the interface uses ten results per page.

Dictionary generation materialises all-sense meanings, first non-null meanings, distinct part-of-speech codes and lowercase individual glosses. Shared word projection and first-meaning eligibility consume the materialised rows rather than aggregating senses and glosses on each request. The canonical sense-specific detail queries remain unchanged. The native debug refinement transaction refreshes the affected entry's derived rows and the current FTS document together.

The FTS index and stopword policy remain unchanged. The two-query execution boundary prevents word hydration from being folded into the candidate plan but does not guarantee an efficient BM25 plan; the candidate query still combines independently produced FTS, gloss, and written-form matches. Compare estimated plans in Explain only mode before executing expensive searches. Scoped native query interruption, deadlines and obsolete-request rejection are implemented in source; native runtime acceptance and standalone FTS benchmarking remain outstanding. See [interactive native dictionary requests](db.md#interactive-native-dictionary-requests). Regenerate and install the current schema; the physical dictionary schema version is always 1 during development.

HSK filters use the selected framework level through the derived lexical proficiency projection; entry hydration derives the existing typed HSK values from canonical assignments. POS and category filters use normalized sense relationships. Category ancestry includes descendants. Filters are OR within each code list and AND across dimensions. Current queries may match different senses across dimensions; sense-specific practice selection remains unfinished.

## Practice

`practice_filter_queries.rs` implements eligibility, counts, category suggestions and vocabulary pools. It queries canonical entries and normalized lexical data, then constructs the existing entry-level vocabulary payload. No new practice-specific SQL views exist. Match and other round-generation rules are defined in [round generation](../../games/round-generation.md) and [vocabulary selection](../vocabulary/vocabulary-selection.md).

## Verification

Verify English relevance, simplified and traditional forms, abbreviations, pinyin normalization, nested category filtering and exact pagination in the browser. A successful native artifact build does not verify DuckDB-WASM query behavior. The corpus is still partial, and performance should be measured against representative data before further index changes. Measure candidate retrieval separately from summary hydration, including exact ordering, peak memory and queue wait.

## Full-text search readiness and freshness

Persisted FTS index tables are separate from the native extension binary. Both desktop and browser readiness probe the existing BM25 macro. The dirty-entry fallback remains in use for entries changed after index generation. The debug desktop DuckDB diagnostics can request an explicit transactional index rebuild; dirty markers are cleared only after the replacement passes validation. Native execution remains to be verified.
