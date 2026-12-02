# Canonical lexical protocol and editorial compiler

R736 introduced the typed lexical domain; R737 adds a strict Serde JSONL boundary, Prost wire codec and offline compiler. The existing DuckDB generator, installed dictionary and Browse remain unchanged. The domain types are independent of the raw wire representation. The checked-in wire structures match `crates/zipeek-data-protocol/proto/dictionary.proto`; Prost derives implement the binary codec without `build.rs`, `prost-build` or a runtime `protoc` requirement. Zero or unknown enum values, missing required references and noncanonical binary encodings are rejected. The compiler uses the current root dependency graph, including the existing CSV and SHA-256 packages for structural source verification. Rust compilation remains an acceptance gate.

## Identity and grammar

Positive u32 entry, globally unique sense, category, source-snapshot and snapshot-relative source-record IDs are permanent. Entry and sense IDs must not depend on batch order, Hanzi, pinyin or hashes. Allocate new IDs explicitly from `entry_id_high_water + 1` and `sense_id_high_water + 1`; advance the high-water values in `metadata.json` and keep every allocated ID either active or retired. Never reduce a high-water value or reuse retired IDs. The compiler checks the current ledger for gaps and collisions; preserving previous source checkpoints is required to detect historical ledger rollback. Homographs and distinct readings require manual adjudication. Alternative forms can carry a separate reading, HSK membership and restricted sense associations. An empty form sense list means all senses. Empty pinyin is permitted for symbols without a reading.

`GrammarPatternId` is a separate u32 because `data/grammar/patterns.csv` uses zero as a real pattern ID. The wire field has explicit presence. A grammar link belongs to a sense and records a catalogue ID, grammatical role and optional note. Links are editorial decisions, not matches of Hanzi in pattern labels. For example, 在 can link a locative preposition sense to pattern 9 and a progressive sense to pattern 234; pattern 51 is about 正在, not automatically every occurrence of 在. The current catalogue has 543 distinct IDs. The compiled envelope contains the exact ID inventory and its source SHA-256. A matching ID alone does not prove linguistic correctness. The category snapshot similarly contains all 573 taxonomy-v4 category definitions and the original CSV checksum; the CSV remains authoritative while the original sources are retained. The compiler checks both catalogue contents and original checksums by default.

## Lexical record contract

- Entry: stable positive ID, canonical simplified/traditional forms, numeric pinyin, expression kind and optional subtype, HSK memberships, frequency rank, alternative forms, literal gloss, origin, story, relations, source references and explicit `review_status` (`pending` or `reviewed`).
- Sense: stable globally unique ID, English glosses, optional English and Chinese explanatory definitions, grammatical classes, category IDs, usage qualifiers, regions, classifier references, grammar links, relations, examples, source references and usage note. Glosses are alternatives within a sense; distinguish separate meanings manually.
- HSK2 bands are numeric 1 to 6; HSK3 bands are 1 to 6 and grouped 7-9 encoded as 7. Missing membership is absent, not zero. Frequency rank is a source ranking, not a frequency count.
- Other enum values use snake_case JSON strings, e.g. `named_entity`, `proper_noun`, `figurative`, `literary`, `aspect_marker`. Semantic categories are numeric references, not grammatical or usage tags.
- Classifiers and other lexical relations reference an entry and optionally a sense belonging to it. An abbreviation may reference only relevant sense IDs. Cross-entry references must resolve within the current curated dataset; curate related entries together or defer unresolved associations until their targets are reviewed.
- A source reference uses a positive `snapshot_id` and a positive `record_id`, with optional `original_text`. R737 replaces the unused R736 free-text locator before any production binary exists. The record ID is a one-based ordinal within the exact checksum-pinned raw source, not an entry ID. Store optional original text only when appropriate under the source licence.
- Source metadata stores filename, checksum, record count, attribution, licence, licensing-review status and optional upstream reference once per source snapshot. Preserve the separate required complete third-party notices and licence texts after removal of raw inputs.
- JSONL records must use exact field names. Unknown fields, duplicate struct fields, invalid IDs and enum values fail deserialization. Optional fields and empty lists can be omitted. Each nonempty line is one complete lexical entry; no array wrapping, comments or blank lines. The reader reuses its line buffer and limits each line to 16 MiB, including the line ending. The compiler retains the typed dataset for whole-corpus validation and encoding; it is not constant-memory compilation of the full dictionary.

## Pinned source inventory and coverage

`crates/zipeek-data-compiler/data/metadata.json` contains the catalogue snapshots, identity ledger and five source snapshots. These are structural metadata, not curated dictionary entries. Source IDs and record counts at R737 are:

| Snapshot ID | File | Records | Record ID convention |
| --- | --- | ---: | --- |
| 1 | `cedict_ts.u8` | 125,492 | Nonblank, non-comment data lines in physical file order, excluding the header |
| 2 | `chinese_proverbs.csv` | 3,036 | Logical CSV data record order, excluding the header; include the empty historical placeholder |
| 3 | `成语及俗语词典.json` | 30,310 | Top-level JSON object member order as present in the pinned bytes, not sorted key order |
| 4 | `classifications/cc-cedict-2026-10-26-classified.json` | 199,699 | JSON array element order; historical gloss classification records, not current CC-CEDICT line numbers |
| 5 | `hsk-complete-a66fd30.json` | 11,494 | JSON array element order |

Total: 370,031 source records. Multiple sources may support one canonical entry; a single source record may contribute to several entries. No automatic merging, language classification, POS inference, HSK assignment, category assignment, translation correction or OCR correction is performed. Structural source counting does not constitute review.

