# SQL

## SQL layout

Consolidate static dictionary reference data in one `reference_data.sql` resource, with explicit target columns, multi-row `INSERT ... VALUES`, dependency ordering and set-based `INSERT ... SELECT` where appropriate. Execute complete SQL resources via the native database parser, never by splitting lines or semicolons. Batch execution does not manage transactions; static reference seeding needs no explicit transaction in the disposable generator database. Keep source-derived transformations separate and preserve their existing transaction policies. Use direct parameterized execution for one-shot bulk inserts, including conflict-tolerant inserts and short final batches. Require a cacheable prepared plan only when the same statement is deliberately reused; do not impose this requirement on one-shot operations. Report the target operation and batch dimensions on insertion errors without logging input values.

Use column-zero SQL in multiline Rust raw strings, uppercase SQL keywords, lowercase identifiers and functions, readable projections, and an indented `ON` beneath each `JOIN`. Indent nested queries and use explicit INSERT column lists. Inline single-use static SQL; extract reused or substantial expressions and use the query builder for genuinely dynamic composition. During development, rebuild incompatible generated databases rather than adding historical migrations solely for WIP revisions.


## Query and mutation boundaries

- Dictionary, personal repositories and generation SQL belong in their owning DB or generator modules. Runtime consumers use typed plans and parameters, not UI-supplied SQL. Keep native and WASM transport/decoding consistent.
- Use explicit projections and checked identity/nullable conversions. For ordered collections and pagination, define stable ordering and tie-breakers before applying a limit. Admit eligible candidates before sampling where the contract requires exact population.
- Mutations use the owning operation-scoped transaction, revision/identity guards and checked read-back. Do not nest independent transaction ownership or infer atomicity from separate writes. Preserve intentional physical schema and generated-asset boundaries.
- Validate empty inputs, duplicate/reference conflicts, rollback, stale revisions, integer bounds, Unicode scalar spans, and query result shape. Run actual DuckDB checks for changed SQL; whitespace comparison is not execution.

See [DB schema](../../dictionary-data/schema/db.md), [personal repository lifecycle](../../dictionary-data/schema/personal-repository-lifecycle.md) and [vocabulary selection](../../dictionary-data/vocabulary/vocabulary-selection.md).
