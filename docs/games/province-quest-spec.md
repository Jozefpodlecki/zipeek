# Province Quest - approved feature contract

## Learning progression

- Easy: locate provincial-level divisions from their Mandarin names. Show optional Pinyin and English reference during review.
- Medium: identify provincial-level divisions, their administrative seats, and region outlines. No invented provincial flags: the majority of mainland provinces do not have distinct official flags. Official symbols may be shown only with verified provenance and licensing.
- Hard: locate prefecture-level administrative divisions (prefecture-level cities, prefectures, autonomous prefectures, and leagues). Select the parent province first and then pick from a zoomed provincial map so touch targets remain usable.

The historic figure of 333 prefecture-level divisions is not a permanent dataset invariant. Display counts must be derived from the pinned geographic source. The source must state its census date, provenance, licensing, coordinate reference system, inclusion criteria, name translations and administrative codes.

## Data and acceptance requirements

- Version and bundle the map polygons locally instead of relying on a third-party server at play time.
- Use stable region codes for matching; display Chinese names and properly sourced Pinyin independently of polygon labels.
- Review legally reusable boundary geometry before committing it to the source archive. A GitHub repository license does not necessarily sublicense its upstream geographic data.
- Support polygons with multiple disconnected areas and maintain keyboard, pointer and touch selection.
- Separate geometry loading from pure game-state transitions. One game reducer owns the current prompt, selection, mistakes, review state and continuation; setup owns difficulty, learning support, round limit and mistake allowance.
- Unit-test round generation and matching for every included code, including names that repeat at different administrative levels.
- Independently verify administrative seats/capitals; avoid using a single capital field for special administrative regions or municipalities without defining its meaning.
- No map route should be registered until a complete playable dataset and interactive hit-tested map are installed and validated.

## Gallery

The game gallery now shows six games per desktop page using previous/next controls, smaller cards and the same responsive grid. The gallery stays nine games until Province Quest is complete.

## Immersive gameplay presentation

Province Quest runs in the immersive game shell without the standard application header, drawer, or footer. The game provides its own accessible Exit and Settings controls. During play the map is the entire immersive viewport, with no surrounding game card or title. Floating non-modal progress (top left), settings/finish/exit (top right), navigation (bottom left), and question/review (bottom right) panels overlay the canvas. Answers stack vertically; the panel adapts to narrow screens and scrolls if necessary. Review uses distinct verdict icons with accessible text. The map remains interactive outside the panels; map panning uses pointer dragging and wheel zoom, with accessible button alternatives. Results and choices remain keyboard-operable and review messages identify correct and incorrect selections in text, not color alone. Semantic map colors derive from the active theme. Geography provenance belongs in the maintained Credits page and distribution notices, not as a persistent label inside the map.

## implementation boundaries

The `zipeek-exercises::province_quest::Session` domain remains the single scoring authority. The portable `ProvinceQuestState` runtime coordinates setup selections, map preparation phases and error states, active province selection, request invalidation, and session actions. The thin web reducer delegates to that runtime. Web still fetches map assets, obtains seeds, checks mount lifetime and schedules preparation; the runtime accepts completion only for its current request. The map owns only its typed viewport and pointer gesture state. Viewport math and drag thresholds are tested without browser APIs. Asynchronous load completion is accepted only for the active request generation. The UI retains keyboard map-region selection, immersive presentation and theme-driven semantic colors. Browser gesture acceptance remains necessary before considering the refactor complete.

## Hard-mode map navigation

The Hard-mode map renders a national overview immediately, rather than an empty map while waiting for parent selection. Selecting a province in the overview drills into its prefecture boundaries. The province selector lists only parent regions represented by usable prefecture geometry; an unpopulated administrative region must not produce a blank map. Returning the selector to its initial value shows the national overview again. Province navigation does not count as an answer.

The gameplay header uses accessible icon controls for leaving the game and opening settings, following the immersive game shell contract.

## map gesture refinement

The SVG uses `preserveAspectRatio="xMidYMid meet"`. Wheel anchors and panning must therefore use the rendered map scale rather than the full rectangular SVG bounds, which may include letterboxing. Wheel deltas are normalized by delta mode and clamped per event. Dragging begins after a cumulative movement threshold; pointer capture begins on the original pointer target immediately, preserving native region clicks and keyboard selection. The gesture owns capture until pointer release, cancellation, loss of capture, map identity change or unmount. The camera owns the live SVG viewBox and coalesces writes using one cancellable animation frame; the virtual attribute remains the stable base. Camera movement does not dispatch game actions or rebuild region paths per pointer event. A non-passive wheel listener is scoped to the SVG and removed on unmount. Panning is permitted at minimum zoom with bounded overscroll; region borders do not scale with zoom. Small incremental pointer moves must accumulate correctly. Zoom controls remain available as accessible alternatives.

## region component contract

`RegionMap` owns viewport transforms, mouse-wheel/pointer gesture state and suppression of clicks after a drag. Its child `MapRegion` component owns one SVG path's theme-based visual state, accessible region label, pointer click, and Enter/Space activation. Child props reference the existing `Rc<GeoDataset>` and a stable region index rather than copy potentially large SVG path strings. Parent and child preserve the `data-region` hook and forward stable administrative IDs, not names or display indices. The SVG root is obtained through its typed node reference. Pointer capture targets are validated before use. Use named local `MapPoint` values for cursor and pointer geometry. Runtime browser verification remains outstanding.

## Configurable runs and compact setup

The setup surface is centred within the immersive workspace and uses compact icon-led difficulty/support choices. Exit is inside the setup header; Start, finite location limits (5, 10, 20), endless mode and mistake allowances (0, 1, 2, unlimited) use accessible icon/value controls. Defaults remain ten locations and unlimited mistakes. The domain configuration is frozen for a run; the feature reducer owns preparation request identity, and loading disables configuration changes.

Endless mode replenishes deterministic question batches and avoids immediate repeated regions across batch boundaries. Finite runs require the full configured deck. A mistake allowance is inclusive: the first incorrect response exceeding it ends the run after its answer review. Manual Finish opens the results screen, counting the reviewed answer if present but never an unanswered prompt. Exit and Settings during play require confirmation because they abandon the run without recording. Completed results distinguish round limit, mistake limit, manual finish and deck failure. History records only answered regions, subject to the existing recording preference and evidence validation (10,000 answered rounds maximum per recorded result; gameplay itself has no such limit). No personal data or geography schema changes.

The initial/reset camera fits the geographic base bounds; automatic fitting to overlay-free space and multitouch pinch gestures are not implemented in this checkpoint. Browser verification must cover continuous dragging, release outside the canvas, accidental answer prevention, cursor anchoring at bounds, keyboard activation and narrow viewports.
