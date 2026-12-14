# Courses world and material acquisition

## Illumination projection invariants

Missing portions of an aggregate projection cannot mark a location complete. For features linked to multiple sets, illumination uses membership-weighted totals, counting each linked set's contribution; a shared set illuminates every linked location. The single luminance mask retains a visible unlearned baseline and adds feature silhouettes linearly. Copy geometry from bundled DOM paths rather than authoring or persisting an independent geometry representation.

Courses is a discovery and acquisition workspace at `/#/courses`, or `/zipeek/#/courses` on hosted deployment. The existing sidebar entry, graduation-cap icon, position, shell, header and window chrome retain their owners. There is no World destination, intermediate landing page, track tab, course lesson route, redirect or compatibility alias. Superseded Courses URLs receive ordinary not-found handling. Practice remains a separate application destination. The acquired vocabulary panel offers an icon-only Practice action opening the existing setup with that set and local Hanzi/meaning Matching preselected. Practice also exposes acquired vocabulary alongside Dictionary and personal Word Sets. Launch revalidates ownership, canonical vocabulary membership and dictionary eligibility, then snapshots the eligible IDs without creating mutable Word Sets. The current bounded snapshot supports up to 1,000 entries; this checkpoint limits acquired vocabulary to local Matching and Multiple Choice. The selected panel displays learned/total counts from the material projection; the map itself retains illumination without labels or counters.

## Checkpoint boundary

R817 establishes the material, dictionary, acquisition, repository and route foundation. R818 WIP integrates the V28 atlas in the Courses viewport. The outer renderer's `data-state` describes inventory readiness; the nested `courses-map-resource` independently reports artwork `loading`, `ready` or `failed`. The SVG remains a separate static asset and is fetched lazily for a mounted Courses map, validated, parsed once and attached to its dedicated DOM host. Its artwork geometry is unchanged. The existing controller owns selection and acquisition; set summaries are paginated on demand. Pointer and wheel gestures modify the SVG viewBox, with zoom constrained to 1–8×. Keyboard users navigate assigned features using directional screen-space centers and activate with Enter or Space; Home and End retain authored inventory order. Camera updates are coalesced to a cancellable animation frame. A cumulative four-pixel pointer movement threshold distinguishes dragging from activation. Map styling uses static Tailwind utilities and descendant/state variants on the Yew host, including theme cursor utilities; no feature-specific stylesheet is used. Theme tokens colour the same artwork in every preset. The panel overlays the map without resetting its camera.

The map canvas implementation is grouped under `courses/map_canvas/`. Its controller owns the camera, host reference and pending animation frame; wheel, pan, fit and zoom mutations share its repaint scheduling. Gesture state, directional keyboard navigation and DOM selection projection are private sibling modules. The canvas retains attachment/observer effect ownership and cleanup, and the existing artwork, geometry and progress contracts are unchanged.

### Artwork resource lifecycle

`courses/artwork/` owns a single reducer-backed lifecycle with an immutable expected inventory and checked revision. Requests depend on the stable typed feature identities, not selection, camera, acquisition, progress or appearance. Retry is admitted by the reducer only for the current failed revision. Completion and attachment failure are revision-correlated. Effect cleanup aborts obsolete HTTP requests; cancelled completions cannot publish artwork.

`zipeek-browser::http` owns reusable GET transport, response status, decoded body limits, cache policy, cancellation and typed failures. `StaticAssetClient` is injected once through the application environment and resolves validated relative `AssetPath` values using `BrowserDocument::asset_url`. The same client serves Docs and Courses. `WorldArtworkLoader` requests the SVG through that client and owns only artwork-specific validation/parsing. Courses passes typed feature identities, not raw Window or Document capabilities. The initial request uses browser caching; explicit retry revalidates the same URL. The SVG is not embedded in WASM.

Before attachment, the adapter validates the SVG namespace, viewBox, allowed elements/attributes and placement, unique IDs, the artwork/mask/baseline structure, all 401 authored elements, and the exact 392 feature IDs supplied by the typed dictionary inventory. Scripts, foreign elements, event attributes, external references, document types, missing/duplicate/unexpected feature IDs and malformed responses fail without attachment. The client checks decoded body chunks against a 16 MiB payload limit before copying them into the accumulated response; browser buffering and parsed DOM allocations are separate from this limit; the current source SVG is 8,121,409 bytes. The browser adapter returns an opaque validated artwork handle and an attachment guard that detaches only its own node on cleanup.

