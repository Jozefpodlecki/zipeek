# Shell, layout, motion and styling decisions

Part of the [Web and UI](web-and-ui.md) contract. See [current product policy](current-product-policy.md) for superseding current requirements; dated entries are approval provenance, not implementation or acceptance claims.

## D24 Web shell and landing direction

**Status:** Approved 2026-10-27.
**Owner:** UX, [PRODUCT](../../product-ux/product.md),
[ARCHITECTURE](../../architecture/architecture.md).
**Index row:** [D24](index.md#current-approved-policies).

The user selected the shell/landing direction on 2026-10-27:

- **Palette:** neutral slate dark/light with blue accents.
- **Layout:** desktop left rail; compact mobile header.
- **Navigation:** shared Home/Practice/Browse links with active-route indication;
  brand links Home. Repository link, theme control, keyboard skip-to-content.
- **Landing:** prominent daily-word area followed by exactly three tiles -
  Practice, Browse, Random.
- **Attribution:** copyright footer plus required CC-CEDICT attribution.

Navigation/shell work comes first; dictionary-backed content remains A06/A12
and no daily word is fabricated. Daily-card fields and unrelated UX decisions
remain open.

Implementation status: A27 delivered the shell. Current UI uses agreed unavailable
copy for the daily word; actual selection is A12.

Superseded in part by D25's theme placement change.

---

## D25 Compact collapsible shell

**Status:** Approved 2026-10-27 by direct user request; supersedes D24's
theme-in-sidebar placement.
**Owner:** UX, [PRODUCT](../../product-ux/product.md),
[ARCHITECTURE](../../architecture/architecture.md).
**Index row:** [D25](index.md#current-approved-policies).

Amendments to D24:

- Remove decorative headers such as "Chinese vocabulary" and "A fresh starting
  point" and landing marketing filler. Do not restore them.
- Move theme to the top-right of a **permanent top panel**.
- Make the drawer collapsible via an accessible keyboard-operable toggle
  exposing `aria-expanded` and `aria-controls`; hidden navigation state is
  respected by assistive technology.
- Remove unnecessary vertical scrolling; use natural document scrolling when
  content genuinely exceeds the viewport. No global overflow hiding.
- Preserve functional page/card/action labels and access to drawer/theme controls
  in both expanded and collapsed states.

Implementation: A28 owns the amendment. A29 refines:
- no decorative tile arrows;
- `--topbar-height: 3rem` (48px) shared across grid/drawer/main;
- reduced footer padding;
- borderless resting theme control, with hover and focus-visible feedback preserved.

Drawer expansion state is AppShell-local, initially true, preserved across
routes, reset on reload.

---

## D26 Persistent landscape and loading presentation

**Status:** Approved 2026-10-27 by direct user request.
**Owner:** UX, [PRODUCT](../../product-ux/product.md),
[ARCHITECTURE](../../architecture/architecture.md).
**Index row:** [D26](index.md#current-approved-policies).

Reuse the existing unmodified landscape image as the shared loading and app
backdrop; compose light/dark surfaces with it; replace the clipped loading
treatment.

Requirements:

- The image lives **outside** Yew's `#root` mount point (fixed `.app-backdrop`
  before `#root`). Yew mounting, route changes, and theme toggles cannot remove
  or recreate it.
- At D26 the embedded WebP and bundled landscape had identical bytes. The recorded SHA-256 was
  `64fc1cb7d2b34ff89ff03f5cef4bcfe3df64eae9f27c6ca073f72e8d2e201f93`. Current preset illustrations are owned by `crates/zipeek-web/static/backgrounds/`.
- `main.css` provides theme-specific shade/surface/card-tint variables; surfaces
  are translucent with backdrop blur. `inline.css` holds critical backdrop/
  loading geometry so initial render does not depend on percentage height or
  wasm.
- Static HTML and Yew loaders share a small centered spinner/Loading panel with
  accessible status text and reduced-motion support. No artificial progress or
  loading delay.
- Reduced-motion preferences disable spinner animation; the landscape itself
  remains visible in both themes.

This is presentation work only. A06/A21 still own database initialization,
readiness, and retry. A30 implements D26; the actual DB readiness pipeline is
A06/A21.

---

## D29 Scoped UI state and motion (proposed)

**Status:** Requested 2026-10-27. A31 scoped theme/database state implementation
approved 2026-10-28; A37 selects the initial 150 ms fade-only profile on that
date. A32 implementation remains separate.
**Owner:** [UI_ARCHITECTURE](../../architecture/ui-architecture.md), UX.
**Index row:** [D29](index.md#current-approved-policies).

The user's 2026-10-27 code review requested modular e2e, scoped UI state, and
motion support. This decision records the *requirement*; the detailed plan in
[UI_ARCHITECTURE](../../architecture/ui-architecture.md) is a proposal, not approval
to add crates or change dependency features.

Approved requirements:

- Scoped read/command contexts and reducers; persistent database/theme providers;
  motion preference provider, small Animato adapter, interruptible route host.
- Preserve the user-added Animato 1.7.3 with `path`, `physics`, and `color`
  features. Do not enable `yew-csr` or add another animation library without
  explicit approval.
- Do not expose raw state setters as another feature's public command interface.
- Motion must not change canonical URL state, replay inputs, RNG draws, scoring,
  or Fixed completion.
- Honor reduced-motion preferences; essential semantic changes happen even when
  animation is disabled.
- No app-wide reducer containing every result list, input, and animation tick.
  Providers belong at the nearest shared ownership boundary.

A31 implements pure theme/readiness reducers, stable typed dictionary access,
read/command hooks and DatabaseBoundary separate from ownership above the router.
Browse/practice reducers are added with their concrete feature tasks. A32 owns
the still-proposed motion profile and route transitions. Choose motion profiles
before enabling Animato features; A31 changes no dependencies or features.

---

## D31 Tailwind-first component styling

**Status:** Required 2026-10-27; implemented by A35 on 2026-10-28.
**Owner:** [CODING_STANDARDS](../../engineering/coding-standards/README.md),
[UI_ARCHITECTURE](../../architecture/ui-architecture.md).
**Index row:** [D31](index.md#current-approved-policies).

Correct the drift from Tailwind to bespoke component CSS. Tailwind 4.3.3
remains installed/imported and built by Trunk; the drift is in *how components
are authored* - recent shell/card work uses bespoke main.css selectors instead
of utilities.

Requirements:

- Tailwind utilities are the default for layout, spacing, sizing, typography,
  borders, responsive rules and interaction states.
- Keep shared theme/design tokens in CSS where appropriate and consume them
  through utilities. Preserve the slate/blue palette and translucent landscape
  surfaces.
- Allow focused custom CSS for critical pre-WASM bootstrap styling, shared
  tokens, keyframes, or a concrete effect that benefits from it. A reason for
  one exception does not justify moving ordinary component styling into
  stylesheets.
- Do not hide the same bespoke component system behind blanket `@apply` rules.
  Factor repeated UI into Yew components and small explicit utility variants.
- Keep conditional variants as complete class strings Tailwind can detect; do
  not construct class names from fragments at runtime.
- Verify Tailwind 4 source detection for Rust/Yew files and remove obsolete
  conflicting rules as components migrate.

A35 owns migration with visual/behaviour parity: before/after screenshots at
`/` and the `/zipeek/` build, all five gates and Chrome coverage. Update e2e
selectors to stable semantic/data hooks when a styling class is removed.

This direction does not approve dependency upgrades, a redesign, or a new
styling framework. A35 completed the migration with root/Pages visual and behavioural coverage.

## A22 amendments to D24/D25 - 2026-10-27

Record these shell requirements for later implementation: navigation labels have
no numbering or active-route decoration, with aria-current="page" retained.
Move the existing repository icon/link into the single dot-separated footer row
with copyright and attribution, preserving its accessible name, link attributes
and licence notice. Do not replace the removed decoration with other chrome.

Daily-card fields are now recorded in UX.
The 400px width policy and Tailwind defaults are also specified there. Current
shell markup/CSS still reflects A27-A30; this amendment is documentation only.
D29 motion profiles and implementation review remain open.

## A31 implementation amendment - 2026-10-28

D29 state scope is implemented for the current theme and database consumers.
Read-only snapshots and named commands replace exposed status setters. Native
reducers reject stale and duplicate results; a synchronous request gate also
rejects results before old effect cleanup. Pending JS opens are logically
cancelled and stale successful handles disposed after settlement, using existing
async last-handle cleanup. No awaited shutdown contract is claimed. Theme DOM
and storage writes are effect-owned; rapid toggles use current reducer state.
DatabaseBoundary retains existing loading/failure visuals inside the stable shell.
Motion profiles, Animato integration and route transitions remain A32 proposals;
future feature state belongs with its UI task. URL/RNG authority is unchanged.

## A37 amendment to D29 - 2026-10-28

Approved initial profile: 150 ms fade-only route and drawer transitions, no slide
or scale. Query/pagination changes do not animate the whole route. Existing
practice feedback timings remain. Reduced motion commits movement/fades instantly
with semantic/color changes intact. Easing and phase allocation are implementation
details to review within that profile in A32, alongside cancellation, focus and
live preferences. This approval adds no Animato feature or dependency.

## D34 Static social cards and preview image

**Status:** Design and copy approved 2026-10-28 during A37; not implemented.
**Owner:** UX,
[PRODUCT](../../product-ux/product.md#product-requirements-by-owner).
**Index row:** [D34](index.md#current-approved-policies).

Use one static site-wide 1200×630 preview for Open Graph and Twitter/X large-image
cards, shared by all current hash routes. Reuse the existing landscape, dark slate
overlay, Zipeek wordmark and blue accent, without a round-specific word or score.
Approved title: "Zipeek - Chinese hanzi practice". Approved description:
"Look up Chinese words and practise hanzi, pinyin, and meanings."

A40 owns image creation and initial HTML metadata/asset validation before v1.
Keep /zipeek/ in canonical/image URLs and retain route-specific browser titles.
No dependency or hosting change is approved by this design decision.
