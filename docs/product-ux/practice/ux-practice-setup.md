# Ux Practice Setup

Fixed supplied WASM E0382 ownership errors in preset and translation component properties by cloning owned strings at both use sites. Writing character policy, mode, prefill, guidance and assistance now consume catalogue options and validate typed candidates. Matching column-order visibility uses catalogue relations and selected format codes. Build Hanzi assembly mode, distractors and complexity, Word Mosaics length and pairs, and narrative counts and story pinyin choices consume catalogue options through shared controls. Existing typed numeric bounds and story gap constraint remain. Boolean switches, remaining authored/phrase controls, global option admission, exact material suitability, presentation metadata, live recovery admission and aliases remain pending. No schema, dependency or storage changes. Cargo/rustc unavailable; compiler and runtime acceptance deferred.

> **Current approved target behavior:** [Vocabulary selection and exclusions](../../dictionary-data/vocabulary/vocabulary-selection.md), [profile portability](../../learning-practice/practice/practice-profile-portability.md). Older implementation descriptions below record prior contracts and may not match the latest approved behavior or verified source.


## Practice setup

- Offer HSK 2.0 levels 1-6 and HSK 3.0 levels 1-6 plus one combined 7-9 band.
  A word's membership can differ between systems. Do not show separate levels 8/9.
- Use the existing normalization defaults: Endless, HSK 3.0, level 1. A malformed
  level never selects all levels.
- Offer Endless and Fixed. Fixed has three count buttons: 5, 10, 20; default 10.
  No custom round-count input in v1.
- Show "Excluded words: N · Reset" only when N > 0. Reset clears
  saved/pending exclusions and generates a fresh practice URL without exclusions.
- Initial setup filters are HSK system + level. The URL supports PoS sets;
  a setup PoS picker is future work.

### Setup layout (UX-SETUP01)

Use a single scrollable column without decorative filler, in this order:

1. Activity: six variant tiles in a grid, three match and three MCQ. Each has
   an icon, label and subtitle: "Match four pairs" or "Pick the right answer".
   Select one or more with independent toggle buttons; keep at least one
   selected. The default set contains Hanzi to meaning only. Start chooses
   randomly from the selected set. Each subsequent round/question chooses a
   random selected type other than the previous type when more than one is
   selected; a single selected type repeats normally (D40).
2. HSK level: `HSK 2.0` / `HSK 3.0` segmented control, then conditional level
   buttons (1-6 or 1-6 plus the combined `HSK 7-9` band). Default level 1;
   no all-levels button.
3. Mode: `Endless` / `Fixed` segmented control. Fixed reveals count pills
   `5`, `10`, `20`, with `10` preselected; no custom input.
4. Start: one full-width primary button, with the exclusions/reset line above
   or beside it, shown only when the excluded count is greater than zero.

Do not add audio, example sentences or stroke order to setup.

## Current Practice Summary launch UI
The Summary step shows compact, editable exercise rows (format and substantive options), a compact vocabulary selection, and session length controls. Default matching column order and implementation-detail labels do not appear. Profile saving is optional and collapsed by default, with feedback preserved. Start practice keeps Summary stable while preparing the session and navigates immediately after successful creation; only the destination entrance uses the existing Animato stage system. Material and Summary show an icon and the eligible count, without redundant matching counts or technical preparation labels. Readiness checks use the themed spinner in the count or Start control instead of inserting a warning above the cards. Real validation failures appear below the configuration. The wizard is locked while launch is admitted. See [Practice readiness and motion](../../learning-practice/practice/practice-session-builder.md#practice-readiness-and-motion--r823). Honor reduced motion. While a newly created session is launching, the setup surface remains mounted even if the persisted session appears in the inventory; recovery is only eligible outside launch. Immersive Practice entrance and exercise exchanges use opacity-only motion, with scroll-safe focus and no duplicate workspace CSS entrance. Vocabulary exchanges retain the outgoing exercise while the next vocabulary pool and seeded quiz round are prepared. Only ready exercises exchange through Animato. The session toolbar and exercise region have a stable top anchor; incoming cards may grow or shrink naturally without recentering the workspace or reserving measured DOM heights. The temporary vocabulary label is never exchanged into view. Initial entry and resumption prepare data before mounting the exercise. Preserve legitimate scrolling for larger content and reduced-motion behavior. The leave dialog exposes accessible icon choices and retains Escape and safe default focus. Selecting discard directly removes the unfinished session without a second dialog.

## Active exercise generation failure

Generation waiting and failure use the same top-anchored exercise workspace. The waiting Character Hunt remains interactive; an outgoing assessed exercise is inert during vocabulary preparation and animation. The session exit X belongs inside the card. A failed generation offers an icon-only Refresh/Retry action with accessible name and tooltip `Retry`; no change-selection action, user-visible generation-attempt counter, or fixed three-attempt retry cap is present. Keep diagnostic details available without putting attempt numbers in the main UI. The Ink progress crane uses a wide illustration and a horizontal progress frame.

## Practice skill navigation and translation controls
The Exercises step uses skill category tabs in place of the former top-level Choose button. Categories filter the visible exercise cards without changing the selected exercise set; Configure remains available beside the categories.

Sentence Translation uses a shared reorderable word bank in its compact presentation. No visible "Word bank" heading, instructional drag sentence or "Chinese sentence with configurable pinyin" label appears. A checked Show pinyin option displays tone-marked pinyin immediately below Chinese source text, never below an English source prompt. Clear/Cancel and Check answer are accessible icon buttons. The exercise exit X is inside the stable centered card.

Ink Minimal uses a compact 3:1 transparent horizontal crane with plum-blossom embellishments and the existing progress reveal.

## Sentence Translation boundary-word assistance
The learner may enable **Highlight first and last words** only in Practice > Exercises > Configure > Sentence Translation. It is off by default and saved per Sentence Translation exercise configuration when the Practice session is created. The active exercise contains no hint toggle, extra start/end labels, or persistent legend. The first correct word receives `bg-accent-soft` with a brand-action outline; the last correct word uses a lighter brand-action tint and a dashed outline. All colors come from the active theme, including Ink Minimal and dark mode. Normal tiles remain neutral. One-word answers expose both hints to assistive technology. Hinted tiles keep their treatment when moved into the answer. No solution positions or first/last flags may appear in the rendered DOM as `data-*` attributes.


## configuration refinements

Compact shared controls use theme tokens and Tailwind utilities. Grammar selection uses a bounded search overlay, without curriculum filtering. Supported exercise-specific settings and limitations are recorded in the R720 release notes.
