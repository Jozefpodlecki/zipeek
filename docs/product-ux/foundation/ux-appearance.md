# Appearance and theme behavior

## Theme preference

The default is **System**, which follows operating-system light and dark appearance changes without a reload. A user-selected Light or Dark preference overrides System and persists. Preserve a previously saved explicit preference where feasible without requiring backwards-compatibility readers that conflict with the active-development policy.

The loading shell, database error recovery screen, route content, cards, header and footer must use a coherent theme; no avoidable flashing of the opposite theme. Contrast, selected-state clarity and focus-visible affordances remain usable in both themes. The landscape art can be retained with translucent overlays when text remains legible.

## Latin UI typography and text hierarchy

Inter is the preferred font for non-Chinese application text. The frontend uses a locally prepared Inter Variable font with Segoe UI and system UI fallbacks. The chosen Hanzi typeface remains controlled by `--hanzi-font` and `[lang^="zh"]`; switching the application font must not override that preference. The welcome headline uses Cormorant Garamond and decorative Hanzi use Ma Shan Zheng independently of the learner’s selected Hanzi typeface. The CLI prepares the pinned font packages under `static/vendor/fonts/`; startup does not request Google Fonts.

Use semantic primary (`--text`), secondary (`--text-secondary`) and tertiary (`--text-tertiary`) text roles, with secondary copy sufficiently prominent on translucent cards in light and dark appearances. Tertiary text is for nonessential metadata, not normal exercise instructions or error content. The active palette continues to own accent and selection colors. Measure contrast against the final composited surfaces for all six presets, including background imagery. Keep selected and disabled states distinguishable by more than color alone.

## Global header and footer

The top panel owns navigation, Zipeek branding, the [responsive cloud ribbon](header-and-dragon.md) and global controls. The approved future [Living Panorama](living-panorama.md) uses six independent theme artworks with shared discovery progression. It does not repeat page titles. The footer is centered within the main content region, excludes sidebar width and wraps accessibly on narrow viewports without overlapping the Practice reminder. Preserve mandatory legal attribution, Credits link and the repository link with appropriate accessible names and safe external-link behavior.

## Motion

The welcome and onboarding scene share a bounded adaptive CSS Hanzi field (up to 48 desktop glyphs, 20 on small screens), with region-balanced, panel-aware placement and invisible respawn. Practice retains its separate decorative renderer with at most 16 low-opacity positions in clipped margins outside the exercise workspace on wide displays. Multi-character vocabulary is vertical in Practice to fit the margins. New preference defaults enable it; existing explicit settings are retained and Settings → Exercises can disable it. Reduced-motion preference disables nonessential progress shimmers, tile movement and transition effects without removing state feedback. Reduced-motion Practice hides the decorative field; welcome retains a static low-opacity field. Themes, layout and status must be accessible even when motion is suppressed.

See [platform policy](interface-and-platform-policy.md), [global UX](../ux.md) and [acceptance](../../testing-quality/acceptance/approved-behavior-acceptance.md). A prior dark-default theme contract is preserved in historical source only.

## Theme cursors

Each of the six Appearance presets owns its native cursor artwork: lavender lotus, jade bamboo leaf, sunset folding fan, midnight crescent, ink brush and autumn maple leaf. Selecting a preset changes its cursor family automatically; display mode and density do not replace it. No cursor override, size or effect preference is stored. Settings and onboarding show the motif in the existing preset card. Onboarding previews the selected cursor immediately without persisting preferences until Start. The 32px SVG cursors use explicit 3,3 hotspots and native fallback keywords. Default, clickable, grab, grabbing, precision writing, unavailable and waiting roles are supplied through Tailwind CSS 4 theme tokens/utilities; progress shares waiting artwork with its own native fallback; text and specialized native roles retain their native semantics. Custom cursors are applied only for fine hover-capable primary pointers without forced colors. No pointer tracking, animation, click particles or cursor trails are introduced.
