# Hanzi writing domain crate

`crates/zipeek-handwriting` owns portable geometry, ink capture, comparison, elastic matching, sequential grading, configurable ordered-stroke recognition and logical animation phases. It has no dependencies. `crates/zipeek-hanzi-writing` owns Han character policy, Hanzi Writer reference conversion, the Han recognition policy and the guided activity runtime. It depends on the portable engine only. `crates/zipeek-hanzi-writing-web` owns the shared board, replay, canvas rendering and controls; service integration remains in the host. The engine is reusable, but its existing sequential grading defaults are not validated for other scripts.

## Boundary

- `geometry`: validated two-dimensional points, ordered strokes, extents, CSS-client-to-normalized canvas coordinates, normalized-to-backing coordinates (including high-DPI canvases), deterministic arc-length resampling and translation/uniform-scale normalization.
- `input`: pointer-specific pen capture, duplicate sample suppression, completion, cancellation, undo and clear. It deliberately does not capture pointer events or assign pressure/touch semantics.
- `comparison`: a deterministic order-sensitive geometric distance diagnostic for equal stroke counts. Results are **not** correctness scores, HSK evidence, stroke-order certification, or a basis for grading without calibrated reference data and evaluated thresholds.

## Recognition and reference policy (R845-W5/W6 source WIP)

The portable engine accepts ordered strokes, opaque candidate labels and an explicit `RecognitionPolicy`. The policy specifies each coordinate axis, input stroke and point limits, result count, stroke-count tolerance and minimum extent in the respective coordinate units. The existing eight-point descriptors, distance metric and deterministic label tie-break remain the same. The Han adapter supplies downward input coordinates, upward source reference coordinates, 32 strokes, 20,000 points, eight results, a one-stroke tolerance and one-unit minimum extents. The Han repository derives its query bounds from the same policy and continues decoding raw source medians; do not pre-invert them with the guided-writing reference adapter. The generic ranker does not assume Han character identities or source coordinates. It remains an ordered-stroke algorithm, not a validated general-purpose recognition model.

Logical animation phases and epoch completions now live in the portable engine. Han `practice::WritingState` and `StrokeStudy` remain the activity adapter: they own selected character identities, request fencing, assistance and completion policy, and source-specific outline and median validation. SVG rendering and shared animation durations now belong to `zipeek-hanzi-writing-web`; timers, request fencing, pointer lifecycle, and feature composition remain in the host web workspace. Do not move Hanzi Writer's coordinate transformation or outline format into generic geometry. No plugin component is registered yet.

## Browser adapter contract

A Yew component should use a canvas element and pointer events. Read `getBoundingClientRect`, CSS dimensions, and drawing buffer dimensions, then create `CanvasTransform`. Call `client_to_normalized` for samples, record them using `InkCapture`, and on redraw map the normalized values back to backing pixels. Apply pointer capture and handle `pointercancel`, `lostpointercapture`, resize, and device pixel ratio changes. Prevent unwanted touch scrolling only on the drawing surface. Canvas rendering and hit-testing must not become core crate dependencies.

## Future test strategy

Rust unit tests cover pointer lifecycle and coordinate geometry using numeric fixtures, including invalid dimensions, NaN input, duplicate samples, wrong pointers, cancel, resampling, and reversible navigation state. Browser E2E should later verify pointer capture, touch-action, resize/DPR scaling, rendering and undo using controlled pointer events. Real stroke-order assessment needs a separately approved, licensed dataset and measured false-positive/false-negative rates. No DB schema changes are needed for the domain crate.

## Browser drawing workspace

- Added `/practice/hanzi-writing` as a separate, explicitly **unscored** preview accessible from Practice; the route does not require DuckDB. Character samples are temporary UI fixtures, **not** licensed reference stroke trajectories.
- `crates/zipeek-web/src/pages/hanzi_writing.rs` owns canvas drawing only. It uses `CanvasTransform` to map pointer client coordinates into normalized positions, and `InkCapture` for pointer ownership, duplicate suppression, completion, cancellation, undo, and clear. All completed and active strokes are redrawn from the same model.
- Rendering keeps the 2D backing resolution proportional to device pixel ratio (capped at 2048 pixels) and redraws on window resize, model changes, guide changes, or character selection. Pointer capture keeps a stroke connected when the pointer exits the drawing area. `touch-none` applies only to the writing surface.
- Known follow-ups: browser E2E for pointer capture, lost capture, DPI/resize, and touch; live dictionary vocabulary target selection; sourced stroke datasets, stroke-order feedback and independently validated assessment. Changing the target clears prior ink. No grades, scores, or session ledger writes are produced.

## Current guided handwriting display

The guided-writing route adapts the portable `practice::WritingState` for the active character, in-progress ink, and sequential grading session to Yew. The `WritingBoard` owns the rendering surface, while a visual-only `DirectionGuide` previews 25% of the next canonical median using arc-length interpolation, growing to 35% and 50% after successive rejections of the same stroke. A static fading amber stroke replaces the former start dot, and a small start anchor remains. The reducer counts per-stroke rejections and resets the count after acceptance, Undo, Clear or character loading. This overlay is suspended during drawing and playback, does not modify matching thresholds, and does not animate. Browser acceptance and touch/stylus calibration remain pending.