The ready canvas retains that same DOM node for the map's lifetime. Selection, panning, zoom, acquisition, illumination and theme changes do not fetch, parse or reconstruct the SVG. Existing illumination masks are initialized after attachment, and the existing camera and interaction effects retain their owners. Resource loading uses the shared spinner without visible loading labels. Failure uses shared error presentation with collapsed diagnostics and an icon-only retry control. Leaving and later re-entering Courses creates a fresh DOM lifecycle while the browser may reuse its separately cached SVG response. Debug/release WASM compiler checks passed; runtime acceptance was not performed in this checkpoint.

## Domain and ownership

`zipeek-core::material` owns validated `WorldRegionId`, `WorldFeatureId`, `MaterialSetId` and `PinyinItemId`, the five acquisition kinds, typed material identities and inventory DTOs. Identifiers start with a lowercase letter, contain lowercase ASCII letters, digits and single hyphens, have no trailing hyphen and are at most 96 bytes. They are independent of SVG path indices, coordinates and appearance.

A material set has one material kind and ordered, unique members. A feature can expose several sets of different kinds. Several features can expose the same set. Acquisition means ownership of the set reference; it grants no practice, recognition, completion, mastery or proficiency evidence. Existing recognition terminology in the learning engine is a separate concept.

`Collection<I, M>` remains the mutable personal collection abstraction used by Sentence Sets. Curated immutable sets use relational membership and explicit authored order; mutable collection revisions and sorted personal member order are not imposed on curriculum.

## Dictionary schema

The development dictionary schema version is always 1. The DDL in `zipeek-db/src/dictionary/schema.sql` is authoritative.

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
| `material_member_lookup` | Derived typed reverse membership, using recognition-domain identities |
| `material_progress_manifest` | Derived canonical member counts and SHA-256 membership fingerprints |
| `grammar_teaching` | Individually identified teaching examples linked to canonical patterns |

Every membership table has a real material foreign key and a composite foreign key to `(material_sets.id, material_sets.kind)`. Its fixed kind check prevents cross-kind membership. Primary keys, uniqueness constraints and positive positions reject duplicate identities, associations, members and ordering positions. The importer resolves vocabulary source record IDs to canonical lexical entries, excludes unresolved records and deduplicates aliases within each set; empty sets are rejected. Positions define ordering and may contain gaps; they are not identities.

The superseded `courses`, `course_modules`, `course_lessons`, `course_lesson_examples` and `course_lesson_grammar` tables are removed. Rebuild the dictionary; no migration or old-schema reader exists.

## Authored sources

`zipeek-db-gen/data/materials/` contains `sets.csv`, the five typed membership CSVs, `pinyin_items.csv`, `pinyin_examples.csv` and `grammar_teaching.csv`. `data/world/` contains `regions.csv`, `features.csv` and `feature_sets.csv`. These sources are hashed and sized in `data/MANIFEST.toml`, verified before parsing and imported transactionally with deterministic ordering. Artifact publication copies the new tables after their dependencies, includes ordered world content in logical hashing and compares it after read-only reopening.

The authored inventory contains 180 vocabulary sets covering all 125,568 pinned CC-CEDICT source records once at the authoring layer, 100 grammar sets, 86 character sets (3,034 Hanzi), 14 radical sets (214 radicals), and 12 Pinyin sets. The vocabulary groupings are initial definition-assisted editorial drafts, not validated learning curricula. Canonical membership counts differ from raw source-record counts after resolution and deduplication.

All 392 V28 features across nine geographical regions have exactly one material association. Ten reserve-prefixed identities are replaced with geographical names. Geometry remains in the bundled SVG, not DuckDB. All world and material authoring inputs are covered by the source manifest.

## Personal acquisition

