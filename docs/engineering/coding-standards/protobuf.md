# Protobuf

The canonical dictionary wire schema is `crates/zipeek-data-protocol/proto/dictionary.proto`, using proto3 and package `zipeek.dictionary.v1`. The protocol owns lexical interchange; compiler and generator are consumers and must coordinate changes with that owner.

- Use explicit canonical identity, typed enums, repeated collections and presence where absence has meaning. Zero unspecified enum values are not evidence of a linguistic classification.
- Preserve intentional field numbers and enum values for the current contract. Never reuse a field number for an unrelated property casually. Development policy permits a clean approved representation change; do not add obsolete compatibility shims solely for earlier WIP formats.
- Distinguish wire schema from physical DuckDB schema and personal storage format. Do not change independent versions to match the dictionary's fixed development schema version 1.
- Validate normalized references, required semantic content, bounded collections and structural consistency at the producer/consumer boundary; successful decoding alone is not editorial or relational validity.
- Do not edit generated bindings as a separate schema authority. Coordinate compiler, generator, validation and artifact regeneration, and preserve source attribution.

See [lexical protocol](../../dictionary-data/schema/lexical-protocol.md), [data compiler](../../architecture/modules/data-compiler.md) and [regeneration](../../dictionary-data/schema/regeneration.md).
