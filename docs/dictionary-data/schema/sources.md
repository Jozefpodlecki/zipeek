# Dictionary sources and attribution

## Publication invariants

Pinned source acquisition publishes complete verified bytes without overwriting a concurrently restored input; hard-link publication preserves that boundary. Optional current Kaikki acquisition does not replace an existing source. Keep HSK, Unicode and CC-CEDICT acquisition tied to their existing pins and notices. The lexical envelope does not contain the complete Hanzi catalogue; dictionary generation separately checks membership in the generated characters table.

All raw lexical inputs remain under `crates/zipeek-db-gen/data/` for editorial reference. The compiler verifies their record counts and source inventory using `crates/zipeek-data-compiler/data/metadata.json`, and checks the parsed category definitions and grammar ID inventory. Recorded SHA-256 values are informational provenance, not compilation acceptance gates. Line-ending changes are permitted; preserve source record contents and ordering so ordinal references remain valid. Record counts alone cannot establish that contents or ordering are unchanged. DuckDB generation reads the compiled Protobuf rather than parsing these sources directly.

| Snapshot | Source file | Records | Editorial licence status |
| --- | --- | ---: | --- |
| 1 | `cedict_ts.u8` | 125,568 | approved |
| 2 | `chinese_proverbs.csv` | 3,036 | approved |
| 3 | `chinese_idioms_and_sayings.json` | 30,310 | unverified |
| 5 | `hsk-complete/hsk-complete-a66fd30.json` | 11,494 | approved |

CC-CEDICT data retains CC BY-SA 4.0 attribution. Preserve the HSK source licence and README, CC-CEDICT notice, proverb notice, and the source provenance recorded in the compiled dictionary. The retired deterministic classification export is excluded from generation and refinement evidence. Unverified redistribution rights must be resolved before final publication. See [Credits](../../CREDITS.md) and the original notices in the data directory.

## Canonical identity boundary

Every new in-scope CC-CEDICT record requires an explicit classification disposition, with AI-assisted analysis as the default unless complete validated evidence or identical accepted inputs justify reuse. The compiler owns classification and reconciliation; generator execution stays inference-free. The planned replacement [linguistic blueprint](linguistic-blueprint.md) treats CC-CEDICT and the other input snapshots as source evidence, not a canonical list of lexemes. Source-to-entry/form/sense relationships and lexical classifications are independent. Keep raw payloads in the authorized editorial boundary and preserve pinned source ordinals; the production compiler and generator retain their existing contracts until coordinated cutover.

## Proverb pronunciation enrichment

The active proverb snapshot retains all 3,036 source ordinals and original fields,
including the empty historical placeholder. Its 3,035 nonempty records now contain
numeric Pinyin, a marked display form, source/segment provenance and ambiguity
flags, derived offline from the existing pinned CC-CEDICT, HSK and Unihan inputs.
The original CSV remains unchanged as `chinese_proverbs.original.csv`; the
active derived snapshot digest is updated in compiler metadata. The existing
2,990 proverb entry IDs and 2,990 sense IDs are preserved by rekeying their
pronunciation-bearing identity keys without changing numeric values. See the
proverb notice and enrichment report under the generator data directory.
Inferred readings remain pending editorial review, and existing Hanzi/translation
OCR and alignment issues are not corrected by this enrichment. No new external
source, generator dependency or AI request is required. A fresh dictionary
artifact must be generated before the runtime can use the new readings.

## Nonlexical inputs

`MANIFEST.toml` pins the Unicode 17.0.0 files, Hanzi Writer source index and licence, CJK Decomposition source and notices, grammar CSVs and categories CSV. The generator verifies these inputs. Hanzi Writer is acquired from a bare Git object cache and streamed without extracted character JSON files. The root-level Unicode directory is not required.

For editorial ordinal rules see [lexical protocol](lexical-protocol.md).

## Checkout and acquisition policy (R818 WIP)

Track authored inputs, identity ledger, source manifests and approved maintained source/notice files under `crates/zipeek-db-gen/data/`. The blanket ignore is removed. Ignore the acquired `hsk-complete/` directory (JSON/README/LICENSE) and the entire acquired `unicode/` directory (including versioned data, notices, staging and redundant extracted members); their version/checksum authority remains the tracked generator `MANIFEST.toml`. Individually ignore downloaded CC-CEDICT and Kaikki, transient lexical lock and download staging, and private idiom JSON/ZIP and relationships CSV pending redistribution clearance. Review other inputs for provenance before public staging; do not blindly `git add` the entire tree. Existing private handoffs retain the supplied CC-CEDICT and idiom bytes to preserve reproducibility; they are not a public redistribution grant.

