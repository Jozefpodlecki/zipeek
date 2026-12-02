# Import rules

`zipeek-data-compiler` validates and serializes manually curated lexical records. `zipeek-db-gen` imports the compiled Protobuf dictionary as its sole lexical input. No raw-source fallback, automatic semantic classification, fuzzy merging or HSK inference is performed by the database generator.

Preserve lexical and sense IDs, written forms, readings, ordered senses, source references and typed relationships. Validate category and grammar catalogue compatibility before persistence. Use the existing repository's bounded bulk insertion and artifact verification.

See [editorial workflow](../editorial-workflow.md) for manual review rules and [schema](schema.md) for relational storage.
