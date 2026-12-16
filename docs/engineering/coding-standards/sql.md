# SQL

## SQL layout

Consolidate static dictionary reference data in one `reference_data.sql` resource, with explicit target columns, multi-row `INSERT ... VALUES`, dependency ordering and set-based `INSERT ... SELECT` where appropriate. Execute complete SQL resources via the native database parser, never by splitting lines or semicolons. Batch execution does not manage transactions; static reference seeding needs no explicit transaction in the disposable generator database. Keep source-derived transformations separate and preserve their existing transaction policies. Use direct parameterized execution for one-shot bulk inserts, including conflict-tolerant inserts and short final batches. Require a cacheable prepared plan only when the same statement is deliberately reused; do not impose this requirement on one-shot operations. Report the target operation and batch dimensions on insertion errors without logging input values.

Use column-zero SQL in multiline Rust raw strings, uppercase SQL keywords, lowercase identifiers and functions, readable projections, and an indented `ON` beneath each `JOIN`. Indent nested queries and use explicit INSERT column lists. Inline single-use static SQL; extract reused or substantial expressions and use the query builder for genuinely dynamic composition. During development, rebuild incompatible generated databases rather than adding historical migrations solely for WIP revisions.

