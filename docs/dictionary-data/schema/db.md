# Dictionary database

The canonical lexical dataset is compiled from manually reviewed JSONL to Protobuf. `zipeek-db-gen` imports that binary into a read-only DuckDB artifact, with independently pinned character geometry, Unicode, decomposition, category, grammar and authored course datasets. The raw lexical sources are reference evidence, not a fallback dictionary.

The source archive does not establish the contents of the locally installed database. Regenerate after editorial changes and inspect the generated manifest. The database generator validates the in-memory and published logical snapshots and reopens the artifact read-only before accepting it.

## References

- [Physical schema](schema.md)
- [Lexical protocol](lexical-protocol.md)
- [Editorial workflow](../editorial-workflow.md)
- [Source provenance](sources.md)
- [Regeneration and installation](regeneration.md)
- [Browser runtime](runtime.md)
- [Queries](queries.md)
