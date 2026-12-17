# Developer, documentation and testing crates

Part of the [Crate responsibility register](../crate-responsibilities.md) contract.

## `zipeek-cli` — Developer and release tooling

**Owns:** Command orchestration for source archives, docs, database generation/publication, native and web builds, assets and integrity. Explicit developer acquisition of external dictionary inputs belongs to `resources/dictionary.rs`; compiler metadata retains lexical snapshot identity, and the optional lexical evidence service owns Kaikki indexing and lookup.

**Does not own:** Application runtime, native DuckDB linkage, duplicate generator implementations.

**Platform and state:** Native executable; owns invocation and archive/build coordination.

**Public consumer contract and placement:** Keep tool-specific operations in owning libraries and call them here.

**Manifest-declared workspace dependencies:** `zipeek-logging` (dependencies); `zipeek-native` (dependencies; no defaults; features: refinement); `zipeek-db` (dependencies; features: native); `zipeek-geo-assets` (dependencies); `zipeek-assets` (dependencies); `zipeek-core` (dependencies); `zipeek-docs` (dependencies); `zipeek-local-tls` (dependencies; features: native).

**Exact manifest feature declarations:** No explicit feature table.

Headless dictionary refinement owns CLI admission, explicit source selection, detached dry-run copies and report presentation. Native owns the shared stage-aware scheduler, run-local capability failure accounting, evidence and provider orchestration; DB owns the normalized operational capability/target registry, typed stable job keys, capability-scoped transactional claims, queue/history projections and mutation validation. The native scheduler and frontend use the existing typed capability codes, not numeric storage IDs. The compiler retains detached editorial checkpoint ownership; canonical enrichment validation belongs to the appropriate protocol contracts. Release CLI builds retain the development-only refinement restriction.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-docs` — Documentation parsing and search

**Owns:** Markdown and link handling, search/index data contracts, document catalogue metadata, grouping, search ranking and reading neighbours.

**Does not own:** Page rendering, network retrieval, agent policy execution.

**Platform and state:** Portable; parsed documents and search values.

**Public consumer contract and placement:** Services retrieves documents, web renders; regenerate index through tooling.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-e2e` — End-to-end acceptance harness

**Owns:** Managed browsers, fixtures, journeys, page objects, learner scenarios and the Appium Android device harness. Shared DOM operations belong at the test harness boundary; native contexts, selected-device ADB commands and Android evidence remain Android-owned.

**Does not own:** Production behavior, frontend inline unit tests, generated production data.

**Platform and state:** Native test tooling; owns isolated fixture/browser lifecycle.

**Public consumer contract and placement:** Keep acceptance and selectors aligned with actual behavior.

**Manifest-declared workspace dependencies:** `zipeek-image-server` (dependencies; no defaults; features: fixtures); `zipeek-static-server` (dependencies); `zipeek-ai-server` (dependencies; no defaults); `zipeek-ai-core` (dependencies); `zipeek-tts-stt` (dependencies; optional); `zipeek-pedagogy` (dependencies); `zipeek-local-tls` (dev-dependencies; features: fixtures).

**Exact manifest feature declarations:** `default` = (empty); `native-service-contracts` = `dep:zipeek-tts-stt`.

**Declared Cargo features:**

- `default`: No additional feature edges.
- `native-service-contracts`: `dep:zipeek-tts-stt`
