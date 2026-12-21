# Canonical lexical protocol and editorial compiler

The typed lexical domain, strict Serde JSONL reader and Prost wire codec are implemented in `zipeek-data-protocol` and `zipeek-data-compiler`. The native database generator consumes the compiled dictionary. The checked-in wire types match `crates/zipeek-data-protocol/proto/dictionary.proto`; Prost derives provide the codec without a build script or runtime protoc. The decoder and validator reject invalid identities, references, enum values and noncanonical encodings.

## Identity and grammar

Positive u32 entry, globally unique sense, category, source-snapshot and snapshot-relative source-record IDs are permanent. Entry and sense IDs must not depend on batch order, Hanzi, pinyin or hashes. Allocate new IDs explicitly from `entry_id_high_water + 1` and `sense_id_high_water + 1`; advance the high-water values in `metadata.json` and keep every allocated ID either active or retired. Never reduce a high-water value or reuse retired IDs. The compiler checks the current ledger for gaps and collisions; preserving previous source checkpoints is required to detect historical ledger rollback. Homographs and distinct readings require manual adjudication. Alternative forms can carry a separate reading, HSK membership and restricted sense associations. An empty form sense list means all senses. Empty pinyin is permitted for symbols without a reading.

`GrammarPatternId` is a separate u32 because `data/grammar/patterns.csv` uses zero as a real pattern ID. The wire field has explicit presence. A grammar link belongs to a sense and records a catalogue ID, grammatical role and optional note. Links are editorial decisions, not matches of Hanzi in pattern labels. For example, 在 can link a locative preposition sense to pattern 9 and a progressive sense to pattern 234; pattern 51 is about 正在, not automatically every occurrence of 在. The current catalogue has 543 distinct IDs. The compiled envelope contains the exact ID inventory and its source SHA-256. A matching ID alone does not prove linguistic correctness. The category snapshot similarly contains all 700 taxonomy-v4 category definitions and the original CSV checksum; the CSV remains authoritative while the original sources are retained. The compiler checks category definitions and grammar ID inventory by default. The compiler treats original checksums as informational provenance. The generator lexical catalogue check compares the vocabulary-category checksum and taxonomy version, not the compiled grammar checksum.

## Shared example sentences

Lexical protocol version 2 adds a separate positive `ExampleSentenceId` ledger (`sentence_id_high_water` and `retired_sentence_ids`). Sentence IDs are allocated on editorial acceptance and never reused. `example_sentences.jsonl` stores one sentence per line. Its `content` retains the existing `UsageExample` payload (`chinese`, optional `english` and numeric `pinyin`, source references); the envelope adds stable `id`, optional `traditional`, `source_kind`, optional `model_provenance` (`provider`, `model`) and `review_status`. This is the sole canonical example store. Nested sense examples are removed; obsolete representations are rejected.

`entry_example_sentences.jsonl` stores explicit `entry_id`, `sentence_id`, optional stable `sense_id`, and positive `display_order`. Both entry-level and sense-specific duplicate associations are rejected. Orders are unique within each entry, sense ownership is validated, and every active sentence must have at least one association. One sentence can demonstrate several entries/senses without copying content. Substring occurrence does not create associations; content equality does not merge distinct identities or interpretations. Canonical encoding sorts sentences by ID and links by entry, order, sentence and sense.

Pending source material can preserve missing reading, translation or traditional text; reviewed sentences require all three. Source-attested sentences require lexical source evidence and cannot carry model provenance. AI-generated sentences require model provenance and cannot claim lexical source evidence. Structural checks do not establish linguistic quality or actual source attestation; acceptance must inspect the referenced records. Missing examples are reported separately and do not invalidate entries. Pending sentences block publication. Three examples is an editorial/display policy, not a storage constraint.

## Lexical record contract

