# Classifier source catalogue

This is the reproducible CSV evidence layer for Mandarin classifiers (量词), derived from the **pinned** CC-CEDICT snapshot `crates/zipeek-db-gen/data/cedict_ts.u8`, not from the historical October classification export.

- `classifiers.csv`: one row per distinct simplified/traditional/normalized-numbered-Pinyin triple. The count is the number of source annotation items, not the number of distinct senses or approved noun relationships.
- `associations.csv`: one row per explicit `CL:` item. Positive source ordinals omit headers and blank lines, using the compiler's source identity convention. Gloss, annotation and classifier indices are zero-based. `record` scope denotes a standalone annotation; `gloss` scope denotes an inline parenthesized annotation. `source_gloss` and `annotation` preserve upstream wording. The column prefix `noun_` is historical terminology for the quantified target; some upstream annotations refer to actions or other non-nominal senses.
- `metadata.json`: extraction version, source identity, actual raw-byte digest at extraction, counts, license and attribution. Raw digest differences caused by line-ending normalization do not replace the semantic row-comparison check.

The current source-derived snapshot contains 147 classifier spelling/reading triples and 2,074 annotation items across 1,538 records, including standalone and gloss-local forms. These are source assertions, **not reviewed lexical sense assignments**. Do not edit these generated source tables to add unsupported claims. Use the editable, digest-bound `review.csv` created by `cargo make db-classifiers-review` for editorial additions and imported AI proposals. See [classifier workflow](../../../../docs/dictionary-data/vocabulary/classifiers.md).

## Attribution and license

This source-derived data is distributed under [Creative Commons Attribution-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/), not the application code license. CC-CEDICT community; MDBG; CEDICT copyright Paul Andrew Denisowski (1997, 1998). Upstream: https://cc-cedict.org/ and https://www.mdbg.net/chinese/dictionary?page=cc-cedict. The original notice and license are retained in `crates/zipeek-db-gen/data/ATTRIBUTION.md` and `CC-BY-SA-4.0.txt`. The extraction separates source annotation items, records ordinal positions, and normalizes numeric Pinyin; source glosses and original annotation tokens are retained.