`material_acquisitions` in the separate personal database stores only the unique material-set ID. Dictionary membership is never copied into personal storage. The immutable dictionary and mutable ownership remain separate stores, so the set-reference check belongs to `MaterialRepository::acquire_set`; no cross-database foreign key is claimed. The low-level storage operation validates identity syntax and persists ownership. Consumers must use the repository operation to establish dictionary existence and nonempty membership before acquiring.

Acquisition uses `INSERT ... ON CONFLICT DO NOTHING` and returns the authoritative owned-ID inventory. Native desktop operations run on the existing database actor and checkpoint personal storage. Browser operations share the existing personal-storage lock, transaction, checkpoint, explicit close and reopened readback. Explicitly saving ownership is independent of learning-recording consent. Storage unavailability remains an error and must never be shown as successful acquisition.

Old course-sourced Word Set ownership and lesson progress are no longer acquisition authorities. Personal Word Sets remain editable personal collections with their existing backup interface; current Word Set records have no course source field. Old course-bearing JSON backups fail current validation rather than being migrated. Obsolete lesson-progress storage is unread. Progress deletion may remove its obsolete local key. Acquisitions survive learning-progress deletion and are part of full personal database export/reset, rather than the Word Sets JSON backup.

Profile Word Sets combines acquired vocabulary and editable personal sets in one collection workspace, with a compact collection list, optional origin/search filters and one selected detail panel. Acquired rows are visibly read-only and use their existing paged member browser and Practice action. Confirmed removal releases only the personal ownership reference through the same typed acquisition operation, transaction and verified receipt on native and browser storage; dictionary membership and recognition evidence are preserved, and a collection can be reacquired. Custom collections continue through their existing repository and selected target. Renaming, adding and deleting members are never offered for acquired sets. The Hanzi, Radicals, Grammar and Pinyin subtabs under Profile Sets use the same collection workspace and read-only rows, optional collection search, selected member browser and confirmed ownership-only removal. All five consume the authoritative acquisition inventory and generated material summaries; collection search is local, and only a selected collection retrieves its individual members through database-backed 24-member pages and parameterised literal substring search. Members retain canonical typed identities. Grammar rows show authored explanations and the first teaching example; Pinyin rows show authored examples; Hanzi and radical collections reuse the existing unscored flashcard review, loading the selected set only. Courses and Profile share material summaries, committed progress counts and vocabulary Practice actions. Sets outside the current 10–1,000-word Practice snapshot bounds cannot launch that action. Non-vocabulary scored Practice is not provided by this checkpoint.

The existing application notification provider displays a success toast only after acquisition persistence returns an authoritative owned-ID receipt. Failed acquisitions surface the existing error toast and inline recovery. The acquisition control displays the shared spinner while pending and a checkmark when owned. The internal material-change bus remains the invalidation authority; Profile subscribes to it and refreshes its owned inventory. Ownership does not affect recognition.

Profile Backup & Restore provides a separate portable, versioned acquisition JSON export and additive merge, containing only validated material-set identities. The repository verifies all requested IDs against the current dictionary before mutation. Native and browser acquisition stores validate bounded unique IDs and insert the batch in a single transaction; browser storage checkpoints and verifies reopened ownership. The merge is idempotent and never deletes existing ownership or modifies learning evidence. Full personal database export also retains acquisitions; ordinary Word Sets JSON remains separate. The existing `acquired_members` projection remains bounded and deduplicated for other consumers.

## Repository and asynchronous contracts

`MaterialRepository` provides regions, lightweight feature inventory, feature lookup by ID, paged feature-associated set summaries, set lookup, paged typed membership, paged and filtered material previews, Pinyin examples, acquisition, owned set summaries, ownership backup/merge and owned membership. Inventory needs three dictionary queries (regions, features and set links) regardless of feature count and does not fetch dictionary membership. Preview and membership page sizes are validated independently of curriculum size. Missing features and sets are explicit optional results.

The Courses controller owns inventory readiness, selected identity, detail request epochs, shared owned IDs and per-set mutation state. Closing or changing selection invalidates prior detail results; changing dictionary sessions clears selection and invalidates pending details. Unmounted controllers ignore asynchronous presentation results. Acquired-ID snapshots merge monotonically so a late initial read cannot erase a successful acquisition. Storage remains authoritative; no persisted selected feature or viewport is introduced in this checkpoint.