- Entry: stable positive ID, canonical simplified/traditional forms, numeric pinyin, expression kind and optional subtype, HSK memberships, frequency rank, alternative forms, literal gloss, origin, story, relations, source references and explicit `review_status` (`pending` or `reviewed`).
- Sense: stable globally unique ID, English glosses, optional English and Chinese explanatory definitions, grammatical classes, category IDs, usage qualifiers, regions, classifier references, grammar links, relations, source references and usage note. Example associations refer to stable sense identities through the shared sentence sidecar. Glosses are alternatives within a sense; distinguish separate meanings manually.
- HSK2 bands are numeric 1 to 6; HSK3 bands are 1 to 6 and grouped 7-9 encoded as 7. Missing membership is absent, not zero. Frequency rank is a source ranking, not a frequency count.
- Other enum values use snake_case JSON strings, e.g. `named_entity`, `proper_noun`, `figurative`, `literary`, `aspect_marker`. Semantic categories are numeric references, not grammatical or usage tags.
- Classifiers and other lexical relations reference an entry and optionally a sense belonging to it. An abbreviation may reference only relevant sense IDs. Cross-entry references must resolve within the current curated dataset; curate related entries together or defer unresolved associations until their targets are reviewed.
- A source reference uses a positive `snapshot_id` and a positive `record_id`, with optional `original_text`. The record ID is a one-based ordinal within the registered raw source snapshot, not an entry ID. Store optional original text only when appropriate under the source licence.
- Source metadata stores filename, checksum, record count, attribution, licence, licensing-review status and optional upstream reference once per source snapshot. Preserve the separate required complete third-party notices and licence texts after removal of raw inputs.
- JSONL records must use exact field names. Unknown fields, duplicate struct fields, invalid IDs and enum values fail deserialization. Optional fields and empty lists can be omitted. Each nonempty line is one complete lexical entry; no array wrapping, comments or blank lines. The reader reuses its line buffer and limits each line to 16 MiB, including the line ending. The compiler retains the typed dataset for whole-corpus validation and encoding; it is not constant-memory compilation of the full dictionary.

## Pinned source inventory and coverage

`crates/zipeek-data-compiler/data/metadata.json` contains the catalogue snapshots, identity ledger and four source snapshots. These are structural metadata, not curated dictionary entries. Source IDs and record counts are:

| Snapshot ID | File | Records | Record ID convention |
| --- | --- | ---: | --- |
| 1 | `cedict_ts.u8` | 125,568 | Nonblank, non-comment data lines in physical file order, excluding the header |
| 2 | `chinese_proverbs.csv` | 3,036 | Logical CSV data record order, excluding the header; include the empty historical placeholder |
| 3 | `chinese_idioms_and_sayings.json` | 30,310 | Top-level JSON object member order in the registered snapshot, not sorted key order |
| 5 | `hsk-complete-a66fd30.json` | 11,494 | JSON array element order |

Snapshot 5 keeps this canonical filename; the physical input is stored in `hsk-complete/` under the generator data directory.

Total: 170,408 source records. Multiple sources may support one canonical entry; a single source record may contribute to several entries. The editorial compiler does not automatically perform these semantic decisions. The separate database generator does perform runtime ingestion and reconciliation, including supplementary HSK matching; see [identity and ingestion boundaries](lexical-identity-ingestion.md). Structural source counting does not constitute review.

An explicitly authored source reference counts as included evidence. A source record is reviewed for coverage only when every entry referencing it is marked reviewed. A record not used in the dictionary must have an explicitly authored omission in `omissions.jsonl`, e.g. `{"snapshot_id":2,"record_id":123,"reason":"Reviewed source record; explain the actual omission here"}` (illustration only). The compiler rejects duplicate omissions, out-of-range source records and a record that is both referenced and omitted. References, omissions, source inventories and retired IDs survive in the Protobuf envelope; no redundant included-record ledger needs to be edited. `audit` reports reviewed, pending, omitted and unaccounted counts, first pending/unaccounted ordinal for each source and next identity allocations. Review status and omission reasons are editorial assertions, not proof that a linguistic decision is correct.

The idiom source's redistribution rights are unresolved. It remains marked `unverified` in metadata. CC-CEDICT, HSK and proverb status follow existing project decisions and notices. A final compilation refuses referenced content from any unverified source, incomplete coverage or pending entries. Do not change licence status without a documented decision. An explicit WIP compilation permits development generation, not public redistribution.

## Editorial files and commands

