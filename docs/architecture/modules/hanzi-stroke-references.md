# Hanzi stroke reference and guided tracing -

## Architecture

Dictionary entry details expose the shared stroke preview. The Hanzi Writing workspace now uses the same packaged glyph data to validate handwriting one stroke at a time. It no longer treats every pointer release as a successful stroke.

- `zipeek-handwriting::match_stroke` samples the reference median and candidate trace by arc length. In addition to uniform samples, original reference and candidate vertices are checked against the opposite polyline at matching arc-length fractions, so short hooks and tight curves cannot hide between samples. It checks starting position, ending position, direction (including folded stroke reversals), stroke length, average geometric deviation, and peak deviation in the same normalized canvas coordinates. It deliberately does not independently normalize the two stroke shapes because that would ignore positional errors.
- `zipeek-handwriting::WritingSession` owns accepted stroke count, mistakes, rejection reasons, and completion. A rejected stroke does not advance progress. Undo removes one accepted stroke, and Clear resets the session.
- `zipeek-hanzi-writing-web/src/workspace/reference_request.rs` calls the injected `HanziRepository::stroke_study` for validated reference/session construction and applies the existing prefill policy. The shared dictionary stroke preview uses the same character-keyed repository for reference lookup. Requests from a previous character are invalidated on selection changes and stale results are rejected by character identity in the reducer.
- `zipeek-hanzi-writing-web::CanvasCapture` captures/releases pointers and emits typed begin, move, finish and cancellation actions to a caller-supplied callback. Its `WritingState` Yew reducer adapter delegates to `zipeek-hanzi-writing::practice::WritingState`, which owns ink, selected character, guide preference, loading status and graded session. Only the runtime finish transition can submit a trace to the pure Rust session. Shared `WritingBoard` renders the canvas/overlay; `WritingControls` renders action buttons using callbacks owned by the coordinator. A completed pointer gesture is not accepted by itself.
- `HanziWriting` renders the active pen trace on a canvas. An SVG overlay renders canonical stroke outlines. Accepted strokes snap to the exact sourced outline; the next expected outline and its starting point are highlighted when the guide is on. Missing or malformed reference data disables handwriting acceptance.

This is geometric guided tracing against canonical data, not optical recognition of arbitrary handwritten Chinese characters, recognition of alternative stroke order, or a trained handwriting model. The default matching thresholds are engineering starting values and need calibration with real mouse, touch, and stylus input to determine false acceptance and rejection rates.

## Reference data and licensing

The generated dictionary owns stroke geometry. The pinned index and original Arphic licence live in `crates/zipeek-db-gen/data/hanzi-writer-source/`. From the workspace root:

```text
cargo make db-generate
```

Database generation acquires the pinned Git commit and tree into a bare repository (`cache.git`), checks object presence without lazy fetch, and fetches only missing indexed blobs in bounded batches with fetch negotiation disabled. `cargo make prepare-hanzi` is an optional prefetch and verification command, not a prerequisite. The generator streams and verifies blob bytes directly in Rust, validates paths and medians, and inserts bounded batches within one DuckDB transaction. No checkout, extracted character JSON, aggregate bundle, web JSON download or new dependency is required. The cache is excluded from source snapshots; the index and licence are included. A warmed cache supports offline database regeneration. The original geometry, provenance and independent character inventory are unchanged. See [regeneration](../../dictionary-data/schema/regeneration.md) for failure recovery and verification.

The runtime queries the packaged read-only dictionary rather than a third-party CDN or aggregate JSON asset. Without valid reference data, handwriting acceptance is disabled.

## Verification

`crates/zipeek-hanzi-writing-web/src/replay.rs` owns the shared read-only SVG stroke-mask renderer and median coordinate conversion. Handwriting demonstrations retain their reducer and completion lifecycle. `zipeek-hanzi-writing-web/src/stroke_preview/` owns bounded dictionary-detail loading and a separate visual playback reducer. It uses the existing Hanzi character predicate, repository and animation-speed contract, with no writing-session construction or personal-data access. Each preview instance supplies an SVG namespace; character position and playback epoch distinguish masks. Repeated characters reuse one lookup within the current load. Loading and playback stop publishing after unmount; motion preference changes stop playback and reduced-motion CSS reveals the sourced geometry immediately.

Run `cargo test -p zipeek-hanzi-writing`, `cargo check -p zipeek-web --target wasm32-unknown-unknown`, and `cargo test -p zipeek-e2e --test writing_interactions -- --nocapture` on Windows, after preparing the relevant assets. Inspect stroke orientation and pointer behavior in Chrome. The new E2E scenario also verifies the unavailable-data state if no assets were packaged.

Pure Rust regression tests cover near-correct curves, reverse direction, translated strokes, truncated strokes, unrelated curvature, stroke order, undo, and reset. Browser and real-device calibration is outstanding.
