# Interface and platform policy

## Copy, feedback and formatting

Zipeek uses **contextual** language: concise and instructional during exercises, modestly encouraging for genuine achievements. Use sentence case for titles, controls and messages. Give specific, actionable explanations for correct, partially correct and incorrect verdicts where the evaluator can justify them. Do not show unsupported evaluation confidence. Avoid redundant headings and repeated instructions. Use consistent plurals, time formats and numeric presentation.

Use `HSK 7-9` as the advanced-band label. Traditional Hanzi is a secondary display, not a change to dictionary identity or matching keys. Follow existing approved character display rules in their owning feature specifications. Honor keyboard, screen reader, responsive and reduced-motion behavior.

## Progressive disclosure and useful interface copy

Show text when it helps a person make a decision or recover from a problem, not merely to describe the current implementation state. A visible label must earn its place by explaining an unfamiliar action, identifying data, or communicating important information that cannot be inferred from the interface. Prefer discoverable, theme-integrated controls, clear grouping and progressive disclosure to permanent instructional paragraphs.

- Do not expose internal state names such as `Empty`, `Drawing`, or `Image added` as badges when the current content already communicates that state. Keep such state in typed application logic.
- Do not repeat a page title as a card heading or repeat the same instruction in the page subtitle, action panel and footer. A simple drawing workspace needs the canvas, meaningful actions and results, not prose explaining each step.
- Use disabled affordances for unavailable actions when the cause is obvious, rather than permanently showing messages like `Add input before submitting`. If an unavailable action needs a non-obvious explanation, place it contextually near that action.
- Prefer concise icon-only controls for familiar secondary actions such as Undo and Clear when supported by an understandable icon. Give them accessible names, visible keyboard focus, descriptive tooltips and appropriately sized touch targets. Do not rely on icon shape alone for unfamiliar or high-impact actions.
- Use visible loading feedback during actual waits, a clear empty state only when it helps orientation, and actionable error or recovery text only when a failure occurs. Do not render status chatter or success narration after routine edits.
- Present recognition uncertainty where it changes a decision, such as an unverified candidate; do not surround every result with repeated disclaimers. Keep verified dictionary facts distinguishable from AI suggestions.
- Privacy and consent information must remain accessible and timely. Preserve necessary disclosures at the point of consequential sharing or in a linked contextual explanation, rather than repeating long privacy paragraphs throughout the workspace. Explicit user-triggered uploads and existing privacy protections remain mandatory.
- Audit copy in desktop, mobile, light and dark layouts. Remove redundant text before shrinking fonts or tightening spacing; reduced reading burden is a design goal, not merely a vertical-height optimization.

These rules do not remove accessible names, validation messages, meaningful empty states, setup prerequisites, security disclosures, or error diagnostics. Screen-reader labels and programmatic state remain available even when redundant visible copy is removed.

## Form controls and shared interaction design

Zipeek must not expose unstyled browser-default selects, checkboxes, radios or pagination that clash with the active theme. Use one consistent, reusable control vocabulary for sizing, color tokens, disabled/hover/focus states and pointer/touch targets. Preserve native HTML semantics whenever possible while styling their presentation; a custom-painted surface is not permission to lose keyboard, label, focus, screen-reader or form behavior.

- Prefer semantic native input elements with theme-integrated appearance where their behavior is sufficient. For application-specific selection patterns, reusable Yew button-based checkbox or switch controls may be used only with complete accessible state and keyboard operation.
- Put reusable controls in the relevant shared UI layer when multiple features need them; avoid independently inventing one-off toggles and dropdowns per route. For prototypes that do not yet have consumers outside a feature, a focused feature-local reusable component is acceptable.
- For custom listboxes or select menus, support Escape, arrow keys, Enter/Space, focus restoration, selection announcement, click-away behavior and mobile touch before replacing a native select. Use the shared custom SelectField for non-editable selection and Autocomplete for editable suggestions; verify that full interaction contract before accepting a replacement.
- Keep filter values, pagination selection and checkbox state in typed reducer state when they affect multiple panels. Users should never need to infer a persistent selection from hover color alone.
- Test in Light, Dark, System, reduced motion, keyboard-only and narrow viewport states. Use design tokens rather than hard-coded colors.

## Appearance

Default theme preference is **System** and follows operating system light/dark changes live. Explicit Light and Dark overrides persist across sessions. Preserve existing saved user selections as feasible while respecting the project's development compatibility policy. Theme colors, including empty and disabled states, must remain legible.