An explicitly authored source reference counts as included evidence. A source record is reviewed for coverage only when every entry referencing it is marked reviewed. A record not used in the dictionary must have an explicitly authored omission in `omissions.jsonl`, e.g. `{"snapshot_id":2,"record_id":123,"reason":"Reviewed source record; explain the actual omission here"}` (illustration only). The compiler rejects duplicate omissions, out-of-range source records and a record that is both referenced and omitted. References, omissions, source inventories and retired IDs survive in the Protobuf envelope; no redundant included-record ledger needs to be edited. `audit` reports reviewed, pending, omitted and unaccounted counts, first pending/unaccounted ordinal for each source and next identity allocations. Review status and omission reasons are editorial assertions, not proof that a linguistic decision is correct.

The idiom source's redistribution rights are unresolved. The historical classification export declares CC BY-SA 4.0 but has not received separate redistribution review and is derived from the October snapshot. Both are marked `unverified` in initial metadata. CC-CEDICT, HSK and proverb status follow existing project decisions and notices. A final compilation refuses referenced content from any unverified source, incomplete coverage or pending entries. Do not change licence status without a documented decision. An explicit WIP compilation is not permission to distribute or install the resulting dataset.

## Editorial files and commands

The data directory contains `metadata.json` and numbered editorial files `001.jsonl`, `002.jsonl`, `003.jsonl`, etc. Each file holds up to 1,000 complete canonical entries; partial batches can span multiple review sessions. R740 begins `001.jsonl`. File names must be canonical sequential positive decimal numbers, padded to at least three digits. Batches cannot contain gaps, empty files or differently named JSONL files. `omissions.jsonl` is the single optional exception. Do not change the original source assets. When the authoritative catalogue changes, intentionally refresh its metadata snapshot and pin before compiling. No automatic semantic changes occur during refresh or compilation.

Run from the workspace root:

```powershell
cargo run --locked -p zipeek-data-compiler -- validate
cargo run --locked -p zipeek-data-compiler -- audit
cargo run --locked -p zipeek-data-compiler -- compile target/dictionary-wip.pb --wip
cargo run --locked -p zipeek-data-compiler -- inspect target/dictionary-wip.pb 1
cargo run --locked -p zipeek-data-compiler -- export target/dictionary-wip.pb target/lexical-export
cargo run --locked -p zipeek-data-compiler -- compile target/dictionary-recompiled.pb --data target/lexical-export --wip
```

The WIP compile commands require at least one curated entry; R737 intentionally has none. `compile OUTPUT.pb` without `--wip` is the final publication gate. The eventual target is `crates/zipeek-data-compiler/data/dictionary.pb` after complete review and licensing acceptance. `validate`, `audit` and `compile` default to the compiler data directory and sibling db-gen source directory, support explicit `--data DIR` and `--source-root DIR`, and reverify source bytes, counts, categories and grammar. `--offline` explicitly skips raw-source checks, retaining structural, identity, coverage and licence gates; only use it when the pinned original files are no longer available or for offline round-trip verification. It does not prove source provenance. `export INPUT.pb NEW_DIRECTORY` restores the metadata and 1,000-entry numbered batches, plus explicit omissions where present. `inspect INPUT.pb [ENTRY_ID]` shows an audit summary or a single lexical entry. Compilation and export refuse existing outputs; an interrupted write can leave an incomplete new output, which must be removed explicitly after inspection. Keep WIP artifacts outside the canonical data directory. Back up manual data before installing source checkpoints; the native unpacker does not remove obsolete data files absent from an archive.

Canonical encoding sorts the top-level entry, category, source, grammar ID, retired ID and omission collections. Sense order and other editorially ordered lists are preserved. The binary decoder rejects unknown/noncanonical wire data rather than silently losing fields. The compiler's synthetic round-trip tests cover JSONL export/recompile and byte-identical output, missing and zero grammar IDs, strict JSONL, source counts, omissions, identity validation and publication gating. Those Rust tests must be executed locally; R737's available Protoc descriptor and Python wire tests are not Rust codec or compiler execution.

## Final migration

Only after full source coverage, verified manual review, licensing clearance, native Rust checks and lossless export/reimport can the generated Protobuf replace the temporary JSONL and metadata. Keep the required licence/attribution notices. Database integration is a separate approved task; it must reject incomplete or unapproved compiled content, regenerate the DuckDB artifact through the established generator, and verify queries and installation before removing superseded source assets. R737 does not change db-gen, the runtime schema or any lexical source data.

## R740 editorial checkpoint

`001.jsonl` contains 32 entries, 72 senses and 124 distinct referenced source records (33 CC-CEDICT, 1 proverb, 1 idiom, 81 historical classifications, 8 HSK). Entry and sense high-water values are 32 and 72. Resume new identity allocation at 33 and 73. First unaccounted CC-CEDICT record: 16 (95后); subsequent record 18 (A) is also unaccounted. Source order is a review queue, not an identity scheme. Review related entries out of order when necessary and check existing IDs before adding duplicates. Historical classification references record evidence examined, not automatic acceptance of its labels. No unverified idiom prose is copied into the curated record.

Two entries remain pending: the proverb 成人不自在，自在不成人 (candidate from the unverified historical OCR record) and 盘 (HSK includes the gloss "to build", absent from the current CC-CEDICT record). Do not publish either as fully reviewed. All other entries are an initial manual editorial pass, open to correction during subsequent reconciliation. B超 is a restricted abbreviation of B型超声; 88 is a variant of the farewell reading of 拜拜, not the worship reading. 菜 links to actual classifier senses of 棵, 样, 道 and 盘; 道 links to 条 and 股. 在 has distinct locative, prepositional and progressive senses with manually assigned grammar IDs. Source pins and database schema are unchanged. No Protobuf binary was produced in this environment.
