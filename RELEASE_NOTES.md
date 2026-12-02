# R731 WIP: Data crate scaffolds

Archive: `zipeek-R731-WIP-data-crate-scaffolds-20261202-135739.zip`. Baseline: `zipeek-R730-WIP-category-csv-schema-ai-probe-20261202-133256.zip`.

Added dependency-free workspace scaffolds for `zipeek-data-protocol` (empty library) and `zipeek-data-compiler` (no-op binary). No Protobuf schema, dependencies, compiler commands, data migration or database integration. Existing behavior and dictionary assets are unchanged. Root Cargo.lock includes the two local packages. Cargo is unavailable; compilation not run. No dictionary regeneration required.
