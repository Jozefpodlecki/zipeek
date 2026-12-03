# Manual lexical editorial workflow

This is the continuing data refinement task for agents. The goal is one authoritative canonical dictionary, manually reconciled across the five pinned source datasets. The compiler performs structural checks and serialization only.

## Sources and authority

Read [source inventory](schema/sources.md) and [lexical protocol](schema/lexical-protocol.md). Inspect all relevant records from CC-CEDICT, proverbs, idioms, historical gloss classifications and HSK. Do not treat October classification ordinals as current CC-CEDICT line numbers. Preserve source record contents, ordering and locations; line-ending normalization is permitted. Recorded SHA-256 values are informational provenance. The manually reviewed JSONL takes precedence over source disagreements; Protobuf is its compiled representation and DuckDB its generated read model.

## Review procedure

1. Read `AGENTS.md`, the compiler model and validator, and the current checkpoint in [Current state](../project-management/current.md). Run `cargo run -p zipeek-data-compiler -- audit` when tooling is available.
2. Treat an explicitly accepted classification checkpoint as the editorial baseline; do not repeat completed backfill. Start sequential acquisition at the audit's first unaccounted source record, preserving recorded pending decisions. If a classification backfill is explicitly outstanding, complete its recorded review range first. Retrieve related headwords, alternate readings and variants from all five sources. Check already curated entries to prevent duplicates. Exact lookup and structural counting are permitted; automated semantic classification and merging are not.
3. Decide each canonical entry, distinguish unrelated readings and homographs, group equivalent glosses by sense, and attach genuine abbreviations and variants. Preserve context-specific sense restrictions. Do not infer idiom meanings from constituent Hanzi.
4. Explicitly assess the grammatical function and semantic classification of every sense. Read inclusion and exclusion criteria in `crates/zipeek-db-gen/data/categories.csv`; choose meaningful specific categories, remove incorrect or redundant assignments, and assign independent domains only where each applies. Categories describe sense meaning, not POS, register, regional usage or expression kind. Inspect the sixteen-class POS taxonomy and actual grammar pattern definitions. Review HSK levels, qualifiers, regions, classifiers and grammar references where supported. Do not invent IDs, source records or unverified provenance. Do not copy historical classifications automatically or derive classifications from English gloss keywords.
5. Append one complete entry per JSONL line. Each numbered file holds at most 1,000 entries; do not open the next file until the current one is full. Allocate stable positive IDs from the metadata high-water marks. Existing IDs are never reassigned. Preserve source references, and document explicit omissions using the compiler contract.
6. Update metadata high-water marks when allocating identities; preserve metadata bytes when no supported value changes. Update the single current checkpoint with the exact contiguous classification review range, exceptions, next entry/sense, coverage and unresolved decisions. Preserve untouched JSONL lines byte for byte and never renumber identities. Validate source inventory, record counts, identifiers and relationships. Source checksum equality is not required for compilation. Run compiler validation and audit, then WIP compile after each substantial increment and generator verification where relevant. Report actual checks and blockers. Do not claim manual review of records not inspected.

## Classification and review status

Reviewed status requires explicit assessment of all applicable lexical fields, including semantic categories and POS. An earlier reviewed label is not evidence that classification backfill has occurred. Keep unresolved readings, source conflicts, sense correspondence and classification decisions pending; record the specific uncertainty in the affected sense's supported `usage_note` field. Complete supported corrections even when another aspect of the entry remains pending.

An empty category list can be appropriate for grammatical particles, classifiers, opaque bound components and meanings outside the taxonomy. Do not assign a word the category of the things it counts or the compound in which it occurs. A surname component is not itself a surname. Bare numerals are not automatically mathematical terminology; mathematical notation is a separate sense. Likewise, use anatomy for body parts and physiology for functions, rather than clinical specialties merely associated with them. Leave POS absent for symbols or bound components without an independently supported grammatical function; expression kind is not a POS.

The current protocol has no per-sense classification review flag or reason enum. Empty categories alone cannot distinguish reviewed absence, unresolved classification and unreviewed data. Preserve a concise review range and exceptional uncertainties in Current state, with meaningful sense notes where needed. Do not add unsupported JSONL fields or make semantic categories universally mandatory. Counts of empty fields across the entire corpus are not counts of editorial defects.

Record genuine uncovered semantic domains in Current state with representative sense IDs for later taxonomy review. Keep known meanings without a suitable category distinct from unresolved meanings or readings. Do not redesign the taxonomy or force a nearby category to increase coverage. Restrict form-specific HSK membership and sense associations to supported readings and usages; a generic variant cross-reference alone does not resolve every polysemous usage.

The compiler audit reports entry and sense category coverage, reviewed entries lacking categories, POS coverage, active taxonomy representation and category sense frequencies independently of source coverage. It requires structural validation first: invalid/retired category references, duplicate category references and unsupported POS values fail before a successful audit. Successful audits therefore report zero invalid references. Coverage percentages measure field population, not the linguistic quality of assignments. Human review remains necessary.

The final deliverable is a Protobuf dictionary. Temporary JSONL files can be removed only after complete source reconciliation, licensing clearance and verified lossless export/recompile. The compiler's export command restores editable batches.

## Commands

```powershell
cargo run --release -p zipeek-data-compiler -- validate
cargo run --release -p zipeek-data-compiler -- audit
cargo run --release -p zipeek-data-compiler -- compile target/dictionary-wip.pb --wip
```

Compilation safely replaces an existing output through a synchronized temporary sibling. Do not edit generated Protobuf directly. WIP compilation does not authorize publication of incomplete or unlicensed data. See [regeneration](schema/regeneration.md) for DuckDB generation.
