# Shared handwriting frontend

`zipeek-hanzi-writing-web` is a domain frontend, not a feature plugin. It depends on existing handwriting domain types, Yew, browser canvas APIs, application configuration and `zipeek-ui`. WASM-only selected-character and preview modules also consume the existing typed Plugin Web contexts, Services Han repository and Pedagogy evidence contracts. It never imports the shell or a concrete plugin.

| Interface | Consumer and ownership |
| --- | --- |
| `HanziWriting` | Selected-character workspace shared by Studio and Write Hanzi; owns the reference request, reducer and capture lifetime, guidance, assistance, playback and completion evidence callback. Caller owns target selection, progression and durable evidence admission. |
| `HanziStrokePreview` | Dictionary details; owns bounded reference loading, motion-aware playback state and namespaced replay. |
| `WritingBoard` | Renders supplied study, guidance, animation and pointer callbacks. |
| `StrokeReplay` | Board and dictionary preview; the caller supplies stroke paths, medians, namespace and playback speed. |
| `WritingControls`, `StrokeProgress`, `HanziTrainingStatus` | Presentation of supplied study and feedback; caller supplies callbacks; evidence admission stays with the hosted exercise. |
| `CanvasCapture`, `CanvasGeometry` | Shared pointer capture, geometry checks and typed begin/move/finish/cancel dispatch; the host supplies a canvas and action callback. |
| `use_writing_canvas`, `normalized_pointer`, `paint` | Shared backing-store sizing and ink rendering; the host supplies DPR, resize revision and an appearance refresh key. |
| `WritingState` | Shared Yew reducer adapter over the portable Han activity state; the caller supplies target count and completion-lock policy. |
| `WritingCommands`, `use_writing_commands` | Typed callbacks for the selected character: replay, undo, clear and guide toggle. |
| `WritingViewState` | Shared presentation projection for the selected character. |
| `use_canvas_resize` | Shared geometry comparison, capture cancellation, resize revision and disposal of the element observer and window listener. Caller supplies window, canvas, capture and dispatch. |
| `use_writing_assistance` | Applies the configured assistance threshold and owns cancellable animation completion timers tied to reducer epochs. Caller supplies the existing reducer, assistance and speed. |
| Animation duration constants, `WritingState::animation_schedule` | Shared timer lifecycle and overlay use one timing contract. |

The current application configuration types are reused through the application practice feature rather than duplicated. A smaller configuration boundary may be considered when a concrete consumer requires it. Host CSS remains authoritative: `zipeek-web/styles/main.css` scans the new crate and imports the existing Han animation and layout styles. The shared Han frontend owns writing view-state derivation, selected-character command callbacks and animation completion scheduling policy. The shared frontend owns resize observation, listener disposal and actual animation timer handles, using the existing workspace Gloo pin and Browser `element-resize` capability without default features. Resize observation cancels the same shared capture instance used by pointer handlers. The shared selected-character workspace owns reference requests, local assessment evidence construction and completion callbacks, with a single reducer and capture owner per mounted board. Studio supplies the selected character from its vocabulary workflow; the plugin-owned Write Hanzi renderer supplies its selected character and assessment configuration. The host retains durable evidence admission. The shared dictionary preview owns separate read-only loading and playback state. The former sample picker and reference viewer had no route or consumer; they are removed rather than exposed as a separate feature. The host Tailwind stylesheet scans the shared frontend, Plugin Web and the concrete plugin, including its exercise renderers.

Do not move a complete feature workspace into this crate merely to extract a plugin. Keep feature orchestration in the product's feature implementation and share only the concrete presentation dependencies. A generic frontend handwriting crate is not yet warranted by a cross-script consumer. See [frontend ownership](frontend-ownership.md) and [handwriting domain](../modules/hanzi-writing.md).

Source extraction is WIP. Locked WASM compilation, styling build, browser pointer/resize, animation, preview and hosted exercise acceptance remain outstanding.
