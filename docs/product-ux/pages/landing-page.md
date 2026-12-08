# Landing Page

## Purpose and scope

Only new visitors to the root Home route receive a short first-visit landing experience. After entry, the adaptive Home dashboard exposes learning tools, Word of the Day and the appropriate learning-history state. This is not a mandatory account sign-in or a wizard.

## Entry and persistence

- On root `#/`, show the landing if `zipeek.preferences.v1` is absent and there is no existing local Word Set, course progress or excluded-vocabulary record.
- **Get started** opens theme and learning-history setup. **Start** commits the choices using the existing preferences and consent workflow, then mounts the operational application. No independent welcome marker is stored.
- Existing users and direct links bypass the landing. Once a deep link has opened the operational application, navigating Home in the same session does not reopen first-visit setup.
- A single dictionary provider is mounted above the entry boundary and retained when the operational application opens. The panorama and entry controls render while the dictionary initializes. The ready dictionary supplies decorative Hanzi; a failed or unavailable glyph query leaves the panorama and entry controls usable. The operational database boundary retains the existing loading, retry and error presentation.
- Speech, AI, Practice stores and providers, operational notifications, analysis and desktop maintenance are mounted only after entry and dictionary readiness. Browser/desktop lifecycle, storage admission, preferences, appearance and the Word Set repository needed by explicit learning consent remain shared. No onboarding listener or optional-service health poll is introduced.
- App startup does not write default appearance preferences merely to render the initial theme. Local storage and the existing storage admission gate remain required infrastructure.

## UI contract

- Full-screen continuous panorama interpreting Lavender, Jade, Sunset, Midnight, Ink and Maple; the source asset is `crates/zipeek-web/static/landing/panorama.webp`. The original six preset backgrounds remain unchanged.
- Centered neutral glass panel (52% opacity and 8px blur), Zipeek identity, **Discover Mandarin.** in Cormorant Garamond Semibold, smaller responsive description and a single **Get started** action. No product preview, promotional badge, privacy tagline, account label, drawer or footer.
- The welcome scene uses a bounded spatial field of decorative Ma Shan Zheng Hanzi (up to 48 on desktop and 20 on smaller screens). Measure the actual foreground panel and scene using `ResizeObserver`, with a conservative exclusion margin for glyph extent, upward drift and stage transitions. Partition the remaining area into up to eight regions, seed available regions before allocating additional glyphs by area, and sample separated positions using bounded best-candidate search. Glyphs fade independently over 7–12 seconds, with varied sizes (22–42px), peak opacity (0.28–0.46), drift (5–12px) and invisible respawn delays. Reposition at the zero-opacity animation boundary; if a region is crowded, retain a safe prior position. Density falls on smaller or obstructed scenes. The Hanzi repository still queries at most 256 distinct characters once per ready dictionary and shuffles the pool; no further database queries are needed for the animation. Reduced motion renders static faint glyphs. The glyph layer is hidden from accessibility APIs and cannot intercept input. Observers, listeners and stale query results are disposed or invalidated when entry unmounts.
- Keep the panorama mounted through onboarding; animate foreground stage changes using the existing Animato infrastructure. Onboarding uses a single neutral glass panel with six image-first theme tiles, an explicit accessible learning-history switch and a **Start** button with a play icon. No Back button. Theme selection immediately previews the existing appearance provider and cursor palette without writing preferences; Start persists the selected preset. The panorama remains unchanged. Existing consent persistence is preserved.
- A silent 15-second VP9 WebM loop (`static/landing/panorama.webm`) animates the existing panorama with periodic water, foliage, mist, starlight and petal effects. The original WebP remains visible until playback begins and is the fallback for errors or reduced motion. The video stays mounted through both welcome stages, pauses when the document is hidden, and is disposed on entry.
- Responsive cover cropping, keyboard-operable buttons and strong foreground contrast. The panorama is a local static asset and needs neither the dictionary nor an inference service.

## Verification

Source contract tests are not equivalent to a compiled/browser pass. Run Windows Rust/WASM checks, then verify first root visit, entry and reload, existing-user bypass, direct deep links, theme colors, touch/keyboard navigation and the explicit startup failure when localStorage is blocked. Do not reset actual learning data to test onboarding; use a clean browser profile or an isolated origin.

When enabled learning analysis identifies enough vocabulary with unresolved recall mistakes, Home offers Practice recall review. The Practice launch revalidates current evidence, exclusions and eligibility; the Home recommendation is not a due-date or mastery claim.

## Operational Home refinement

Home uses compact action controls for Practice, Courses and learning-history activation, retaining accessible names. Mobile navigation is an off-canvas drawer rather than wrapped navigation links. Browser acceptance remains outstanding.
