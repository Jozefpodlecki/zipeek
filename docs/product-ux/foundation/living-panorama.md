# Living Panorama and Knowledge Profile

**Status:** User-approved visual direction; detailed design and 120-detail inventory specified. SVG artwork, runtime component, authoritative Knowledge Points persistence and browser acceptance are not implemented by this checkpoint. Exact reward thresholds, seeded permutation algorithm and reward retention/reset semantics remain implementation decisions requiring approval. Existing Xiangyun header remains in production until the replacement is ready.

## Purpose and visual contract

The header is a miniature, evolving Chinese landscape, not a progress bar. Use one non-repeating, theme-specific SVG with a responsive `viewBox="0 0 900 40"`, capped at approximately 900 × 40 CSS px. The whole composition is visible from the start as muted silhouettes. Twenty independently addressable features enhance the existing scene as the learner earns Knowledge Points (KP). There is no left-to-right clip, progress width, line of dots, moving boundary, fill percentage or linear geographical progression. A lantern on the right may illuminate before the moon, a single star or another lantern elsewhere. A discovered group may change opacity, stroke, fill, shading, texture or restrained glow; base geometry must not shift. New detail layers may emerge without making the rest of the scene disappear. Two lanterns or stars can be separate discoveries.

Preserve elegant silhouette readability at actual 40px height. Use minimal SVG paths/gradients; avoid neon saturation, oversized decorative motifs, dense illustrative noise, repeated motifs and unnatural curled clouds. Natural mist is thin and horizontal. Midnight is indigo/silver with restrained amber; no pink cherry-blossom emphasis. Ink is primarily monochrome with sparse original vermilion accents. Light/dark display mode is independent of preset: adapt contrast via palette tokens, not different unlock histories. Render no text inside the landscape. Keep logo, navigation and theme controls usable without overlap. On narrow layouts shrink or hide the decorative landscape while retaining a compact Knowledge Profile trigger.

## Six presets and 120 named discoveries

[Machine-readable detail inventory](../references/living-panorama-details.json) contains all 20 stable group IDs for each of the six existing appearance keys. The ordered entries are design inventory, not a prescribed unlock order. Each group has a semantic name, approximate region and visual effect. Use distinct SVG groups with stable namespaced IDs, for example `midnight__pavilion_lantern_left`; bind enhancement state through a class or data attribute. No new theme setting is required. Preset keys and names match `zipeek-plugin-web/src/contexts/appearance.rs`.

| Preset | Scene | Palette and motifs |
| --- | --- | --- |
| Lavender Classic | Wisteria spring lake | Lavender mist, restrained wisteria, lotus, dragonflies, pavilion |
| Jade Light | Bamboo valley | Jade water, bamboo leaves, waterfall, moss, bridge |
| Sunset Warm | Golden evening horizon | Peach/gold horizon, boats, birds, warm rooftops |
| Midnight Blue | Moonlit mountain lake | Indigo mountains, silver moon, individual stars, pines, warm lanterns |
| Ink Minimal | Living ink-wash painting | Charcoal brushwork, negative space, boat, birds, bridge, restrained vermilion |
| Autumn Maple | Autumn mountain stream | Russet/gold leaves, stream, stones, warm lanterns |

Each of the 120 groups is an individual drawable enhancement. A random reveal never depends on the x-coordinate or adjacent group. Any dependencies must be visual only: for example the base moon is already visible as a faint outline, so its reflection may unlock independently without an invisible object being required. The user sees the *same* geometry at checkpoints zero through twenty. Do not reveal an entire left-hand or right-hand block or brighten all layers at once. Avoid using externally loaded assets or remote calls for the header.

## Progression and ownership

Use the [Knowledge Points specification](../../learning-practice/pedagogy/knowledge-points.md) as the only scoring authority. KP is not Elo, HSK recognition fraction, session-completion percentage or an exercise XP currency. All dictionary content remains available; only decorative enhancements unlock. No extra score for discovery or theme switching. The same number of earned discoveries applies to all six themes, so users never have to re-earn points for a new theme.

