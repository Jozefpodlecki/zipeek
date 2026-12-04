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
- Twenty-eight decorative Ma Shan Zheng Hanzi positions on desktop (twelve on smaller screens) fade and drift independently in 6–10 second cycles, at 22–44px. The Hanzi repository queries at most 256 distinct simplified characters from dictionary word-character occurrences, ordered by HSK 3 level, frequency metadata, occurrence count and character. The bounded pool is shuffled once per welcome-scene load and positions cycle through disjoint subsets with small position changes at the zero-opacity animation boundary without further database queries. Reduced motion renders static faint glyphs. The glyph layer is hidden from accessibility APIs and cannot intercept input. Listeners and stale query results are disposed or invalidated when entry unmounts.
- Keep the panorama mounted through onboarding; animate foreground stage changes using the existing Animato infrastructure. Onboarding uses a single neutral glass panel with six image-first theme tiles, an explicit accessible learning-history switch and a **Start** button with a play icon. No Back button. Theme selection remains local to the form until successful entry; the selected preset is then applied and persisted. Existing consent persistence is preserved.
- Responsive cover cropping, keyboard-operable buttons and strong foreground contrast. The panorama is a local static asset and needs neither the dictionary nor an inference service.

## Verification

Source contract tests are not equivalent to a compiled/browser pass. Run Windows Rust/WASM checks, then verify first root visit, entry and reload, existing-user bypass, direct deep links, theme colors, touch/keyboard navigation and the explicit startup failure when localStorage is blocked. Do not reset actual learning data to test onboarding; use a clean browser profile or an isolated origin.

When enabled learning analysis identifies enough vocabulary with unresolved recall mistakes, Home offers Practice recall review. The Practice launch revalidates current evidence, exclusions and eligibility; the Home recommendation is not a due-date or mastery claim.

## Operational Home refinement

Home uses compact action controls for Practice, Courses and learning-history activation, retaining accessible names. Mobile navigation is an off-canvas drawer rather than wrapped navigation links. Browser acceptance remains outstanding.
