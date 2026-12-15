# Representation-aware lexical search

DP7 separates searchable representations from displayed fields. Hiding a field in a presentation profile must not change search admission, result identity or lexical content. The current Mandarin implementation uses `BrowseField::WrittenForm`, `Transcription(TranscriptionSystem::Pinyin)`, and a meaning selector with explicit English language and matching mode, in addition to unified search. These are actual supported representations, not a claim of a second language product. The SQL candidate layer ranks each representation before grouping by canonical entry ID. The [query contract](../../dictionary-data/schema/queries.md) owns the SQL and pagination details.

## Pinyin sequence semantics

`zipeek-core::PinyinSearch` owns query normalization and the pronunciation matching contract, sharing the existing Pinyin letter decoder. Case, tone marks (including supported combining marks), numbered tones, `ü`, `u:` and `v` are normalized without changing answer-comparison or editorial identity semantics. Preserve explicit spaces, apostrophes and hyphens as syllable boundaries and parse digits as syllable terminators; neutral 0 and 5 are equivalent for search. Unmarked syllables accept any recorded tone or an unmarked value. Explicit tones match the corresponding recorded tone, never an arbitrary toneless alternative. Unmarked concatenated spelling remains ambiguous and uses the compact key; explicit boundaries disambiguate it. A separated token is kept as a unit rather than guessing additional syllable boundaries. Unknown or nonstandard readings may be searchable as literal compact spellings; do not invent missing phonology or tone data.

| Query | Pronunciation admission |
| --- | --- |
| `biao ge` | Complete ordered syllables of 表哥 and 表格, any recorded tones; followed by prefix and contiguous sequence matches |
| `biaoge` | Compact spelling match, with exact before prefix and substring |
| `biǎo gē`, `biǎogē`, `biao3 ge1`, `biao3ge1` | Complete specified tone sequence; excludes a conflicting tone from pronunciation admission |
| `biao3 ge` | First tone constrained, second unspecified |
| `biao g` | Final unmarked syllable completion, after complete-sequence matches |
| `xi an`, `xi'an` | Two specified syllables, not the single syllable `xian` |
| `xian` | Ambiguous compact spelling; both representations may match |
| `ma5`, `ma0` | Explicit neutral tone |

The dedicated Pinyin selector does not split a sequence into independent candidate tokens. Unified search also admits written and meaning candidates; homophones may share an exact rank and independently matched meaning entries can still appear. Explicit-tone conflicts are not treated as pronunciation matches. A user who needs strictly pronunciation-only results selects Pinyin. This distinction avoids silently discarding valid written or English search intent.

## Projection and execution

The generated `word_search_keys.pinyin_sequence` preserves the normalized numeric token sequence for each canonical or alternative form, alongside the existing compact keys. No new table, new index, identity migration or personal preference migration is required. Dictionary generation and artifact validation must include the new required column and exact projection content. Regenerate with `cargo make db-full`; old artifacts lack the required column. Regex patterns are generated exclusively from normalized ASCII letters and bounded tone tokens, passed as parameters; raw user patterns are not executed. Canonical IDs are deduplicated before count, relevance order, limit and offset. Studio and Browse consume the same ranked database query. Local filtering of already loaded collection entries uses the portable matcher but sees only available hydrated forms and meanings.

## Product capability and canonical cutover

The implemented selector distinguishes written form, transcription system, explanation language and retrieval mode. Future canonical form, script, pronunciation and sense projections under E5/E7 must provide typed searchable representations and language/product capability admission. Additional systems (Kana/Romaji, IPA, inflection, morphological root and graphic component searches) require real data and domain matching contracts; no inactive options are exposed. Product defaults, configurable ordering, coverage-aware filters, multi-language normalization and second-product acceptance remain open. Do not store executable SQL in presentation profiles or implement a separate plugin search engine. Ranking is independent of which fields the learner chooses to display.

## Acceptance

Portable normalization, native SQL fixture and generator projection tests are required, including exact, prefix, subsequence, final completion, conflicting tones, alternate-form deduplication, fallback rank, count and pagination. Browser Browse and Studio scenarios exercise the actual supplied CC-CEDICT entries 表哥 and 表格; run native and WASM acceptance with a regenerated dictionary and measure query latency on the full corpus. The current checkpoint is source WIP until those gates pass.
