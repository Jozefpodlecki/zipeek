# User experience


Icon-first presentation is the default: omit labels that repeat familiar icons, state indicators or visual progress. Use accessible names and tooltips, semantic theme tokens, and visible focus. Preserve meaningful exercise names, learning content and explicit errors or destructive confirmations.

Zipeek uses a consistent violet visual system, accessible controls, and a Chinese landscape aesthetic. Current product choices are described in the topic specifications below. Historical implementations and screenshots are not current requirements.

## Global visual system

- [Information density and icon-first controls](foundation/information-density.md): compact layout, labels, status and action selection.

- [Interface and platform policy](foundation/interface-and-platform-policy.md): navigation, copy, startup recovery, SEO and settings.
- [Accessibility](foundation/ux-accessibility.md) and [appearance](foundation/ux-appearance.md): readable text, keyboard support, system theme and reduced motion.
- [Header and learning progress](foundation/header-and-dragon.md): current HSK-target ribbon and approved [Living Panorama](foundation/living-panorama.md) replacement.
- [Credits](credits.md): distribution resources, licensing evidence and inspirations.
- [Screenshot-based review](references/ui-screenshot-review.md): approved changes derived from the working application.
- [Landing page](pages/landing-page.md) and [Browse](pages/ux-browse.md): individual screen contracts.

## Development diagnostics
Overview groups build, preferences, appearance, AI configuration and runtime details. The Storage tab combines browser-origin storage estimates and localStorage diagnostics with Personal database and Dictionary database panels on desktop, or browser OPFS inspection and Dictionary database on web. Database headings have no platform suffix. File paths have an accessible folder icon beside them; the web dictionary shows the exact manifest-selected download URL and an adjacent download icon. Native panels show existence, file size, connection access mode, WAL presence/size and modification time. Web shows the verified download size and read-only access; it does not imply that browser OPFS contains the dictionary. Refresh actions use accessible icon buttons and loading states. Raw user-agent text is expandable; navigation icons inherit the active palette. Origin quota is not physical disk capacity.

## Practice presentation

- [Practice setup](practice/ux-practice-setup.md), [Matching](practice/ux-match.md), [Multiple Choice](practice/ux-mcq.md), and [session summary](practice/ux-summary.md).
- [Shared Practice and outcome requirements](../learning-practice/practice/practice-outcomes.md) govern correct, partially correct and incorrect feedback, session completion and Skip and Replace.
- [Acceptance](../testing-quality/acceptance/approved-behavior-acceptance.md) lists testable criteria.

Sentence Builder provides drag-to-reorder tiles with a keyboard-accessible alternative and setup-selected automatic checking. Theme-specific creature progress appears above the current exercise within the local Practice workspace.

The global header omits active page and exercise titles where these merely repeat context. The current ribbon represents its configured HSK recognition target; the approved Living Panorama replacement uses validated Knowledge Points only when live scoring is available. A dedicated Practice shell supplies consistent feedback and navigation without forcing different gameplay layouts into one component.

The earlier dated UX compilation is retained only in historical UX notes.

For the approved Statistics 2.0 design, including the deterministic sample-data preview and the separate production evidence gate, see [Statistics product and interaction design](pages/learning-statistics-preview.md).


## Practice setup navigation and service feedback

Approved 2026-11-27: place the icon-only Back action at the left of the four-step Practice path widget. Place Continue at the right until Summary, where a Play icon starts practice. Keep accessible names, tooltips, visible focus and disabled states, and remove duplicate navigation controls from the summary and separate step footer. Preserve existing setup state transitions. Picture vocabulary warnings distinguish the saved text-model requirement from image backend readiness, link to the appropriate Settings section, and offer image-service retry. Warning actions wrap below the message on narrow screens. See [Practice setup](../learning-practice/practice/practice-session-builder.md).

Approved 2026-11-28: Practice Setup automatically discovers a loaded text model from the managed local AI endpoint when no text model is configured and the original external-provider default is unchanged. Do not replace a user-selected external endpoint or model. Retry discovery while Setup remains open. Continue to require a generation-capable image backend; a healthy preview-only image server is insufficient.

## Sentence exercise typography
Settings > Exercises contains Hanzi text size (Small, Normal, Large, Extra large) with a live sentence and tile preview. Apply it to Chinese prompts and tiles in sentence Practice without resizing dictionary entries, English words or navigation. Pinyin visibility is an independent exercise configuration setting. Transform Sentence uses the existing translation drop zone and word bank with icon-only undo/reset/check actions, theme-neutral feedback and keyboard reordering.

## Learning settings
General controls opt-in and automatic header animal visibility. Progression exposes existing assessment and replay settings; Review selects the evidence shown in Statistics. Data provides icon-only database export and confirmed progress reset. Keep statistics out of these panels; do not expose unimplemented mastery or scheduling controls.

## Application notifications
Notifications use active palette surfaces and borders, severity icons, and a compact stack separate from saved practice. Entry/exit transitions fade and shift subtly, with reduced-motion overrides. Warnings and exports have longer lifetimes than routine success messages; errors persist until dismissed. Desktop query export notifications show the actual file path and allow reveal/copy. CSV and JSON share a download icon with a format label. Browser notifications confirm download initiation only.

## Adaptive Home

Home prioritizes recoverable Practice sessions, course checkpoints and actual recorded activity. Disabled recording shows a concise optional invitation linking to Learning settings; enabled recording with no history encourages a first activity instead of displaying fabricated metrics. Loading, failures and running simulations remain distinct states. Reuse the existing statistics repository, notification bus and independently persisted course/session data. Word of the Day occupies a self-contained primary card, balanced with separate full-tile Practice and Courses actions. The Home dashboard does not repeat the navigation drawer as a shortcut grid. No scheduled-review count, daily goal or aggregate mastery percentage is implied.

## Drawer ordering

The default navigation order begins Home, Profile, Stats, Practice, Courses and Browse. Profile → Drawer Menu presents the persisted order with keyboard-accessible move-up and move-down actions, visibility checkboxes and a reset-order action. Reset preserves visibility preferences. Profile and Settings remain required; Debug is development-only and follows the user-configurable destinations. Compact drawer spacing fits ordinary desktop viewports; genuine short-height overflow remains scrollable. The mobile drawer remains off-canvas.

### Grammar autocomplete and selection

Render semantic grammatical-function icons, compact pattern labels, pinyin and descriptive titles in result rows. The active result exposes the authored structural formula and an existing linked course example (Hanzi and translation). Selected badges show the icon, short label and remove icon; retain the descriptive title as a tooltip and accessible name. Use icon-only pagination and actions with accessible names, and a compact numeric result range. Pending editorial entries retain their original title and neutral grammar icon; do not invent metadata. Grammatical structure token styling and highlighted example substrings remain follow-up work.