| Input | Source and handling |
| --- | --- |
| `cedict_ts.u8` | [CC-CEDICT ZIP export](https://cc-cedict.org/editor/editor_export_cedict.php?c=zip&v=2), extracted member `cedict_ts.u8`; existing pin is MDBG 2026-12-07T20:45:30Z, SHA-256 `3d585623972e7fd89d0f56262a527ca5c865330c60a4d63d5048eafc6617b984`. Moving URL is not an immutable archive. |
| `kaikki.org-dictionary-Chinese-words.jsonl` | [Kaikki Chinese JSONL](https://kaikki.org/dictionary/Chinese/kaikki.org-dictionary-Chinese.jsonl), saved under the existing local filename; optional evidence, not a build dependency. [Download page](https://kaikki.org/dictionary/Chinese/index.html) labels this postprocessed format deprecated; endpoint may disappear. |
| `hsk-complete/hsk-complete-a66fd30.json` | [Pinned complete.json](https://raw.githubusercontent.com/jelleverheyen/hsk-vocabulary/a66fd30b9580da2c2af7eb19e4b9d8099a29c061/complete.json), SHA-256 `fc474be223d2196b13bfc7c13e10054f1793c2f840eb1287dfc9620fa0d507d2`; preserve HSK licence, README and CC-CEDICT terms. The same [commit is available upstream](https://github.com/drkameleon/complete-hsk-vocabulary/commit/a66fd30b9580da2c2af7eb19e4b9d8099a29c061); verify downloaded bytes against the recorded pin. |
| `unicode/17.0.0/CJKRadicals.txt` | [Unicode 17.0.0 radical mapping](https://www.unicode.org/Public/17.0.0/ucd/CJKRadicals.txt), 5,491 bytes; distinct from licence. |
| `unicode/17.0.0/LICENSE.txt` | Unicode License V3, 1,995 bytes; one shared notice covers the radical mapping and pinned Unihan archive. |
| `unicode/17.0.0/Unihan.zip` | [Unicode 17.0.0 Unihan](https://www.unicode.org/Public/17.0.0/ucd/Unihan.zip), pinned ZIP; generator reads `Unihan_IRGSources.txt` from it, no separate extracted input required. |
| `chinese_idioms_and_sayings.json` | Strong candidate: [jaaack-wang/Chinese-fixed-phrases-idioms](https://github.com/jaaack-wang/Chinese-fixed-phrases-idioms), `成语及俗语词典.json`, scraped from cy.5156edu.com. Matching 30,310 records and field schema; exact upstream revision and rights unverified. Local ZIP contains the JSON; keep privately. |

The `dictionary cedict` CLI operation (also included in aggregate preparation) reuses only the SHA-256 recorded in compiler metadata; if missing it streams the ZIP export, verifies bounded extraction, CRC and exact uncompressed hash before publishing. If the moving export differs, restore the original `cedict_ts.u8` from a trusted private source archive, then rerun. `db-compile` depends on `prepare-dictionary-sources-required`, which includes this operation. Do not update the pin or reorder source ordinals merely to make a build pass. The compiler's existing validation contract is unchanged. An immutable approved snapshot mirror is still required for unattended clean CI when the moving export differs.

The `dictionary kaikki` CLI operation, included in full `cargo make prepare-dictionary-sources`, downloads the current optional extract with a 4 GiB bound, validates basic JSONL records and reports SHA-256, or reuses the nonempty local file without replacing it. This is not an immutable corpus pin or full lexical DTO validation. Index via the existing lexical-sources workflow. Stop users of the index before deliberately switching snapshots; preserve provenance and notices. Neither operation replaces an existing input or modifies the lexical identity ledger.

For the current private editorial build, restore the idiom JSON from the original local ZIP/checkout and verify SHA-256 `f607e63e624dd961eee877eecb8670b2daeaee30d4a3b21c8e54c4ba0bfb33f5`. The repository listing has no licence file and upstream scraping is not proof of redistribution rights. Do not publish this dataset or its derived content until rights are resolved. CI must be supplied an authorised private input or an approved alternative corpus before complete unattended generation can be accepted.

## Pinned acquisition bootstrap

After `cargo make release-cli-build`, run `cargo make prepare-dictionary-sources` for one prebuilt `zipeek-cli dictionary prepare` invocation, including CC-CEDICT, HSK, Unicode, Hanzi Writer, CJK Decomposition and Kaikki. `cargo make prepare-dictionary-sources-required` uses `dictionary prepare --required-only`, skipping optional Kaikki; `db-compile` uses that task. `dictionary prepare --reference-only` prepares the four pinned reference datasets for CI consuming an already approved dictionary. The private idiom input is still provisioned explicitly. HSK uses the existing filtered bare Git object cache under `target/dictionary-sources/hsk/cache.git`, reads only `complete.json`, `README.md` and `LICENSE` at `a66fd30b9580da2c2af7eb19e4b9d8099a29c061`, and checks the exact existing SHA-256 and byte sizes before publishing. The files live together in `crates/zipeek-db-gen/data/hsk-complete/`: `hsk-complete-a66fd30.json`, `HSK-SOURCE-README.txt` (upstream README.md) and `HSK-LICENSE.txt` (upstream LICENSE). The directory is ignored; source snapshot 5 retains its canonical filename, record order and digest. The generator manifest references the new notice paths, while published notice filenames remain unchanged. Existing candidate artifacts with the old `INPUTS.toml` manifest are incompatible with the new checkout until regenerated and reapproved. No newline conversion or source ordinal changes are permitted. Unicode acquisition uses the official pinned 17.0.0 data URLs and the recorded licence URL; a changed licence fails the checksum guard. Existing verified bytes can be reused without network access. These inputs are ignored by dataset-specific paths; if they were previously tracked, remove only their index entries with `git rm --cached` after reviewing the staged changes. The source handoff retains existing private snapshot bytes. The [idiom repository](https://github.com/jaaack-wang/Chinese-fixed-phrases-idioms) matches the corpus description but does not show an explicit licence in its root inventory. Do not acquire from a moving branch or redistribute it until exact revision/blob identity and rights are established. The pinned CC-CEDICT historical snapshot and authorised idioms must still be provisioned explicitly if acquisition cannot reproduce them.