The data directory contains `metadata.json` and numbered editorial files `001.jsonl`, `002.jsonl`, `003.jsonl`, etc. Each file holds up to 10,000 complete canonical entries; partial batches can span multiple review sessions. File names must be canonical sequential positive decimal numbers, padded to at least three digits. Batches cannot contain gaps, empty files or differently named JSONL files. Optional named exceptions are `omissions.jsonl`, `example_sentences.jsonl` and `entry_example_sentences.jsonl`; metadata cannot contain their record collections. Export restores nonempty sidecars. Do not change original source assets. Catalogue updates intentionally refresh the metadata pin; ordinary compilation makes no semantic changes.

Run from the workspace root:

```powershell
cargo run -p zipeek-data-compiler -- validate
cargo run -p zipeek-data-compiler -- audit
cargo run -p zipeek-data-compiler -- compile target/dictionary-wip.pb --wip
cargo run -p zipeek-data-compiler -- inspect target/dictionary-wip.pb 1
cargo run -p zipeek-data-compiler -- export target/dictionary-wip.pb target/lexical-export
cargo run -p zipeek-data-compiler -- compile target/dictionary-recompiled.pb --data target/lexical-export --wip
```

The WIP compile commands require at least one curated entry. `compile OUTPUT.pb` without `--wip` is the final publication gate. The eventual target is `crates/zipeek-data-compiler/data/dictionary.pb` after complete review and licensing acceptance. `validate`, `audit` and `compile` default to the compiler data directory and sibling db-gen source directory, support explicit `--data DIR` and `--source-root DIR`, and re-read source bytes and verify record counts, category definitions and grammar ID inventory (not raw-source SHA-256 equality). `--offline` explicitly skips raw-source checks, retaining structural, identity, coverage and licence gates; only use it when the pinned original files are no longer available or for offline round-trip verification. It does not prove source provenance. `export INPUT.pb NEW_DIRECTORY` restores the metadata and 10,000-entry numbered batches, plus explicit omissions where present. `inspect INPUT.pb [ENTRY_ID]` shows an audit summary or a single lexical entry. Compilation replaces the existing Protobuf artifact after writing and synchronizing a temporary sibling file. Export still refuses an existing output directory. An interrupted compile may leave a temporary file, but does not truncate the existing artifact. Keep WIP artifacts outside the canonical data directory. Back up manual data before installing source checkpoints; the native unpacker does not remove obsolete data files absent from an archive.

Canonical encoding sorts the top-level entry, category, source, grammar ID, retired ID and omission collections. Sense order and other editorially ordered lists are preserved. The binary decoder rejects unknown/noncanonical wire data rather than silently losing fields. The compiler's synthetic round-trip tests cover JSONL export/recompile and byte-identical output, missing and zero grammar IDs, strict JSONL, source counts, omissions, identity validation and publication gating. Execute those tests locally to verify changes.

## Final storage

Detached refinement candidates use the same mandatory lexical invariants and reserved identity high-water marks, with independent pending/partial/complete enrichment state outside canonical entry rows. Their incremental numbered JSONL journal is not installed canonical data. Explicit reviewed-prefix export rejects pending enrichment, preserves existing data and emits unresolved identity-review mappings for fresh-corpus replacement. Neither a candidate ID nor a mapping suggestion authorizes changing personal references. See [compiler architecture](../../architecture/modules/data-compiler.md).

Once coverage is complete, pending reviews and source licensing are resolved, and lossless round-trip checks pass, retain the compiled Protobuf as the canonical repository dataset. Remove temporary JSONL only after verifying export can restore it. The generator already reads Protobuf and accepts partial curated data during development. Retain original source files during the ongoing manual review and preserve required attribution notices.

## Vocabulary difficulty input binding (R843 WIP)

Difficulty assessments carry optional `input_sha256` in JSON and Protobuf tag 10. The shared vocabulary context includes normalized lexical evidence, exact sense selection and the pinned methodology. Detached compiler and native inference use the same fingerprint contract. Unbound older assessments are retained as unbound, not assigned fabricated fingerprints. Interchange remains version 2.

## Identity ownership

The [lexical identity ownership inventory](lexical-identity-ownership.md) records current allocation, form ordinals, sense ownership, source evidence and the coordinated replacement map. It does not activate canonical form identities or rebuild reconciliation.