## Recognition and prompt boundary

`matching.rs` validates endpoint placement, net direction and plausible length before calling `elastic.rs` for constrained dynamic-time-warp alignment and symmetric robust path coverage. The latter relaxes timing/vertex alignment, not stroke identity. `session.rs` checks candidate scores against later reference strokes to give stroke-order feedback; indistinguishable overlaps advance in supplied canonical order. The web reducer exposes `StrokeRejection::message()` without leaking matcher internals into views. No handwriting input leaves the browser.

`WriteHanziOptions` in `zipeek-web` owns three independently persisted boolean prompt flags. `practice_exercise_settings/writing.rs` configures them; `practice/session_ui/write_hanzi_exercise/prompt.rs` renders dictionary-sourced word title metadata and reuses `ListenButton` / `SpeechService` for user-initiated `zh-CN` playback. The `HanziWriting` canvas and stroke loading remain isolated from word metadata. The new strict options format intentionally has no old-format reader.

## Hosted Practice ownership

The hosted wrapper lives in `practice/session_ui/write_hanzi_exercise/` with `loader.rs`, `progress.rs`, `prompt.rs` and `workspace.rs`. Word acquisition is bound to repository, source, seed and retry identity; a keyed child owns monotonic character progression. A completion action is accepted only for the current index and the terminal transition is emitted once. `hanzi/writing/practice/reference_request.rs` owns reference request cancellation guards; the existing handwriting reducer rejects results that do not match the pending request. The runtime now owns the request identity and rejects stale reference results; the web hook still guards unmounted work. The domain also owns validated `StrokeStudy` construction from supplied reference outlines and medians.

## Hosted writing character policy and canvas lifecycle

`zipeek-pedagogy::writing::WritingCharacterPolicy` owns the explicit optional character list. `WriteHanziOptions` persists the policy; preparation constructs ordered targets with their original character positions and excludes words with no eligible targets. Browser pointer capture retains the geometry at the start of a stroke. `canvas_resize.rs` observes the canvas element and window, invalidates only active capture when geometry or device scale changes, and triggers backing-store repaint. Each pointer sample independently checks geometry so an observer cannot arrive too late to prevent a mixed-coordinate stroke. Accepted strokes and the character reducer are not reset. Observer and window listener are disposed on unmount. Actual resize-during-input and DPR behavior await browser acceptance.

## Partial completion and assessed animation lifecycle

`zipeek-pedagogy::writing` defines the explicit 28-character exclusion policy, `WritingMode` and `PrefillAmount`. `WritingSession` owns an immutable prefilled prefix, sequential accepted/assisted scores and cumulative attempts. Prefix entries are never counted as learner attempts; undo cannot cross the prefix and reset preserves it. Hosted reset retains cumulative mistakes and assistance.

The reference request derives the prefix from the saved step seed plus character index. `WritingAnimation` is a mutually exclusive phase (`Idle`, `Accepting`, `Assisting`, `Demonstrating`, `FadingDemo`). The lifecycle hook owns one cancellable timeout, issuing a typed completion with the matching phase and epoch. The SVG overlay is a visual projection, never a source of scored progress. Accepted raw ink fades while the canonical outline reveals, and demonstration-only outlines fade after the hold interval. A new drawing can interrupt an active Watch demonstration; it cannot advance an unresolved acceptance or automatic assistance transition.

The handwriting evidence adapter emits the dedicated observational capability `HandwritingStrokeCompletion`; indexed character progression collects each result once and the host records an ordinary assessed exercise outcome. Recognition validation remains false. No matching thresholds, database schema or dependency versions changed. Native and browser acceptance are pending.

The writing evidence adapter and completion callback use the public `zipeek_pedagogy::learning::assessment::AssessmentEvidence` type directly. Practice keeps its session-store implementation private. The full application WASM check passes after correcting these two imports; native and browser acceptance remain separate.

## Portable activity runtime (R818 WIP)

`practice/state.rs` owns pointer-sample transitions, reference request fencing, accepted/rejected feedback, completion locks, undo/reset, assistance thresholds and demonstration transitions. `zipeek-handwriting/src/animation.rs` owns the logical phase and epoch contract, while web still chooses animation durations, schedules cancellable timers and renders the effects. `practice/study.rs` constructs the writing session from validated reference geometry and outline strings; service/DB decoding and canonical asset authority are unchanged. The host supplies its target count and converts the persisted `StrokeAssistance` choice to the existing threshold (three, five or disabled). No serialized preference, matching threshold, assessed evidence formula or reference dataset changes. The reducer preserves original ignored-action behavior; existing completion and rejection rules are retained at source level. Compilation and real-device verification are outstanding.
