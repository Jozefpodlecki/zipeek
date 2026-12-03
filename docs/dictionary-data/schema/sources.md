# Dictionary sources and attribution

All raw lexical inputs remain under `crates/zipeek-db-gen/data/` for editorial reference. The compiler verifies their record counts and source inventory using `crates/zipeek-data-compiler/data/metadata.json`, and checks the parsed category definitions and grammar ID inventory. Recorded SHA-256 values are informational provenance, not compilation acceptance gates. Line-ending changes are permitted; preserve source record contents and ordering so ordinal references remain valid. Record counts alone cannot establish that contents or ordering are unchanged. DuckDB generation reads the compiled Protobuf rather than parsing these sources directly.

| Snapshot | Source file | Records | Editorial licence status |
| --- | --- | ---: | --- |
| 1 | `cedict_ts.u8` | 125,492 | approved |
| 2 | `chinese_proverbs.csv` | 3,036 | approved |
| 3 | `成语及俗语词典.json` | 30,310 | unverified |
| 4 | `classifications/cc-cedict-2026-10-26-classified.json` | 199,699 | unverified |
| 5 | `hsk-complete-a66fd30.json` | 11,494 | approved |

CC-CEDICT data retains CC BY-SA 4.0 attribution. Preserve the HSK source licence and README, CC-CEDICT notice, proverb notice, and the source provenance recorded in the compiled dictionary. The source classification export is historical evidence, not current semantic authority. Unverified redistribution rights must be resolved before final publication. See [Credits](../../CREDITS.md) and the original notices in the data directory.

## Nonlexical inputs

`MANIFEST.toml` pins the Unicode 17.0.0 files, Hanzi Writer source index and licence, CJK Decomposition source and notices, grammar CSVs and categories CSV. The generator verifies these inputs. Hanzi Writer is acquired from a bare Git object cache and streamed without extracted character JSON files. The root-level Unicode directory is not required.

For editorial ordinal rules see [lexical protocol](lexical-protocol.md).
