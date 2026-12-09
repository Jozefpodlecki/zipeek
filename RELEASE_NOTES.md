# R818 WIP — Courses world integration

Archive: `zipeek-R818-WIP-courses-world-integration-20261208-214953.zip`

Base: `zipeek-source-0.1.0-20261208-210717.zip` (Codex R817 architecture).

- Integrated V28 transparent native SVG, preserving all 392 feature paths. Populated nine geographical regions and 315 initial set associations; 77 unassigned features are decorative.
- Replaced broad character and radical sets with 86 Unicode radical-classified character collections and 17 radical stroke groups. Retained 3,034 characters and 214 radicals. Split Pinyin into 12 authored sets; 100 vocabulary and 100 grammar sets retained. Initial associations are deterministic editorial drafts.
- Courses mounts bundled SVG once, uses theme tokens, pointer/pinch/wheel pan and zoom, keyboard navigation, selection and contextual paginated material previews. Existing acquisition repository persists ownership; assigned acquired locations are subtly tinted.
- Updated source manifest, owning documentation and existing fixture expectations. No dependency changes. Dictionary regeneration required; superseded acquisition IDs are incompatible.

Verification: source asset identity/path correspondence, CSV references and modified manifest hashes checked during packaging. Rustfmt, compilation, Cargo tests, browser/desktop acceptance, database generation and Docs index regeneration not performed by request.

Outstanding: Practice acquired-material source consumption, full Pinyin example display, spatial keyboard navigation, camera frame coalescing, future build-time SVG reconciliation and six-theme runtime acceptance. Editorial review of associations and character grouping needed. No claim of completed production acceptance.
