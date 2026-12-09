# Courses material authoring

Author material and world data in `crates/zipeek-db-gen/data/materials/` and `data/world/`. The generated DuckDB dictionary is the runtime authority. Do not add frontend lists, route-owned curriculum, module-count checks or SVG-owned material associations.

1. Add a stable set identity, kind, title, description and positive catalogue order to `materials/sets.csv`.
2. Add ordered, nonempty, unique membership to the corresponding typed CSV. Vocabulary selectors use exact simplified spelling and numeric Pinyin; other membership files reference canonical grammar, character, radical or Pinyin identities.
3. Keep distinct grammar teaching examples in `grammar_teaching.csv` and Pinyin explanations/examples in their material source files. Repeated examples do not require duplicate membership.
4. Once geographical composition is reviewed, author regions, features and feature-to-set associations in the world CSVs. Reuse set IDs across features instead of duplicating content. A feature can expose several material kinds through separate sets.
5. Update source sizes and SHA-256 hashes in `data/MANIFEST.toml`. Generate a fresh candidate dictionary through the existing pipeline. Missing material references, invalid kinds, duplicates, empty sets and malformed ordering fail validation; never silently omit them.
6. Run importer/domain/storage tests, artifact read-only reopening and logical reproducibility checks, native/WASM compilation and the relevant browser scenarios. Verify both hosting bases when changing routes.

Current broad character and radical sets are an explicit starting inventory, not a completed curriculum. Do not pad the world to a fixed feature count or author arbitrary coordinates while artwork is unfinished. The subsequent SVG implementation must validate its feature IDs against the database inventory.

The [Courses world specification](../learning-practice/courses/unified-world.md) owns schema, persistence, repository, checkpoint and SVG integration details. Structural validation does not establish pedagogical quality or proficiency.
