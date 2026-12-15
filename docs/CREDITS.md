# Credits and third-party licences

Zipeek is grateful to the authors, maintainers and contributors of the resources below. This is the central project attribution register. It identifies known source materials, their applicable licences and where the original notices are kept. It does not replace upstream licence texts, source manifests or generated dictionary attribution files.

## Zipeek

Copyright (c) 2026 Jozef Podlecki. Original application code is offered under the PolyForm Noncommercial License 1.0.0 (`LICENSE`). See commercial licensing (`COMMERCIAL-LICENSING.md`) for separate commercial permission. Earlier MIT-licensed releases retain their original grants.

Required Notice: Copyright (c) 2026 Jozef Podlecki. Zipeek application code. https://github.com/Jozefpodlecki/zipeek

## Dictionary and character data

| Resource | Credit and use in Zipeek | Licence and status |
| --- | --- | --- |
| [CC-CEDICT](https://cc-cedict.org/) / [MDBG](https://www.mdbg.net/chinese/dictionary?page=cc-cedict) | CC-CEDICT contributors; original CEDICT copyright Paul Andrew Denisowski (1997, 1998). Dictionary glosses, readings and HSK-derived definitions. MDBG snapshot published 2026-10-26T02:33:39Z. | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Full notice (`crates/zipeek-db-gen/data/CC-BY-SA-4.0.txt`). |
| [English Wiktionary](https://en.wiktionary.org/) / [Kaikki.org](https://kaikki.org/) / [Wiktextract](https://github.com/tatuylonen/wiktextract) | English Wiktionary contributors; Tatu Ylönen and Wiktextract contributors. Optional structured lexical evidence from the [Chinese dictionary extract](https://kaikki.org/dictionary/Chinese/index.html), indexed locally for lookup. | Wiktionary text generally [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), subject to applicable entry-specific notices and [Wikimedia terms](https://foundation.wikimedia.org/wiki/Policy:Terms_of_Use). See lexical source attribution (`crates/zipeek-lexical-sources/README.md`). |
| [HSK Vocabulary](https://github.com/jelleverheyen/hsk-vocabulary) | jelleverheyen and upstream contributors; supplied MIT notice credits Yanis Zafirópulos (2023), with a 2025 notice in the source README. HSK forms, levels, readings and definitions. Revision `a66fd30b9580da2c2af7eb19e4b9d8099a29c061`. | MIT declaration; CC-CEDICT-derived definitions retain their applicable terms. Licence (`crates/zipeek-db-gen/data/HSK-LICENSE.txt`), source README (`crates/zipeek-db-gen/data/HSK-SOURCE-README.txt`). |
| [Hanzi Writer Data](https://github.com/chanind/hanzi-writer-data) | David Chanin and contributors. Character outlines, stroke order and medians, derived from Make Me a Hanzi and Arphic fonts. Revision `68d10a4b21150cae5e1ebbd223eed289cf32d90c`. | Arphic Public License for the geometry. Full notice (`crates/zipeek-db-gen/data/hanzi-writer-source/ARPHICPL.TXT`). |
| [Make Me a Hanzi](https://github.com/skishore/makemeahanzi) | Shaunak Kishore (copyright 2016) and contributors. Upstream source of the geometry used through Hanzi Writer Data. | Graphics: Arphic Public License. Separate `dictionary.txt`: LGPL 3.0 or later; not imported by Zipeek. See [upstream COPYING](https://github.com/skishore/makemeahanzi/blob/master/COPYING). |
| [Arphic Technology](https://github.com/skishore/makemeahanzi/tree/master/APL) | Copyright 1999 Arphic Technology Co., Ltd. Original Arphic PL font glyphs underlying the stroke graphics. | Arphic Public License (`crates/zipeek-db-gen/data/hanzi-writer-source/ARPHICPL.TXT`). |
| [Hanzi Writer](https://github.com/chanind/hanzi-writer) | David Chanin (copyright 2014) and contributors. Stroke-animation ecosystem; Zipeek imports the data rather than relying on the JavaScript library. | [MIT for library code](https://github.com/chanind/hanzi-writer/blob/master/LICENSE), separate from the geometry licence. |
| [CJK Decomposition](https://github.com/amake/cjk-decomp) | Gavin Grover, original compiler; amake and contributors, maintained fork. Ordered character composition data for Build Hanzi. | [Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0), selected from upstream licence options. Acquisition/import authored in R713 WIP; upstream checkout and corpus verification remain pending. |
| [Unicode Character Database / Unihan](https://www.unicode.org/ucd/) | Unicode, Inc. (copyright 1991-2026). Unicode 17.0.0 character metadata. | Unicode License V3 (`crates/zipeek-db-gen/data/unicode/17.0.0/LICENSE.txt`). |
| [A Collection of Chinese Proverbs](https://archive.org/details/cu31924023892981) | William Scarborough, 1875. Chinese and English historical transcriptions from the owner-supplied compilation. | Historical work public domain; compilation imported under the dictionary's CC BY-SA 4.0 policy. OCR and scan provenance limitations remain. |
| [增廣昔時賢文](https://zh.wikisource.org/w/index.php?title=增廣昔時賢文&oldid=2680361) | Historical Chinese text; Wikisource contributors (revision 2680361). English translations supplied by the project owner and identified as generated by ChatGPT, not by Scarborough. | Underlying historical text public domain; retain CC BY-SA 4.0 attribution for applicable Wikisource contributions. See proverb notice (`crates/zipeek-db-gen/data/PROVERBS-NOTICE.md`). |
| [Taiwan Mandarin](https://www.taiwanmandarin.com/api) | Optional remote Taiwan Mandarin readings, frequency, POS and proficiency metadata; AI-generated English glosses from Unihan and Moedict. | Public API access; confirm underlying data rights for automated refinement and redistribution. No response cache. |
| [Shufa](https://shufa.study/developers) | Optional remote lexical forms, senses and curriculum metadata; English definitions derived from CC-CEDICT. | Retain applicable CC BY-SA 4.0 attribution; confirm bulk access and other upstream data rights. No audio acquisition or response cache. |

Chinese dictionary data from CC-CEDICT (https://cc-cedict.org/), licensed CC BY-SA 4.0.

The generated HSK-union dictionary is a transformed dataset distributed under the project's CC BY-SA 4.0 policy; individual third-party resources retain their independent terms. Exact inputs, transformations and checksums are documented in the source manifest (`crates/zipeek-db-gen/data/MANIFEST.toml`), [dictionary sources](dictionary-data/schema/sources.md) and [artifact attribution](dictionary-data/schema/artifact-attribution.md). The geometry is not relicensed by the dictionary policy.

## Software, fonts and icons

| Resource | Use / attribution | Licence evidence |
| --- | --- | --- |
| [process-wrap](https://github.com/watchexec/process-wrap) | Managed native service process containment; exact approved dependency 11.1.0. | Upstream MIT/Apache-2.0; confirm resolved package and transitive notices before distribution. |
| [DuckDB](https://duckdb.org/) and [DuckDB-Wasm](https://github.com/duckdb/duckdb-wasm) | DuckDB Foundation and contributors; native database generator and browser database engine. | MIT; preserved DuckDB notice (`crates/zipeek-web/static/notices/DUCKDB-LICENSE.txt`). |
| [Rust](https://www.rust-lang.org/), [Yew](https://yew.rs/) and Rust ecosystem contributors | Application, WASM, CLI, generator and services. | Individual packages retain their own licences. Exact dependency versions in `Cargo.lock` and workspace manifests. |
| [Tailwind CSS](https://tailwindcss.com/), [Chart.js](https://www.chartjs.org/) and [esbuild](https://esbuild.github.io/) | Frontend styling, charts and build tooling. | See the frontend package lock (`crates/zipeek-web/package-lock.json`) for resolved package metadata and licence declarations. |
| [yew-icons](https://github.com/finnbear/yew_icons), [Lucide](https://lucide.dev/) and [Simple Icons](https://simpleicons.org/) | Icon libraries enabled in the web crate. The games crate also enables all public yew-icons collections; its authored Icon Pairs catalogue now includes [Font Awesome Free](https://fontawesome.com/license/free) solid icons (upstream icon artwork CC BY 4.0). | Review actual included icon notices and trademark conditions; the Rust wrapper and upstream icon sets have separate terms. |
| [Google Fonts](https://fonts.google.com/) and font authors | Inter, Ma Shan Zheng, Oswald, Roboto, Cormorant Garamond and selectable Hanzi font families. System fonts are supplied by the user's platform. | Pinned Fontsource packages supply local web fonts; their original licences are copied with prepared assets. Other selectable typefaces use installed platform fonts or fallbacks. |

This is a project-level inventory, not an exhaustive dependency bill of materials. Review the exact shipped dependency and font notices before distribution; do not infer a single licence for the entire dependency graph.

## Geography, artwork and other inputs

- [audio-cmn](https://github.com/loqu8/audio-cmn): Chen Wang (syllables), Yue Tan (HSK words), Hugo Lopez (curation and processing), Nicolas Vion (recording software and technical support). Upstream declares CC BY-SA. The optional generator retains the original compressed MP3 clips and packages them into a byte-indexed archive; the installed notice preserves the upstream README and resolved revision. Exact collection licence versions and public redistribution conditions require verification before deployment. The generated reading correspondence uses CC-CEDICT under CC BY-SA 4.0.

- [AreaCity-JsSpider-StatsGov](https://github.com/xiangyuecn/AreaCity-JsSpider-StatsGov), dataset revision `2025.251231.260403`: Province Quest map bundle. Upstream references include AreaCity, National Geographical Names Database, Tencent Maps and Amap. Redistribution rights remain unresolved; local development only pending review.
- Shared course and practice artwork: `crates/zipeek-web/static/courses/` and `crates/zipeek-web/static/practice/`. Provenance and any adaptation or generation rights still require review before public distribution.
- Other retained generator inputs, including relationships and the idiom JSON, are not assigned a licence merely because they appear in the source tree. The idiom JSON strongly matches [jaaack-wang/Chinese-fixed-phrases-idioms](https://github.com/jaaack-wang/Chinese-fixed-phrases-idioms), sourced from cy.5156edu.com; exact revision and redistribution rights are unverified. Both inputs remain private pending provenance and rights review. See [dictionary sources](dictionary-data/schema/sources.md).

## Learning and design inspirations

[Duolingo](https://www.duolingo.com/) and [Ninchanese](https://ninchanese.com/) are acknowledged as design and learning-product inspirations. This does not imply affiliation, endorsement, or use of their code, artwork or lesson content.

## Maintaining credits

Add new project-level attributions here. Keep original licence texts, checksum-pinned notices and generated artifact provenance intact in their existing locations. Keep the existing in-app attribution accessible. Unverified sources remain explicitly identified; the presence of a credit is not a grant of redistribution rights.

### Lucide footprints

The welcome journey button includes the [Lucide footprints SVG](https://lucide.dev/icons/footprints) directly because the pinned Rust wrapper does not expose it. [Upstream licence](https://lucide.dev/license): ISC.

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted, provided that the above copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

### Generated speech compression

- [flacenc-rs](https://github.com/yotarok/flacenc-rs/) (0.5.1 requirement), Apache License 2.0. Native speech cache FLAC encoder; retain upstream license and applicable notices when distributing resolved dependencies.