## SVG integration contract

Before integration, reconcile one reviewed CSV feature inventory with the SVG feature-ID inventory. SVG interaction targets expose `data-world-feature="<WorldFeatureId>"`. Each selectable target must resolve to exactly one database feature; missing, unknown and duplicate IDs fail asset validation. A geographical feature may have several visual paths grouped under one interactive target. Decorative paths have no material identity. SVGs contain geometry and presentation, never material titles, membership, acquisition rules or curriculum definitions.

The renderer must satisfy the following requirements (runtime acceptance pending):

- Fill the available content viewport within the existing shell with no page heading, introductory prose, track tabs or container padding.
- Start with no selected feature; preserve pan, zoom and selected identity across panel opening/closing and appearance changes.
- Support pointer and keyboard feature selection, accessible feature names, visible focus, pan and zoom controls and appropriate narrow-viewport presentation.
- Open a contextual right-hand acquisition catalogue without changing routes. Fetch material-set summaries in pages of six sets, including canonical member counts and learned counts. The panel never fetches or renders individual words, characters, grammar patterns or Pinyin examples. Acquire individual sets directly in that panel.
- Render one compact card per acquirable material set, with the material-kind icon, title, member/learned counts and icon-only acquire, acquired, Practice (where supported), pagination and close controls. Do not show coordinates, generic landmark headings or item previews.
- Keep geometry and IDs identical for Ink, Jade, Lavender, Maple, Midnight and Sunset. Appearance changes affect presentation only.
- Keep permanent course numbers, repetitive material markers, learning labels and instructional overlays off the map.

R818 uses a 1536 × 1024 artwork viewBox. The camera starts in aspect-preserving viewport-cover mode with a bounded pan margin, recalculates its viewBox from the actual viewport, supports cursor-anchored wheel zoom, pointer and touch pan/pinch, double-click zoom, resize observation and a full-landscape fit control. The opaque themed Courses surface hides the competing application wallpaper. The overlay catalogue does not resize or remount the map. Directional keyboard navigation and coalesced camera frames are retained. Acquired vocabulary can launch local Practice. Build-time asset reconciliation, non-vocabulary Practice integration, and appearance/interaction acceptance remain outstanding. Neither coordinates nor geometry are duplicated in the current schema.

## Learned-material progress projection

Dictionary generation derives `material_member_lookup` and `material_progress_manifest` from typed memberships; canonical `character` membership maps to the `hanzi` recognition domain. The manifest fingerprints ordered member identities and records actual canonical counts. Publication and runtime schema checks include both tables.

Personal storage contains `learning_material_progress`, `learning_material_progress_dirty` and `learning_material_progress_state`. Progress rows store integer learned and total counts, membership fingerprint, projection version and projection timestamp. Recognition transactions mark affected typed identities dirty and advance a revision. The app-level material-progress provider under the pedagogical coordinator is the sole refresh scheduler. It initializes with the ready database, subscribes to learning notifications, coalesces invalidations while a refresh runs and retains previous committed rows on failure. Courses consumes the projection context and sends explicit retry commands to that owner; it does not refresh independently. Worker database isolation is unchanged. Missing or changed fingerprints rebuild affected rows; removed sets are discarded. A revision-guarded transaction publishes the projection and clears the processed dirty queue atomically. Learning resets clear the projection and its dirty state. Acquisition remains independent.

Learned means `learning_recognition.acquired`, not material ownership or averaged proficiency. Vocabulary and Hanzi currently have recognition support; radical, grammar and Pinyin totals are available but earned recognition is not yet implemented. They remain unilluminated rather than receiving fabricated progress.

Courses reads aggregate rows and maps each feature to its collection's learned/total ratio. The SVG mask keeps the underlying landscape visible at 35% opacity and increases the original linework to full opacity linearly with completion. Fully learned features receive a restrained accent glow using Tailwind variants. No per-feature percentages or badges are rendered on the map. The static artwork and feature paths are unchanged; acquisition does not control illumination. For future multi-set features, the current aggregation is membership-weighted and does not deduplicate an item shared across linked sets; current one-to-one associations avoid this ambiguity. Runtime rendering, projection latency and six-theme acceptance remain unverified.
