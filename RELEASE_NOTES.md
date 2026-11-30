# R711 WIP — Characters curvilinear mosaic and dedicated artwork (Windows-safe archive)

- Replaced only Characters/ Radicals course mosaic with a dedicated deterministic relaxed Voronoi geometry module using cubic Bézier shared-edge controls.
- Added Characters-only landscape at `crates/zipeek-web/static/courses/characters-radicals-landscape.png`.
- Characters mosaic references `courses/characters-radicals-landscape.png`.
- Vocabulary, Grammar, and Pinyin remain unchanged.
- The current Characters reveal opacity remains a selection-preview value; real per-course learner progress has not yet been connected.
- Rebuilt from the collision-free generated-practice source checkpoint, excluding third-party generated Hanzi Writer data trees that the previous archive inadvertently included. These generated data files belong outside distributable source ZIPs.
- Not compiled or run in browser; ZIP integrity and case-insensitive path uniqueness checked.
