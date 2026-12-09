# Courses world and material acquisition

Courses is a discovery and acquisition workspace at `/#/courses`, or `/zipeek/#/courses` on hosted deployment. The existing sidebar entry, graduation-cap icon, position, shell, header and window chrome retain their owners. There is no World destination, intermediate landing page, track tab, course lesson route, redirect or compatibility alias. Superseded Courses URLs receive ordinary not-found handling. Practice remains a separate application destination.

## Checkpoint boundary

R817 establishes the material, dictionary, acquisition, repository and route foundation. R818 WIP integrates the V28 atlas in the Courses viewport. The renderer uses `data-state="ready"` after inventory loading; native/WASM compilation and runtime acceptance remain pending. The transparent bundled SVG is parsed into a dedicated DOM host once on mount. Its artwork geometry is unchanged. The existing controller owns selection and acquisition; set previews are paginated on demand. Pointer and wheel gestures modify the SVG viewBox, with zoom constrained to 1–8×. Keyboard users navigate the assigned inventory using arrow keys and activate with Enter or Space. Theme tokens colour the same artwork in every preset. The panel overlays the map without resetting its camera.

## Domain and ownership

`zipeek-core::material` owns validated `WorldRegionId`, `WorldFeatureId`, `MaterialSetId` and `PinyinItemId`, the five acquisition kinds, typed material identities and inventory DTOs. Identifiers start with a lowercase letter, contain lowercase ASCII letters, digits and single hyphens, have no trailing hyphen and are at most 96 bytes. They are independent of SVG path indices, coordinates and appearance.

A material set has one material kind and ordered, unique members. A feature can expose several sets of different kinds. Several features can expose the same set. Acquisition means ownership of the set reference; it grants no practice, recognition, completion, mastery or proficiency evidence. Existing recognition terminology in the learning engine is a separate concept.

`Collection<I, M>` remains the mutable personal collection abstraction used by Sentence Sets. Curated immutable sets use relational membership and explicit authored order; mutable collection revisions and sorted personal member order are not imposed on curriculum.

## Dictionary schema

The current dictionary schema version is 6. The DDL in `zipeek-db/src/dictionary/schema.sql` is authoritative.

| Table | Responsibility |
| --- | --- |
| `world_regions` | Stable region identity, title and authored display order |
| `world_features` | Stable feature identity, owning region, title and order within its region |
| `world_feature_sets` | Many-to-many association and set order within a feature |
| `material_sets` | Stable set identity, kind, title, description and catalogue order |
| `material_vocabulary_members` | Ordered unique lexical-entry references |
| `material_grammar_members` | Ordered unique grammar-pattern references |
| `material_character_members` | Ordered unique character references |
| `material_radical_members` | Ordered unique canonical radical references |
| `material_pinyin_members` | Ordered unique Pinyin-item references |
| `pinyin_items`, `pinyin_examples` | Pinyin teaching content and ordered examples |
| `grammar_teaching` | Individually identified teaching examples linked to canonical patterns |

Every membership table has a real material foreign key and a composite foreign key to `(material_sets.id, material_sets.kind)`. Its fixed kind check prevents cross-kind membership. Primary keys, uniqueness constraints and positive positions reject duplicate identities, associations, members and ordering positions. The importer rejects empty sets and unresolved vocabulary readings. Positions define ordering and may contain gaps; they are not identities.

The superseded `courses`, `course_modules`, `course_lessons`, `course_lesson_examples` and `course_lesson_grammar` tables are removed. Rebuild the dictionary; no migration or old-schema reader exists.

## Authored sources

`zipeek-db-gen/data/materials/` contains `sets.csv`, the five typed membership CSVs, `pinyin_items.csv`, `pinyin_examples.csv` and `grammar_teaching.csv`. `data/world/` contains `regions.csv`, `features.csv` and `feature_sets.csv`. These sources are hashed and sized in `data/MANIFEST.toml`, verified before parsing and imported transactionally with deterministic ordering. Artifact publication copies the new tables after their dependencies, includes ordered world content in logical hashing and compares it after read-only reopening.

The authored inventory retains the 100 vocabulary and 100 grammar sets. R818 replaces the broad character and radical sets: 3,034 existing vocabulary Hanzi are grouped into 86 collections using the primary Unicode 17 kRSUnicode radical classification (frequent radicals individually, remaining radicals grouped by radical stroke count); all 214 Kangxi radicals are grouped into 17 stroke-count sets. The twelve authored Pinyin items each have their own set. This yields 315 material sets. No new teaching material is fabricated. The prior broad set IDs and paired Pinyin IDs are obsolete; regenerate the dictionary and reset old acquisitions if required.