Proposed implementation (pending exact threshold and retention approval): map the authoritative global earned KP or approved KP threshold schedule to a discovery count in `0..=20`. Persist a seed and versioned permutation per profile/theme, or persist the actual ordered group IDs; use a deterministic, seeded shuffle once, independent of spatial order. Never reroll on hover, reload, route change, device theme or mode switch. Use the approved deterministic project RNG/hash conventions for runtime implementation; lock a golden vector before shipping. Avoid requiring simultaneous category-specific thresholds unless explicitly approved. Store personal discovery state only through the existing personal-data ownership boundary, not in the packaged dictionary. Prefer permanent earned decorative discoveries across temporary mastery relapse, subject to approval; define wipe/reset and policy-epoch semantics explicitly. Do not invent fixed KP values from design mockups: `6,200 KP`, `12/20` and threshold numbers in previews are synthetic. Current scoring engine is not live; fixtures/Simulator may demonstrate visuals but never unlock real rewards. Missing, disabled or loading evidence must not be represented as earned points; show an unscored/available-information state.

## Knowledge Profile popover

Hover over the panoramic trigger on a fine pointer to open a themed popover anchored beneath it. Also support click/tap, keyboard focus/activation, Escape, outside-click and focus return. Allow crossing from trigger to panel without dismissal; do not rely on hover alone. Close when navigation changes if appropriate. Respect reduced motion, forced colors, contrast and mobile space. Use responsive two/three-column layout on wide screens, a compact stacked panel on narrow screens, with bounded height and internal scroll only if needed.

- Header: total actual KP, discovery count (`n / 20`), theme-specific decorative emblem and clear loading/unavailable state. Avoid reporting an invented global Elo rating.
- Four-category radar chart: Pinyin, Hanzi, Vocabulary, Grammar. Each axis is earned KP divided by its own valid canonical maximum; missing/empty denominator is unavailable, not zero. Plot only when all axes are available, otherwise show the available breakdown. Use text/table equivalents for assistive technology and avoid misleading cross-category raw KP comparisons.
- Breakdown: category KP, maximum and percentage (when known). Use the exact canonical categories and dimensions from the KP specification. Do not assign proficiency labels or percentages without evidence. Keep component score formatting consistent with Stats; round only presentation.
- Discoveries gallery: 20 small scene details (e.g. 5 × 4 on desktop), unlocked tiles in theme colours and locked tiles subdued with lock icon; named focusable detail with description, status and actual threshold only if configured. Highlight latest earned detail with thumbnail and accessible announcement; no forced animation. Gallery order should be the persisted unlock sequence or clearly labelled catalogue order, not geographical progression.
- Footer: navigate to existing Stats route for detailed learning information. A dedicated discoveries view is optional; avoid inventing a duplicate statistics subsystem. Do not send private KP data to external AI or analytics.

## Implementation sequence and acceptance

1. Produce six SVGs with the exact 20 named groups from the inventory. Validate all IDs, `viewBox`, local asset loading, theme contrast and legibility at actual dimensions; no raster requirement. Ensure SVG IDs do not collide across component instances.
2. Build pure unlock selection and stable seeded permutation tests with zero, one, intermediate and all twenty discoveries, threshold boundaries, reload and theme switch. Define actual thresholds/retention policy before any durable write.
3. Add a Yew header component and theme-owned CSS; keep Practice creature artwork and current HSK target selection intact (move target control to suitable existing Stats/Profile location if replacement removes the header control; do not delete preference or recognition statistics).
4. Connect read-only real KP projections after the validated scoring ledger is durable. Implement explicit error, recording-disabled, absent-history and loading states. Simulator and test fixture states remain distinct.
5. Implement Knowledge Profile, accessible interaction and exact category score projection; retain E2E deployment paths `/` and `/zipeek/`. Test all six presets in both modes, non-spatial unlock order, stable details after reload, keyboard/mobile, focus, reduced motion, empty/error states, and independently assessed KP. No E2E or real data acceptance claimed until executed.
