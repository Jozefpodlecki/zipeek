# Sources

Pinned primary HSK vocabulary and CC-CEDICT fallback **and supplemental reading expansion**, licensing and provenance. Part of the [database documentation](db.md). Approved source selection
in [D16](../../project-management/decisions/database-and-artifacts.md#d16-primary-import-and-ids);
licensing policy in [D06](../../project-management/decisions/database-and-artifacts.md#d06-sources-and-licensing).

## Primary: pinned HSK vocabulary snapshot

Use [jelleverheyen/hsk-vocabulary](https://github.com/jelleverheyen/hsk-vocabulary)
`complete.json` as the HSK source for forms, levels, PoS, frequency, pinyin and English. The current generator also parses CC-CEDICT for gloss fallback, valid extra readings and explicit character pronunciations; it does not import every raw CC-CEDICT entry indiscriminately. Do not import superseded leonsilicon packages.

Pinned commit: **`a66fd30b9580da2c2af7eb19e4b9d8099a29c061`** (2025-02-28).
Use the [immutable JSON URL](https://raw.githubusercontent.com/jelleverheyen/hsk-vocabulary/a66fd30b9580da2c2af7eb19e4b9d8099a29c061/complete.json),
not a moving branch URL. Audit on 2026-10-26 found 11,494 entries and 12,655 forms,
with no missing display/numeric pinyin at the form level. These are source counts,
not an already-generated database. Case-sensitive reading-key grouping yields
12,188 distinct `(simplified, numeric_pinyin)` keys; 394 keys have repeated forms.

The pinned [LICENSE](https://github.com/jelleverheyen/hsk-vocabulary/blob/a66fd30b9580da2c2af7eb19e4b9d8099a29c061/LICENSE)
declares MIT with a 2023 Yanis Zafirópulos notice; its README carries a 2025 notice.
Retain the supplied copyright and permission notices when distributing data.
The [source README](https://github.com/jelleverheyen/hsk-vocabulary/blob/a66fd30b9580da2c2af7eb19e4b9d8099a29c061/README.md)
also attributes dictionary definitions to CC-CEDICT, so the repository's MIT
declaration does not erase upstream data provenance. Preserve CC-CEDICT attribution
and applicable upstream notices alongside the dataset's MIT notice. Record actual input checksums and transformations in the generator provenance.

The earlier missing-license audit of leonsilicon HSK packages remains in COMPLETED
history. Those packages are no longer selected, so that package-specific blocker
does not apply to this import plan. Do not fetch or redistribute them as substitutes.

## CC-CEDICT licensing and attribution

The [CC-CEDICT download page](https://cc-cedict.org/editor/editor.php?handler=Download)
declares [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) and
recommends verified releases from
[MDBG](https://www.mdbg.net/chinese/dictionary?page=cc-cedict). D21 approved the
A24 snapshot and its notices; A25 preserves those input bytes and provenance in
`crates/zipeek-db-gen/data`. The verified files are part of the generator source workflow and are imported into the checked-in expanded dictionary. Preserve exact licenses and source bytes.

The user reported an older homepage/download discrepancy of 3.0 versus 4.0; on
2026-10-26 the [homepage](https://cc-cedict.org/wiki/) also declared 4.0. Preserve
the historical note and do not relabel an older snapshot whose terms differ.

Required attribution in README and the visible site footer remains:

> Chinese dictionary data from CC-CEDICT ([cc-cedict.org](https://cc-cedict.org/)), licensed CC BY-SA 4.0.

Retain the primary dataset's MIT notice as well as applicable CC-CEDICT notices.
The approved derived-data distribution policy remains CC BY-SA 4.0 for the
generated database containing CC-CEDICT-derived content, with transformations
documented. Application code retains its own licence. Source selection does not
replace checking the actual notices and upstream provenance of acquired inputs.
README credits are documented; the visible footer is implemented in `AppFooter`.

## Accepted fallback snapshot (D21)

Downloaded from the official
[MDBG release link](https://www.mdbg.net/chinese/export/cedict/cedict_1_0_ts_utf-8_mdbg.txt.gz)
on 2026-10-26 at 14:47:06 UTC, into temporary audit storage only. The release
page and file header agree on 125,320 entries and publication timestamp
`2026-10-26T02:33:39Z` (header epoch 1792982019), format version 1/subversion 0,
traditional/simplified UTF-8. The header identifies MDBG, CC BY-SA 4.0, and the
original CEDICT copyright of Paul Andrew Denisowski (1997, 1998). The
[official release page](https://www.mdbg.net/chinese/dictionary?page=cc-cedict)
and [CC-CEDICT download page](https://cc-cedict.org/editor/editor.php?handler=Download)
support that provenance; the actual downloaded header was also inspected.

| Input bytes | Size | SHA-256 |
| --- | --- | --- |
| Official gzip archive | 3,982,067 | `bf50c9b8944fb6dce62c1dc3923d189ce11957c97e7ccda8dcb8435bb079b060` |
| Decompressed CC-CEDICT text | 9,868,269 | `3d8967fe566bc23a74f8ba008d38ac83269a8c7550bd7dc48218fc9bdf284885` |
| Existing D16 primary complete.json commit a66fd30 | 9,668,204 | `fc474be223d2196b13bfc7c13e10054f1793c2f840eb1287dfc9620fa0d507d2` |

Python hashlib and PowerShell Get-FileHash independently agreed on all three
hashes. Gzip decompression and strict UTF-8 decoding passed. Counting nonempty,
noncomment dictionary rows gives 125,320, matching the header; this is not a
count of imported fallback rows or generated words. The fallback text has CRLF
line endings and no UTF-8 BOM; preserve those bytes if pinning its checksum.

The official download URL is moving, not immutable. D21/A25 preserve the exact
uncompressed text as `crates/zipeek-db-gen/data/cc-cedict-2026-10-26.u8` and the pinned
primary JSON as `crates/zipeek-db-gen/data/hsk-complete-a66fd30.json`, with
path/URL/date/size/SHA-256, notices and transformations recorded in
`crates/zipeek-db-gen/data/MANIFEST.toml`. Path-specific `.gitattributes` entries with
`-text` prevent Git changing input bytes. The complete fallback header, primary
MIT notice/source README and full CC BY-SA 4.0 licence are preserved beside the
inputs, with `ATTRIBUTION.md` and manifest checksums. These are working-tree
inputs for review, not web assets or a committed/generated DuckDB database. The
Rust preparation pipeline now loads this manifest, validates its policy, and
verifies every source and notice before exposing their bytes for parsing.

The accepted source-preservation choice matters: a checksum identifies bytes
but cannot make a moving URL reproduce them later. Subsequent acquisition must
reject differing bytes; reuse the approved preserved snapshot rather than
silently updating to the newest export. Manual source acquisition/decompression
is separate from the offline generator, which now verifies every declared input
and notice before any source parser can receive the retained bytes. No dataset
is added to app assets automatically; generation stays manual.

## Current CC-CEDICT source (R733)

The preceding October snapshot details are historical. The canonical fallback is now `crates/zipeek-db-gen/data/cedict_ts.u8`, published 2026-11-29T02:31:55Z, with 125,492 dictionary entries. Its exact supplied bytes are pinned in the manifest; retrieval date and compressed archive hash are unknown. The old classification export remains historical and fails the source checksum check until replaced. Existing generated web database metadata is not rewritten by this source update.

## Excluded sources

Do not use Wiktionary, the noncommercial Anki deck, or the superseded leonsilicon
packages. No additional data source or runtime dependency is installed by D16.

## Related

- Import rules applied to these sources: [import-rules.md](import-rules.md).
- PoS mapping applied during import: [pos-mapping.md](pos-mapping.md).
- Dependency pins used with these sources: [generator-deps.md](generator-deps.md).
## Unicode radical and stroke-count sources

The generator uses pinned Unicode 17.0.0 inputs under `crates/zipeek-db-gen/data/unicode/17.0.0/`, recorded with size, SHA-256, and notices in the existing `MANIFEST.toml` workflow. The repository-root `unicode/` directory also retains the user-provided original files, but **generator manifest files are the actual inputs**. Do not download the latest moving release during regeneration.

| File | Official source | Role |
| --- | --- | --- |
| `CJKRadicals.txt` | https://www.unicode.org/Public/17.0.0/ucd/CJKRadicals.txt | Kangxi radical numbers, symbols, unified ideographs, variant identifiers |
| `Unihan.zip` | https://www.unicode.org/Public/17.0.0/ucd/Unihan.zip | `kRSUnicode` assignments and `kTotalStrokes`, via `Unihan_IRGSources.txt` |
| `LICENSE.txt` | https://www.unicode.org/license.txt | Required Unicode copyright and permission notice |

Keep the Unicode 17.0.0 files and its licensing notice with regenerated data as required. The importer verifies the ZIP before opening its named member. Do not confuse residual strokes in `kRSUnicode` with `kTotalStrokes`, and do not treat Unicode radical-stroke analysis as etymology.

## Classifier, component, and expression source policy

The first planned classifier source is the existing pinned CC-CEDICT corpus. Only explicitly attested noun/classifier links may be imported after a validated `CL:` reader is implemented. The classifier schema exists but no classifier import is complete; part of speech alone does not supply associations.

An optional source for future evaluation is [LinZi open data](https://www.linzi.app/data/), which advertises classifier/noun associations. **It is not approved or incorporated**; inspect the exact downloadable file, provenance, and CC BY-SA 4.0 obligations before pinning it.

Hanzi Writer Data revision `68d10a4b21150cae5e1ebbd223eed289cf32d90c` remains the approved geometry source. `hanzi-writer-source/source.json` pins all 9,574 original character paths, byte counts and SHA-256 checksums, and is itself pinned in `MANIFEST.toml`. `cargo make prepare-hanzi` acquires the pinned Git commit and tree with a blob filter, then fetches only missing indexed blobs in batches of up to 512 into the bare `hanzi-writer-source/cache.git` object store. Import streams cached objects, verifies every original byte sequence, and retains paths, medians and stroke order while omitting unused metadata. The original `ARPHICPL.TXT` remains pinned and distributed. No individual character JSON files or web JSON bundle are created.

[Make Me a Hanzi](https://github.com/skishore/makemeahanzi) also offers a separate decomposition dictionary with LGPL-3.0-or-later terms. It is not an approved input. CJK Decomposition is approved for acquisition and import under its Apache-2.0 option; CJKVI IDS remains unapproved. Manual CC-CEDICT lexical curation remains separate from automated semantic rewriting.

## Approved supplied proverb corpus (2026-11-29)

The user approved importing `crates/zipeek-db-gen/data/chinese_proverbs.csv` into `proverbs`. The checksum-pinned input has 3,036 records: 2,720 Scarborough 1875 records (one empty printed-number placeholder) and 316 Wikisource selections with supplied ChatGPT English translations. Only `traditional_chinese` and `english_translation` supply content; `source_title` is read solely to choose attribution. Other review, page, OCR and comparison fields remain in the original source file.

The source notice is [PROVERBS-NOTICE.md](../../../crates/zipeek-db-gen/data/PROVERBS-NOTICE.md). Keep it and the existing CC BY-SA 4.0 licence with generated and installed artifacts. The [Wikisource revision](https://zh.wikisource.org/w/index.php?title=增廣昔時賢文&oldid=2680361) identifies the historical text as public domain and credits site text under CC BY-SA 4.0. [Scarborough scan identity](https://archive.org/details/cu31924023892981) is recorded from the supplied CSV; the scan metadata could not be independently retrieved during implementation. No ChatGPT translation is attributed to Scarborough.

Refinement is mechanical: collapse whitespace and remove standalone `Lit.` labels with an optional colon or the observed semicolon variant, preserving the literal translation. Omit fully empty records; reject partial/malformed records and unknown source titles. Deduplicate identical cleaned pairs, retaining the first source occurrence; preserve distinct translations. Uncertain Chinese, historical wording and OCR-damaged English are not automatically corrected. Imported rows are not editorially verified material or approved assessment answers.

### CJK Decomposition (approved WIP)

Acquire [CJK Decomposition](https://github.com/amake/cjk-decomp) with `cargo make prepare-decompositions`. The CLI resolves the archived master branch once (or accepts an explicit full revision), preserves original Git blob bytes, and records the commit, corpus and notice checksums in `data/cjk-decomposition/source.json` and `data/MANIFEST.toml`. Subsequent acquisitions use only that pin; no implicit updates. The initial upstream pin and corpus are not present in this source checkpoint because Git network access failed. Retain the prepared files and manifest together. The importer preserves upstream composition codes and numeric intermediate tokens, not assumed IDS operators. Unsupported structures remain available as graph records but are not projected into playable layouts.


## Authored grammar catalogue

The local `crates/zipeek-db-gen/data/grammar/` directory contains categories, patterns, memberships and relations as normalized CSVs. All four are verified against `data/MANIFEST.toml` before import. No external HSK source is required; the catalogue is Zipeek-authored.

## Vocabulary taxonomy (R730)

`crates/zipeek-db-gen/data/categories.csv` is the single authored vocabulary-category source, distinct from grammar curriculum categories. Its checksum and size are pinned in `data/MANIFEST.toml`. Taxonomy v4 records have seven fields (`id,slug,label,parent_id,taxonomy_version,status,description`). IDs are explicit positive u32 values, assigned once and never reused; retired rows remain reserved. Root parent IDs are empty. Row order is immaterial; quoted fields and doubled quotes are supported, with one record per physical line. The embedded Rust catalogue validates unique IDs and slugs, lifecycle status, semantic boundaries, parent existence and cycles. Import and artifact publication insert by validated hierarchy depth. Active slugs are projected into the existing classification interface; no automatic lexical classification is part of this revision. No build script or new dependency is required.
