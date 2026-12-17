# Lexical data and database crates

Part of the [Crate responsibility register](../crate-responsibilities.md) contract.

## `zipeek-assets` — Source asset preparation

**Owns:** Source acquisition, verification, Git source objects, audio/stroke/decomposition preparation and input policy.

**Does not own:** DuckDB generation, browser asset playback, learning state.

**Platform and state:** Native build/tooling; source files and reproducible prepared assets.

**Public consumer contract and placement:** Do not modify generated assets manually; generator consumes validated results.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-data-compiler` — Lexical compilation and enrichment

**Owns:** Strict JSONL, source coverage, editorial validation, difficulty/classification and refinement generation, detached visual inference and checkpoints, Protobuf export.

**Does not own:** Learner data, database runtime, source acquisition transport internals.

**Platform and state:** Native tooling; owns curated intermediate data and compilation outputs.

**Public consumer contract and placement:** Refactor lexical refinement into explicit retrieval, decode, normalization and validation stages.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-logging` (dependencies); `zipeek-data-protocol` (dependencies); `zipeek-ai-tools` (dependencies); `zipeek-ai-client` (dependencies); `zipeek-ai-protocol` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-data-protocol` — Canonical lexical interchange

**Owns:** Lexical wire types, identity, coverage, difficulty, reusable visual contracts, visual proposal admission and deterministic discovery, validation, Protobuf/Prost codec.

**Does not own:** Database schema, AI workflows, application presentation.

**Platform and state:** Portable; validated interchange values.

**Public consumer contract and placement:** Version and validate interchange contracts here; avoid duplicated DTOs.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-db` — Database and persistence contracts

**Owns:** SQL, schema-facing row contracts, evidence queries, personal database, native/WASM backend execution, database transaction and connection invariants, normalized visual storage, shared visual reads and native transactional proposal admission; physical Practice catalogue schema, named role and variant relationships, typed configuration projections and relational parameter/default/preset resolution, and shared typed native/WASM reads; canonical learning-target and collection type registries, shared collection membership and recognition-domain projections.

**Does not own:** Generic browser OPFS, Web Locks and JS interop, Yew, service transport, UI models or learning workflow policy.

**Platform and state:** Native and WASM backend features; database connections and transactions consume platform capabilities without taking their ownership.

**Public consumer contract and placement:** Use the target-specific browser storage capability for WASM OPFS and Web Locks; keep DuckDB-specific memory-trap classification, SQL, statement/transaction lifecycle and durable validation here. Native `DatabaseSession` owns parser-backed SQL resource execution and shared parameterized bulk statement execution; callers supply domain SQL and parameters.

**Manifest-declared workspace dependencies:** `zipeek-plugin-core` (dependencies); `zipeek-data-protocol` (dependencies); `zipeek-core` (dependencies); `zipeek-pedagogy` (dependencies); `zipeek-browser` (target cfg(target_arch = "wasm32"); dependencies; optional; no defaults; features: storage).

**Exact manifest feature declarations:** `default` = (empty); `native` = `dep:duckdb-neo`; `wasm` = `dep:arrow-array`, `dep:arrow-schema`, `dep:arrow-ipc`, `dep:wasm-bindgen`, `dep:wasm-bindgen-futures`, `dep:js-sys`, `dep:serde-wasm-bindgen`, `dep:web-sys`, `dep:zipeek-browser`.

**Declared Cargo features:**

- `default`: No additional feature edges.
- `native`: `dep:duckdb-neo`
- `wasm`: `dep:arrow-array`, `dep:arrow-schema`, `dep:arrow-ipc`, `dep:wasm-bindgen`, `dep:wasm-bindgen-futures`, `dep:js-sys`, `dep:serde-wasm-bindgen`, `dep:web-sys`, `dep:zipeek-browser`

## `zipeek-db-gen` — Read-only dictionary artifact generation

**Owns:** Schema creation, lexical/reference and visual dataset import, stroke/decomposition projections, checksums, artifact manifests and dependency-ordered visual and Practice catalogue snapshot preservation, including the seed and its structural completeness checks; canonical learning-target registration and deterministic collection membership imports and snapshots.

**Does not own:** Personal learning data, app runtime, curation decisions.

**Platform and state:** Native generator; owns generation transactions and artifact output.

**Public consumer contract and placement:** Keep generator deterministic; source and lexical policy belongs to assets/compiler/protocol. Generator repositories own insertion intent, data ordering and batch sizing, including graphic-unit registration in `GraphicRepository`; use the native database session for shared execution. Artifact snapshots preserve exact successful metadata inventories, including a legitimate empty lexical index inventory.

**Manifest-declared workspace dependencies:** `zipeek-core` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-db` (dependencies; features: native); `zipeek-data-protocol` (dependencies); `zipeek-assets` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-geo-assets` — Geographical artifact preparation

**Owns:** Geographic source retrieval, geometry, matching, catalogue and build outputs.

**Does not own:** Courses UI, learner acquisition policy, runtime camera handling.

**Platform and state:** Native tooling; owns geographic input/output preparation.

**Public consumer contract and placement:** Courses consumes accepted artwork/inventory; do not regenerate incidentally.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-lexical-sources` — Read-only external lexical evidence

**Owns:** Taiwan Mandarin and Shufa typed retrieval and settings, Kaikki indexing, provider projections and evidence adapters.

**Does not own:** Authoritative dictionary mutation, editorial decisions, UI.

**Platform and state:** Native; source caches and indexes, not learner state.

**Public consumer contract and placement:** Compiler and AI tools consume evidence without bypassing validation.

**Manifest-declared workspace dependencies:** `zipeek-ai-client` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-ai-tools` (dependencies).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).
