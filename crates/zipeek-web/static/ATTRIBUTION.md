# Zipeek dictionary data

This generated HSK-union database is distributed under CC BY-SA 4.0. Application
code has its own licence. This is a transformed database, not an original export.

Primary data: jelleverheyen/hsk-vocabulary complete.json, pinned commit
`a66fd30b9580da2c2af7eb19e4b9d8099a29c061` (MIT declaration; upstream CC-CEDICT
definitions retain their attribution). Copyright notices supplied with that
snapshot are preserved in `notices/HSK-LICENSE.txt` and
`notices/HSK-SOURCE-README.txt`.

Chinese dictionary data from CC-CEDICT (https://cc-cedict.org/), licensed
CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/).
The fallback snapshot is the MDBG release published 2026-10-26T02:33:39Z;
CC-CEDICT retains the original CEDICT copyright of Paul Andrew Denisowski
(1997, 1998). The complete licence is in `notices/CC-BY-SA-4.0.txt`.

Transformations: retain entries with unmapped PoS (report unknown tags), expand/group exact readings, retain
first-form transcriptions, merge memberships, canonicalize PoS, select primary
glosses in order and replace embedded ASCII pipes with U+FF5C. Apply same-reading
CC-CEDICT fallback only for empty primary glosses, excluding variant-of entries.
Assign snapshot-local integer IDs in simplified/numeric-pinyin order. Preserve
original hanzi and stored pinyin. See `hanzi.diagnostics.json` for this run.

`INPUTS.toml` records source URLs, dates, checksums and licensing provenance.

Stroke outlines and medians are imported from the original per-character JSON
files of Hanzi Writer Data, revision `68d10a4b21150cae5e1ebbd223eed289cf32d90c`
(https://github.com/chanind/hanzi-writer-data). The data derives from Make Me a
Hanzi and Arphic font data and retains the Arphic Public License, reproduced in
`notices/ARPHICPL.TXT`. Paths, median coordinates and stroke order are preserved;
unneeded upstream metadata is omitted. These graphics have separate terms from
dictionary text. No Make Me a Hanzi decomposition dictionary is included.
The supplied proverb compilation adds Chinese and English transcriptions from
William Scarborough's *A Collection of Chinese Proverbs* (1875), plus selected
Wikisource 增廣昔時賢文 text (revision 2680361) with user-supplied ChatGPT English
translations. The translations in the latter group are not Scarborough's.
See `notices/PROVERBS-NOTICE.md` for source links, terms, transcription limitations
and transformations. The original CSV is retained in the generator source;
whitespace and standalone `Lit.` labels are cleaned during import. Uncertain OCR
is not silently corrected and the corpus is not editorially verified.

`hanzi.manifest.json` records actual engine/storage settings, counts, schema,
indexes, logical-content and diagnostics checksums, and each distributed file's
size/SHA-256. Its own checksum is intentionally not self-referential. Different
database file hashes do not imply different logical content.

CJK Decomposition by Gavin Grover, distributed through the archived amake repository (https://github.com/amake/cjk-decomp), is selected under its Apache License 2.0 option. The exact commit and original byte checksums are recorded in INPUTS.toml and the source index. Original upstream licence and attribution README are reproduced in `notices/CJK-DECOMP-LICENSE.txt` and `notices/CJK-DECOMP-README.md`. The generator parses ordered components and derives approximate spatial exercise slots; it does not import Make Me a Hanzi decomposition records.
