# CSS and Tailwind

The owning entry is `crates/zipeek-web/styles/main.css`, which imports Tailwind with explicit source scanning, tokens, base, layout, accessibility, animation and component styles. Shared UI, plugin, handwriting and game Rust sources are included through explicit sources. Generated CSS is not a source editing target.

- Use shared theme tokens (`tokens.css`, `cursor_tokens.css`) and existing UI semantic class contracts. Prefer Tailwind utilities and shared component APIs to ad hoc colors, inline styling and duplicate page CSS.
- Keep animation styles under `styles/animations/`; component-specific reusable rules under `styles/components/`. Preserve the plugin-owned handwriting and studio styles at their existing crate boundaries. Do not move feature business decisions into CSS.
- Preserve explicit dark and compact-matching variants, keyboard focus, reduced-motion behavior, high contrast and touch affordances. Avoid using only color for correctness or error feedback.
- Keep scroll ownership predictable; test narrow widths, short desktop viewports, zoom and long labels. Do not hide required actions or clip content to make a mockup fit.
- Verify the Tailwind build detects classes in the owning crate and inspect rendered UI at root and Pages paths. Do not hand-edit vendor/generated assets.

See [Yew](yew.md), [UI architecture](../../architecture/ui-architecture.md) and [accessibility](../../product-ux/foundation/ux-accessibility.md).