## Startup and database recovery

If essential dictionary initialization or DuckDB loading fails, show a **blocking recovery screen** with a human-readable cause, Retry and optionally expandable diagnostic details. Do not enter the normal application with fabricated empty data. Retry must actually rerun initialization without erasing local settings, Word Sets or learning history. Genuine successful queries returning no matching words are ordinary empty states, not startup failures.

## Public discovery

Zipeek is a publicly indexed application. Maintain descriptive titles and descriptions, canonical URLs, appropriate indexing rules and Open Graph previews. Avoid exposing, indexing or sharing private session state, local learner data or temporary routes. Respect hosted `/zipeek/` paths and any development root-path routing differences.

## Engineering policy

Rust implementation code has **no comments**, including explanatory comments, doc comments, TODO comments and lint-allowance justifications. Prefer clear identifiers, types and module boundaries; document architecture rationale here in maintained documents instead. Dependencies should prefer current stable releases, but **any** addition or update, including transitive updates through `cargo update`, requires explicit user approval. Keep the root lockfile and locked checks. Never perform dependency upgrades incidentally.

## Desktop updates and model acquisition

The desktop UI includes a shared new-version widget with installed/available versions, Download & install, Later, progress and retryable errors, plus Settings > App updates. Checks run once at startup and manually when release configuration exists. Downloads and final installation require explicit actions; the installation screen blocks interaction until success or a native failure. Local service Settings expose model source/license/size information, explicit download/cancel/resume/retry and verified selection. Current STT and Live STT share one Qwen ASR model pack. Browser mode hides these native controls. The owning [desktop updates and model downloads specification](../../architecture/modules/desktop-updates-and-model-downloads.md) defines configuration, privacy, storage and remaining installed-app/model acceptance boundaries.

## Reset app

The user approved a Settings Reset app section on 2026-11-26. Its destructive action is labeled **Clear all data and start over**, explains permanent deletion and retained dictionary/model/exported files, and requires explicit confirmation. Reset must clear the browser/WebView and native personal stores that actually hold learner state; navigating to Home alone is insufficient. On full success, reload the deployment's landing page with onboarding restored. On partial failure, retain a visible error and Retry, without a success message or automatic transition to landing. Close other Zipeek tabs/windows before reset; active sessions block cleanup. See [personal storage](../../dictionary-data/personal/personal-data-storage.md#confirmed-app-reset-2026-11-26).


Confirmed Reset app also clears native model-selection preferences introduced by the model downloader. Downloaded model files, external model files and partial transfers remain on disk. Cleared selections restore existing service defaults on the next actual start.


## Settings workspace and confirmation dialogs
[Presentation](../pages/ux-presentation.md) is a production Settings section independent of Appearance and Development Diagnostics. Settings navigation adapts to the available Settings container width rather than the OS. At 48rem and wider the sidebar stays top-aligned and sticky; narrower panes show either the category list or the full-width selected section. The section query parameter is the navigation state; All settings returns to the category list, and browser history can return to it. Compact transitions scroll to the top and focus the visible navigation heading or return control. Theme cards and choice grids respond to their own container width. Native Services exposes saved provider preferences on Android and desktop, while managed process controls and app updates remain desktop-only. The saved remote host is not an active connection. Native Database settings use separate dictionary and personal resource cards, icon-led save/default actions, derived unsaved-change status and validated native preference persistence. The category is absent in browser mode; saved values apply after a full process restart. Startup budgets and environment overrides are disclosed, and profiling is opt-in. See [native query resources and performance](../../dictionary-data/schema/db.md#native-query-resources-and-performance). Explicit section entrance uses the existing stage animator with reduced-motion handling; the overview does not start that animation. Default Appearance remains a context-only view for wider panes. Provider form state is feature-local and typed; only explicit Save persists a preference. Feedback uses theme surfaces, line borders, accessible icons and concise diagnostic details rather than unrelated severity border colors. Reset, learning-data wipe, Word Set deletion and practice-session exit use a shared portal confirmation with a dimmed backdrop, focus containment/restoration, Escape cancellation and explicit confirmation. Existing reset and deletion scopes remain unchanged. Speech separates provider, models, playback sample, recorded audio lookup and archive inspection, and microphone diagnostics; unsupported provider and playback settings are not exposed.
