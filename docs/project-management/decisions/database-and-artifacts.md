# Database and artifacts

Approved source, schema, generator, runtime and artifact decisions. Each entry
links back to the [index](index.md) and to its owning document. Bodies are the
approved requirement as recorded on the date shown; they do not imply the
feature is implemented.

---

## D06 Sources and licensing

**Status:** Approved 2026-10-26; original source selection superseded by D16.
**Owner:** [DB](../../dictionary-data/schema/db.md), [PRODUCT](../../product-ux/product.md),
[README](../../../README.md).
**Index row:** [D06](index.md#approved-decisions).

Retain CC-CEDICT attribution and CC BY-SA 4.0 derived-data terms; preserve source
notices; exclude Wiktionary, the noncommercial Anki deck, and any other
unlicensed source.

The original D06 selection (CC-CEDICT + leonsilicon HSK packages) is superseded
by D16. The leonsilicon packages were audited and found to declare no licence;
they are **not used** and must not be fetched or redistributed as substitutes.
Their audit remains in COMPLETED history as evidence, not as an approved source.

Required attribution, present in README and the visible site footer:

> Chinese dictionary data from CC-CEDICT ([cc-cedict.org](https://cc-cedict.org/)), licensed CC BY-SA 4.0.

Generated dictionary data derived from CC-CEDICT is distributed under CC BY-SA 4.0
with transformations documented. Application code retains its own licence.

CC-CEDICT's homepage and download page both currently declare 4.0. A historical
3.0-vs-4.0 discrepancy was reported by the user and is preserved as a note; do
not relabel an older snapshot whose terms differ.

---

## D07 Physical schema and pool

**Status:** Approved 2026-10-26; import rules amended by D16 and D18.
**Owner:** [DB](../../dictionary-data/schema/db.md),
[ARCHITECTURE](../../architecture/architecture.md),
[TESTING](../../testing-quality/e2e/provenance.md).
**Index row:** [D07](index.md#approved-decisions).

One denormalized `words` table containing only the HSK 2.0/3.0 union, supplied
by D16's primary source with empty-gloss fallback from CC-CEDICT.

```sql
CREATE TABLE words (
    id              INTEGER PRIMARY KEY,
    simplified      VARCHAR NOT NULL,
    traditional     VARCHAR,
    pinyin          VARCHAR NOT NULL,
    pinyin_numeric  VARCHAR,
    english         VARCHAR,
    part_of_speech  VARCHAR,
    hsk2_level      INTEGER,
    hsk3_level      INTEGER,
    frequency       INTEGER,
    CONSTRAINT uq_word UNIQUE (simplified, pinyin)
);

Integer surrogate PK assigned by db-gen, not automatic identity.

simplified is required; traditional is nullable (first selected source form).

pinyin (display) is required; pinyin_numeric preserves the original numeric
form alongside.

english is pipe-separated glosses; NULL when no enrichment is available.

part_of_speech is nullable comma-separated canonical lowercase tokens; NULL
when unavailable.

hsk2_level is NULL or 1-6; hsk3_level is NULL, 1-6, or 7 for the combined
7-9 band.

frequency is a nullable integer rank; lower means more common.

UNIQUE (simplified, pinyin) enforces display-key uniqueness; numeric/display
correspondence is validated during import (D16/D18).

No normalization or separate membership table in v1. Source joining happens in
db-gen, not in runtime queries.

Index policy: DuckDB creates ART indexes for PK and the UNIQUE constraint
automatically. Add exactly two ordinary HSK indexes:

sql
CREATE INDEX idx_words_hsk3 ON words (hsk3_level);
CREATE INDEX idx_words_hsk2 ON words (hsk2_level);
Partial indexes (WHERE ... IS NOT NULL) are rejected by DuckDB and are not used.

D08 DuckDB-WASM version
Status: Approved 2026-10-26.
Owner: AGENTS, DB.
Index row: D08.

Pin the npm package exactly to @duckdb/duckdb-wasm@1.32.0. No range, latest,
next, or development build substitution.

The pin is enforced in the web manifest, lockfile, and the A06 pre-build hook
which verifies the installed version before packaging worker/WASM/Arrow assets.

If integration exposes a genuine wasm toolchain compatibility blocker, stop
and report the exact versions, reproducing commands, and error evidence. Do
not silently switch to another release or tag.

The pinned package reports engine v1.4.3 in the browser. This is the runtime
fact; native generation uses a different engine (D23).

Rationale (historical): the DuckDB team's OPFS article (2026-09-18) recommended
pinning 1.32.0 because latest had an OPFS persistence bug. Zipeek does not use
OPFS persistence; the pin is preserved regardless.

D16 Primary import and IDs
Status: Approved 2026-10-26; further specified by D18.
Owner: DB, TESTING,
PRODUCT.
Index row: D16.

Pin jelleverheyen/hsk-vocabulary complete.json at commit
a66fd30b9580da2c2af7eb19e4b9d8099a29c061 (2025-02-28). CC-CEDICT is consulted
only for empty glosses. The superseded leonsilicon packages are not used.

Source counts (audit): 11,494 entries, 12,655 forms; 12,188 distinct
case-sensitive (simplified, numeric_pinyin) reading keys.

Import key: (simplified, numeric_pinyin); expand distinct readings from
forms[]; retain the first form's traditional value in source-array order,
warning when multiple forms share the key.

Display-key validation: UNIQUE (simplified, pinyin) is enforced; numeric
and display representations are distinct keys. Do not silently normalize or
collapse readings if a future input violates the correspondence.

IDs: ROW_NUMBER() OVER (ORDER BY simplified, numeric_pinyin), cast to
INTEGER, snapshot-local. IDs may shift across regenerations; old shared URLs
or exclusions may identify a different word after regeneration.

Level mapping: old-1..old-6 → hsk2_level; new-1..new-6 →
hsk3_level; both new-7 and new-7+ → hsk3_level = 7; deduplicate
identical tags; conflicting within-system levels pick the lowest with a
warning; unknown tokens logged and skipped.

Exact text: preserve simplified, traditional, pinyin, pinyin_numeric
as supplied; do not rederive display pinyin or normalize stored hanzi.

Glosses: first form's nonempty meanings in source order, trimmed, casing
preserved, literal ASCII | inside a gloss replaced with U+FF5C and logged,
joined with ASCII |. Fallback to CC-CEDICT only when the resulting list is
empty; ignore variant of entries; unresolved → NULL English with a warning.

PoS: map source codes per D18's 42-code case-insensitive table; reject the
whole entry (all forms) on any unknown code before grouping.

Frequency: preserve when provided; NULL otherwise.

Missing labels: drop and log rows with missing required pinyin; missing
English is allowed for pinyin-hanzi but not for English-bearing variants.

First-gloss exercise labels: the first serialized gloss is the label in
both English-bearing variants; right-label uniqueness uses exactly this gloss.

D18 Source comparison and serialization
Status: Approved 2026-10-26.
Owner: DB, TESTING,
PRODUCT.
Index row: D18.

Full contract lives in DB §D18.
Summary:

Comparison-only pinyin normalization is used only for right-label duplicate
checking and HSK-to-CC-CEDICT reading-key matching. Never rewrites stored
source text; never merges distinct exact numeric source keys.

Lowercase, map ü / u: / v → v, ignore whitespace. Convert tone-marked
display input to numeric tones. Preserve numbered tones 1-4. Strip a syllable's
trailing neutral 5 only when the preceding letters contain a vowel; preserve
r5/ng5.

Gloss serialization: trim nonempty meanings, preserve casing/order,
replace literal ASCII | with U+FF5C, join with ASCII |. Do not substitute /.

42-code PoS mapping: exact case-insensitive table; whole-entry unknown-code
rejection; Mg/Rg case aliases; q → classifier, y → modal_particle.

Numeric/display key conflict: fail generation and log both source rows if
two exact numeric keys produce the same display key. Do not silently select one.

Seed eligibility: a nonexcluded seed lacking English is ineligible for
eng-pinyin and hanzi-eng; use D15's deterministic recovery. pinyin-hanzi
does not require English. The same eligibility applies to D20 MCQ variants
with English prompts.

Stored transcriptions remain byte-for-byte source apart from the explicit gloss
delimiter substitution.

D20 MCQ practice
Status: Approved 2026-10-26.
Owner: PRODUCT, UX,
TESTING.
Index row: D20.

Three variants at /practice/mcq/<variant>:

Variant	Prompt	Answer label
hanzi-to-meaning	Simplified hanzi	First English gloss
meaning-to-hanzi	First English gloss	Simplified hanzi
meaning-to-pinyin	First English gloss	Display pinyin
One prompt, exactly three options: one correct answer + two distractors (N=2).

Apply D02/D12 pool widening and visible-answer uniqueness. D18 English
eligibility applies to all three variants.

Endless and Fixed; Fixed counts 5/10/20, default 10.

Offset advances by one per question; Fixed progress is independent of offset.

D19 fixes MCQ prompt selection, two distractor samples, and final option
shuffle on one continuous RNG stream.

UI feedback timing, number-key hints, and button styling are UX-MCQ01 details
owned by A22, not by this decision.

D21 Generator dependencies, sources, and engine guard
Status: Approved 2026-10-26; engine identity superseded by D23.
Owner: DB, TESTING.
Index row: D21.

Approved dependency/removal plan from A24:

Remove: reqwest, serde_plain, tokio, uuid.

Pin: serde =1.0.229 (derive), serde_json =1.0.154, thiserror =2.0.21,
tracing =0.1.44, tracing-subscriber =0.3.23 (env-filter), sha2 =0.10.9,
toml =0.9.8 (std/serde/parse).

Retain local path dependency on zipeek-core.

The bundled duckdb =1.4.3 initial plan was superseded by D23's neo restoration;
this decision remains recorded for the dependency/removal set.

Engine-guard intent: at generator invocation query SELECT version() and log
it, failing clearly on mismatch, before any import/output. D23 updates the
required version from v1.4.3 to v2.0.0 and adds the mandatory v1.4.0 storage
compatibility. This is generation-time validation, not an automatic Cargo
build or generation hook.

Sources preserved with checksums and -text Git attributes:

crates/db-gen/data/hsk-complete-a66fd30.json (primary, SHA-256
fc474be223d2196b13bfc7c13e10054f1793c2f840eb1287dfc9620fa0d507d2).

crates/db-gen/data/cc-cedict-2026-10-26.u8 (fallback, SHA-256
3d8967fe566bc23a74f8ba008d38ac83269a8c7550bd7dc48218fc9bdf284885).

Notices preserved beside inputs; MANIFEST.toml records provenance and hashes.

The official MDBG download URL moves. Subsequent acquisition must reject differing
bytes; reuse the approved preserved snapshot rather than silently updating.

D22 Logical database reproducibility
Status: Approved 2026-10-26.
Owner: DB, TESTING,
CODING_STANDARDS.
Index row: D22.

Identical verified inputs and pinned tooling must reproduce:

Ordered logical rows (every column, ORDER BY id ASC).

IDs.

Schema and index definitions.

Import/drop diagnostics (stable, reproducible).

Record SHA-256 for each final artifact as an integrity check. Byte-identical
.duckdb files across runs are not required. Do not patch or mask physical
database bytes to force equality.

Rationale: DuckDB's file writer can generate random database identifiers for
encrypted or storage-version ≥ 67 files, so physical bytes may differ even
with identical logical content. A05 verifies logical equality across independent
runs; file hashes are per-artifact integrity evidence, not reproducibility proof.

D23 Native neo engine and compatible storage
Status: Approved 2026-10-26; supersedes D21's earlier v1.4.3 native guard.
Owner: DB, TESTING,
AGENTS.
Index row: D23.

Keep restored duckdb-neo at Git revision
4acbea84794582c4cd962ee971a3d7a5dcb72e39. Require:

Actual native engine v2.0.0 at generator invocation.

Storage compatibility v1.4.0 set before output creation.

Generator startup:

Query and log SELECT version().

Fail clearly on anything other than v2.0.0; on query failure, exit non-zero.

Set storage_compatibility_version = v1.4.0.

Query and log the setting; fail on mismatch.

Return the configured in-memory connection for later output work.

No output is created before these checks pass. The earlier native v1.4.3 guard
is superseded.

WASM runtime stays exactly @duckdb/duckdb-wasm@1.32.0 (engine v1.4.3). Default
neo output (storage version 999) is rejected by the pinned WASM; only explicit
v1.4.0 storage is readable. Synthetic fixture evidence passed in Node 24.17.0
before D23 was approved; A06 later validated the actual full dictionary in
browser workers and the /zipeek/ build. Future regenerated artifacts must
repeat compatibility checks.
---

## D46 One-command AI-enriched database publication

**Status:** Approved 2026-11-04.
**Owner:** [Regeneration](../../dictionary-data/schema/regeneration.md),
[README](../../../README.md), [CURRENT](../current.md).
**Index row:** [D46](index.md#approved-decisions).

Provide `cargo make db-full` as the explicit full local workflow. Reuse the
existing native sense classifier, resumable model-specific cache, validated
cache-backed generator, and atomic installation with rollback. Never publish an
incomplete classification or replace an installed bundle when inference fails.
Keep the routine offline generation and development commands available without
implicit network inference. `db-full-dev` additionally starts Trunk.

### D08 amendment - approved runtime pin (2026-11-09)

**The user explicitly approved `@duckdb/duckdb-wasm@1.33.1-dev114.0` as the working, exact dependency version.** This supersedes D08's original `1.32.0` pin and the WASM-version clauses repeated in D23. The older text above is retained as historical provenance, **not the active dependency policy**. Continue to prohibit unapproved substitutions, floating tags, or upgrades. This approval does not change the separately pinned native generator engine `v2.0.0` or the required `v1.4.0` storage compatibility. The installed package, generator policy and dictionary manifest already agree with this approved pin; no npm update or database regeneration is implied by the documentation amendment.

## Supplied proverb corpus import (2026-11-29)

The user approved importing the supplied `crates/zipeek-db-gen/data/chinese_proverbs.csv` into `proverbs`, with `traditional` and `english_translation` as the content columns, a numeric `proverb_id`, and `source_id` attribution. Only the two requested source columns supply content; `source_title` selects one of the two supplied attributions. No inferred simplified spelling, pinyin or dictionary-word association is required.

Approved cleanup preserves the original CSV, normalizes whitespace, removes standalone `Lit.` labels while preserving literal translation text, omits fully empty rows, and deduplicates identical cleaned pairs. The observed `Lit.;` punctuation variant is treated like `Lit.:`. Different English translations remain separate; duplicates retain first-source attribution. Unknown sources, partially empty rows and malformed CSV abort import. OCR errors, uncertain Chinese glyphs and historical language are not guessed away.

The supplied corpus combines Scarborough 1875 transcriptions with Wikisource revision 2680361 Chinese text and separately supplied ChatGPT translations. Retain their distinct provenance, pin the input and source notice, and include the notice with dictionary artifacts under the existing dictionary distribution terms. The source notice records editorial limitations and distinguishes generated translations from Scarborough text. No new dependency or AI service call is approved or required.

The approved scope covers the generator, schema, source verification, export/checksum/reopening, focused tests, installer notice handling, documentation and source handoff. Replacing the installed dictionary and browser acceptance remain separate actions. See [sources](../../dictionary-data/schema/sources.md) and [regeneration](../../dictionary-data/schema/regeneration.md).

## Direct stroke JSON database import (2026-11-30)

The user approved importing the original Hanzi Writer per-character JSON files directly into the generated dictionary, eliminating the intermediate `hanzi-strokes/characters.json` bundle. The approved scope covers checksum-pinned original inputs, geometry validation, deterministic import, source attribution, artifact export/read-only reopening, typed database lookup for writing practice and the stroke viewer, removal of the bundle loader/preparation workflow, focused tests, documentation and a complete source snapshot. No new dependencies or personal-data changes are authorized or required. Decomposition-source adoption remains a separate decision.

Stroke references retain their own character-keyed inventory, including radical and traditional glyphs outside dictionary vocabulary. Their source provenance remains required; dictionary `characters` membership and learning data are unchanged. Regeneration uses the established CLI and validates the resulting artifact before installation; browser acceptance remains distinct from compiler and native database evidence. Original glyph JSON and the Arphic licence are retained as generator source inputs, with exact source revision and file checksums.

## CJK Decomposition and Git acquisition (2026-12-01, approved)

Use CJK Decomposition under Apache-2.0. Centralize Git operations in the CLI GitProvider and keep db-gen offline. First explicit acquisition resolves the archived branch or uses an exact supplied commit; subsequent operations verify the immutable recorded pin and checksums. Preserve upstream notation and intermediate nodes. Project only supported layouts, with no authored production fallback. Initial pin and native validation remain pending.

## R724 conditional Word Set persistence

Learning activation selects the storage provider. Transfer verifies the destination before changing activation; recovery preserves conflicting snapshots. Progress-only wipe preserves user collections. No dictionary rebuild is required for these personal schema additions.

## Filesystem vocabulary taxonomy and DDL-only schema creation (2026-12-02)

The vocabulary category definitions are authored in a single checksum-pinned CSV, with stable category identifiers and explicit semantic inclusion and exclusion rules. Database reference-data import is separate from schema creation; the classifier consumes the same catalogue, and publication copies actual reference rows rather than regenerating them. Existing category identifiers and historical classification provenance are preserved. The changed classification instructions use a new prompt version.


## Curated data crate scaffolds (2026-12-02)

The user approved adding `zipeek-data-protocol` and `zipeek-data-compiler` only, without implementing their internals. Protobuf dependencies, schemas, authoring commands and database integration are deferred.

## Hanzi Writer Git object acquisition (2026-12-02, approved)

Replace the extracted Hanzi Writer corpus and sparse checkout with a bare Git object cache, pinned commit/tree enumeration, explicit batched acquisition of missing blobs, and streaming checksum-verified import in bounded transactional batches. The explicit CLI preparation command may invoke the db-gen stroke-specific Git adapter; generation remains offline and the separate CJK Decomposition GitProvider is unchanged. Preserve the exact revision, source-index bytes, member digests, licence, geometry and schema. Source archives retain the metadata and exclude the cache and extracted JSON. No new dependency, unrelated dataset, database schema or runtime changes are approved. Native compilation and actual upstream acquisition remain acceptance gates.

## R733 source cleanup (2026-12-02)

Remove the db-gen build script; parse the pinned embedded category CSV once within reference data and retain typed validation and taxonomy version 3. Replace the October CC-CEDICT source with the supplied November 29 snapshot, preserving its exact bytes and licence. Do not transfer old source-line classifications to changed input bytes. Remove the obsolete standalone WebSocket diagnostic.

## R735 stable category identities and hierarchy (2026-12-02, approved)

Preserve original 210 IDs in original CSV order and allocate named entities 211–230 as proposed. Allocate remaining IDs explicitly, ending at 573 for this checkpoint. Keep original definitions and parents; new descriptions are authored inclusion/exclusion criteria. Numeric IDs and parent IDs are canonical for the catalogue. Keep retired rows and do not reuse IDs. Support arbitrary-depth hierarchy in import, artifact publication and filters. Existing sense-category slugs remain valid until canonical lexical schema work. No automated semantic decisions or dictionary record changes. Manual review across the source corpora and numbered JSONL/Protobuf compiler remain subsequent work.

## Canonical lexical protocol (2026-12-02)

Approved R736 scope: stable numeric lexical/sense/category identities, manual review of five lexical sources, sense-level grammar-pattern references and structured lexical properties, temporary numbered JSONL batches and eventual canonical Protobuf dataset. No semantic automation. See [lexical protocol](../../dictionary-data/schema/lexical-protocol.md). Rust codec dependency selection, exact JSONL compilation/export contract, coverage auditing and integration remain separate work.


## R737 lexical compiler and source-coverage ledger (2026-12-02)

The user approved proceeding with the offline data compiler and Prost. Use existing Serde/serde_json and buffered standard-library I/O rather than a JSONL-specific dependency; pin Prost 0.14.4 and reuse the already locked CSV and SHA-256 packages for structural source verification. Keep checked-in wire types and no build script. Numeric snapshot-relative source record identities, explicit omissions, active/retired identity high-water ledger and pinned metadata preserve the manual editorial workflow. The JSONL batches and metadata are temporary; the compiled Protobuf must support export without losing editorial information. No semantic automation, no database integration and no original dataset removal. Final compilation requires reviewed entries, complete source coverage and approved referenced-source licensing. See [lexical protocol](../../dictionary-data/schema/lexical-protocol.md).

## R740 editorial batch convention (2026-12-02)

The user approved up to 1,000 canonical entries per numbered JSONL file, with partial files carried across sessions. Export uses the same maximum. Linguistic decisions remain manual; source retrieval and structural checks are mechanical. Root-level maintenance scripts are removed in accordance with the incoming Codex cleanup; preserve web scripts and pinned source datasets.

## R741 curated lexical authority

Approved: Protobuf is the sole lexical input to db-gen, raw source locations unchanged; partial corpus is valid in development. No new views. Use existing driver bulk statements until Appender support is verified.

## Canonical lexical schema consolidation (2026-12-02)

Approved: a single lexical entry table, normalized senses and relationships, derived Han/scalar counts, explicit row mappers and no new views. Query-time projections serve existing consumers; search projections are retained for indexing. Original editorial source locations remain unchanged.
