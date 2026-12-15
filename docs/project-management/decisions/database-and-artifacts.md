# Database and artifact policy

## Current lexical authority

Curated numbered JSONL is authoritative during editorial work. The compiler validates the reviewed entries and encodes Protobuf; the native generator consumes only Protobuf for lexical content. Raw sources stay in their current locations for editorial evidence. No fallback import or automatic classification is permitted. The final canonical repository dataset is Protobuf after complete review, licensing and round-trip verification. See [editorial workflow](../../dictionary-data/editorial-workflow.md).

## D06 Sources and licensing

Preserve CC-CEDICT attribution and CC BY-SA 4.0 terms, the HSK notice and applicable third-party notices. Verify other sources before redistribution. Application licensing is separate. See [source inventory](../../dictionary-data/schema/sources.md) and [credits](../../CREDITS.md).

## D07 Physical schema

During development the physical dictionary schema version is always `1`. Structural changes require regeneration and installation, not version increments, migration or legacy readers. Validate the actual required tables and columns even for version-1 artifacts. Personal storage and interchange protocol versions are independent.

The canonical schema uses `lexical_entries`, stable numeric senses, structured glosses, forms, POS, categories, classifiers, grammar links, examples and provenance. Derived search and character tables are generated, not edited. No flattened compatibility dictionary, legacy fallback or new practice-specific views. Curated collection membership is a single typed relation; the recognition-domain membership view derives directly from the relation and does not duplicate persisted records. Language-specific collection names remain product labels; the shared target registry must retain canonical foreign-key integrity. See [schema](../../dictionary-data/schema/schema.md).

## Monolingual product dictionaries

A dictionary contains one target language, not a multilingual corpus. The same schema can serve independent products. Do not duplicate target-language foreign keys on every entry. Scripts, orthographies, transcription systems, varieties and explanation languages remain independent registries. Optional linguistic domains may be empty; linguistic applicability, dataset coverage and executable capability are separate. Graphic indexing is not morphology. Define replacement contracts and representative cross-language fixtures before replacing current Mandarin consumers. See [linguistic blueprint](../../dictionary-data/schema/linguistic-blueprint.md).

## D08 DuckDB WASM version

Use the exact approved package and native engine/storage pins in the manifests and generator policy. Do not change dependencies without approval.

## D16 Primary import and IDs

Stable positive lexical and sense IDs are allocated explicitly and never reused. Category IDs are stable numeric references. Grammar IDs use the existing catalogue, including zero. HSK systems remain independent. Do not infer lexical identity from row order or Hanzi alone.

## D18 Part of speech

The current sixteen grammatical classes are sense-level. Expression kind and qualifiers are independent. See [parts of speech](../../dictionary-data/schema/pos-mapping.md).

## D20 D21 D22 D23 Artifact generation

Source verification, deterministic logical content, artifact snapshot comparison and read-only reopening remain required. Binary file hashes are recorded for actual artifacts. Generation and installation are explicit operations; never edit generated database files by hand. See [regeneration](../../dictionary-data/schema/regeneration.md) and [reproducibility](../../dictionary-data/schema/reproducibility.md).

## D46 Personal storage

Keep personal learning data separate from the packaged read-only dictionary. Preserve explicit backup, reset and export boundaries.

## Hanzi Writer acquisition

Use pinned Git objects, acquire missing data automatically during database generation, reuse the bare cache and verify original bytes. Do not extract per-character JSON files. Offline reuse is supported when required objects are present.

## Category and character policy

Category hierarchy supports multiple depths and permanent IDs. Treat idioms and proverbs as lexical expressions, not compositionally inferred meanings. Character counts are derived from Unicode inspection. Traditional inventory and non-lossy character variant relationships remain open work.
