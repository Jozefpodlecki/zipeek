# Dictionary queries

Runtime-dependent typed query execution lives in `crates/zipeek-services/src/dictionary/`, with reusable dictionary SQL and Practice vocabulary query builders in `zipeek-db`. The dictionary remains read-only.

## Browse

`browse_queries.rs` builds a parameterized filter and separate count query. English search joins the generated `fts_main_word_search_documents.match_bm25` index; regular English search also matches individual gloss substrings. Written-form and pinyin matching use `word_search_keys`, including alternative forms. FTS-only mode requires a BM25 match. Canonical IDs prevent multiple matched forms from duplicating entries. Requests are limited to 128 text characters and 1-100 results; the interface uses ten results per page.

HSK filters use the selected curriculum column. POS and category filters use normalized sense relationships. Category ancestry includes descendants. Filters are OR within each code list and AND across dimensions. Current queries may match different senses across dimensions; sense-specific practice selection remains unfinished.

## Practice

`practice_filter_queries.rs` implements eligibility, counts, category suggestions and vocabulary pools. It queries canonical entries and normalized lexical data, then constructs the existing entry-level vocabulary payload. No new practice-specific SQL views exist. Match and other round-generation rules are defined in [round generation](../../games/round-generation.md) and [vocabulary selection](../vocabulary/vocabulary-selection.md).

## Verification

Verify English relevance, simplified and traditional forms, abbreviations, pinyin normalization, nested category filtering and exact pagination in the browser. A successful native artifact build does not verify DuckDB-WASM query behavior. The corpus is still partial, and performance should be measured against representative data before changing indexes or adding materialized read models.

## Full-text search readiness and freshness

Persisted FTS index tables are separate from the native extension binary. Both desktop and browser readiness probe the existing BM25 macro. The dirty-entry fallback remains in use for entries changed after index generation. The debug desktop DuckDB diagnostics can request an explicit transactional index rebuild; dirty markers are cleared only after the replacement passes validation. Native execution remains to be verified.
