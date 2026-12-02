# R742 WIP: canonical lexical schema and editorial batch 001

R742 WIP consolidates 48 physical tables to 40, merges lexical entry metadata, removes stored flattened English/POS and redundant lexical membership/display/proverb tables, retains search indexes, and extends batch 001 to 50 entries / 92 senses (162 unique source references). No new views or dependency changes. Native Rust, DuckDB, FTS and browser verification outstanding. Next: compile and validate updated 50-entry Protobuf, generate database, exercise normalized queries, and continue from CC-CEDICT source ordinal 27.