The world inventory contains 392 V28 geographic identities in nine approximate geographical regions. The initial 315 feature-to-set associations are deterministic keyword/type-affinity drafts, with 77 unassigned decorative features including ten explicit reserves. These associations and radical-based groupings require editorial review; they are not a pedagogically validated curriculum. Geometry resides only in `crates/zipeek-web/static/courses/world.svg`, not in DuckDB. All three world CSVs and modified material files are covered by the existing manifest.

## Personal acquisition

`material_acquisitions` in the separate personal database stores only the unique material-set ID. Dictionary membership is never copied into personal storage. The immutable dictionary and mutable ownership remain separate stores, so the set-reference check belongs to `MaterialRepository::acquire_set`; no cross-database foreign key is claimed. The low-level storage operation validates identity syntax and persists ownership. Consumers must use the repository operation to establish dictionary existence and nonempty membership before acquiring.

Acquisition uses `INSERT ... ON CONFLICT DO NOTHING` and returns the authoritative owned-ID inventory. Native desktop operations run on the existing database actor and checkpoint personal storage. Browser operations share the existing personal-storage lock, transaction, checkpoint, explicit close and reopened readback. Explicitly saving ownership is independent of learning-recording consent. Storage unavailability remains an error and must never be shown as successful acquisition.

Old course-sourced Word Set ownership and lesson progress are no longer acquisition authorities. Personal Word Sets remain editable personal collections with their existing backup interface; current Word Set records have no course source field. Old course-bearing JSON backups fail current validation rather than being migrated. Obsolete lesson-progress storage is unread. Progress deletion may remove its obsolete local key. Acquisitions survive learning-progress deletion and are part of full personal database export/reset, rather than the Word Sets JSON backup.

Profile character/radical sets resolve owned IDs against database-backed material sets and fetch their actual members. They no longer derive ownership from recorded study events or persist copied collections as acquisition evidence. `acquired_members` provides a bounded, deduplicated typed membership projection for other consumers without turning ownership into proficiency.

## Repository and asynchronous contracts

`MaterialRepository` provides regions, lightweight feature inventory, feature lookup by ID, feature-associated sets, set lookup, paged typed membership, paged material previews, Pinyin examples, acquisition and owned membership. Inventory needs three dictionary queries (regions, features and set links) regardless of feature count and does not fetch dictionary membership. Preview and membership page sizes are validated independently of curriculum size. Missing features and sets are explicit optional results.

The Courses controller owns inventory readiness, selected identity, detail request epochs, shared owned IDs and per-set mutation state. Closing or changing selection invalidates prior detail results; changing dictionary sessions clears selection and invalidates pending details. Unmounted controllers ignore asynchronous presentation results. Acquired-ID snapshots merge monotonically so a late initial read cannot erase a successful acquisition. Storage remains authoritative; no persisted selected feature or viewport is introduced in this checkpoint.

## SVG integration contract

Before integration, reconcile one reviewed CSV feature inventory with the SVG feature-ID inventory. SVG interaction targets expose `data-world-feature="<WorldFeatureId>"`. Each selectable target must resolve to exactly one database feature; missing, unknown and duplicate IDs fail asset validation. A geographical feature may have several visual paths grouped under one interactive target. Decorative paths have no material identity. SVGs contain geometry and presentation, never material titles, membership, acquisition rules or curriculum definitions.

The renderer must satisfy the following requirements (runtime acceptance pending):

- Fill the available content viewport within the existing shell with no page heading, introductory prose, track tabs or container padding.
- Start with no selected feature; preserve pan, zoom and selected identity across panel opening/closing and appearance changes.
- Support pointer and keyboard feature selection, accessible feature names, visible focus, pan and zoom controls and appropriate narrow-viewport presentation.
- Open a contextual right-hand material panel without changing routes. Fetch sets and previews on demand. Acquire individual sets directly in that panel.
- Use meaningful icons with accessible names and tooltips for acquisition, acquired state, pronunciation, close, expansion and viewport controls. Show actual educational content as text.
- Keep geometry and IDs identical for Ink, Jade, Lavender, Maple, Midnight and Sunset. Appearance changes affect presentation only.
- Keep permanent course numbers, repetitive material markers, learning labels and instructional overlays off the map.

R818 uses a 1536 × 1024 viewBox. Spatial keyboard navigation, coalesced high-frequency camera painting, full Pinyin examples, Practice acquisition consumption, asset reconciliation during future builds, and appearance/interaction acceptance remain outstanding. The initial keyboard order follows database region and display order. Neither coordinates nor geometry are duplicated in the current schema.
