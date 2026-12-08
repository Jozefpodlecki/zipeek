# R816 WIP - Ambient DOM hardening

Archive: `zipeek-R816-WIP-ambient-dom-hardening-20261208-115535.zip`

Base: `zipeek-R816-WIP-shared-ambient-dom-20261208-110323.zip`

- Preserve the shared direct DOM engine for welcome and practice. Remove sequential vocabulary cycling: choose random words not present in the active field; avoid duplicate active glyphs and retain the completing word only when no unused word is available.
- Apply separate horizontal and vertical spacing (welcome: 50px and 58px) to account for the animated glyph footprint. Retain regional balance and existing mode-specific capacities.
- Commit the scene's respawn only after DOM replacement succeeds. Exclude failed initial mounts from occupancy. Rebuild after a failed replacement.
- Introduce explicit observer/listener ownership and cancellable frame-coalesced resize work. Observe live reduced-motion changes and fix the conflicting practice visibility utilities with `hidden motion-safe:xl:block`.
- Strengthen browser regression probes: actual CSS animation completion, repeated single-node replacement, duplicate prevention, geometry, reduced-motion transitions and atomic practice vocabulary snapshots.

Verification: 800 independent JavaScript layout simulations across eight viewport/panel configurations, with 20 respawns for each nonempty layout, passed region/spacing/uniqueness assertions. A focused Tailwind 4.1.10 CSS build and Chromium 144 fixture check across the eight layouts passed computed-style, bounding-box and reduced-motion assertions after correcting the conflicting visibility utilities. These are independent checks, not execution of the Rust/WASM application. Six changed/new browser probes passed JavaScript syntax checks. Fixture paths, archive inventory, dependency files and ZIP integrity checked. The project-pinned Tailwind 4.3.4 compiler, Cargo/Rustfmt/Clippy, actual application browser E2E and Docs index regeneration were unavailable or not executed. Unverified WIP; no dependency, database or learning-data changes.
