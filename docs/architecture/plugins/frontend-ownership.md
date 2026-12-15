# Frontend component ownership

| Layer | Owns | Examples |
| --- | --- | --- |
| Generic UI | Presentation and interaction primitives without linguistic or exercise knowledge | Buttons, dialogs, inputs, disclosure panels, progress bars |
| Domain frontend | Reusable domain-aware components with explicit inputs and events | Ink canvas, stroke animation, assessment overlay, Han-specific writing guides |
| Feature plugin | Complete workflows, pages, feature-specific orchestration and registration | Hanzi Studio, Write Hanzi, Build Hanzi |

Reuse `zipeek-ui` controls and existing services. A handwriting canvas may be shared by Studio, exercises and dictionary previews without any consumer importing a plugin. `zipeek-hanzi-writing-web` now owns the shared Han writing board, canvas rendering, pointer capture, reducer adapter, resize observation, cancellable assistance/animation timers, stroke replay, controls and feedback views. Studio and Write Hanzi import the shared selected-character `HanziWriting` workspace. Dictionary details import `HanziStrokePreview` directly from the same domain crate. The workspace owns reference requests and character-scoped assessment evidence callbacks, not vocabulary or character selection. The concrete Studio plugin owns vocabulary selection, mode navigation, recognition and contributions. A separate generic `zipeek-handwriting-web` is deferred until an actual cross-script consumer warrants extraction. Domain components must not import application shell state or feature implementations. Required shared service handles are exposed through [typed frontend contexts](service-access.md); providers still own initialization and lifetime. See [UI architecture](../ui-architecture.md) and [crate responsibilities](../crate-responsibilities.md).

The [declarative presentation capability](../presentation/README.md) follows these same boundaries. Global Settings owns user presentation choices; independent plugin contributions may register typed fields/renderers without shared code importing plugins. The current lexical Browse renderer is shared within Web, pending concrete external consumers.

Shared context-bound search actions, diagnostic presentation and pronunciation controls belong to optional `zipeek-plugin-web` capabilities. They reuse generic UI primitives without moving application services into `zipeek-ui`. Speech execution remains in Services; recording workflow composition remains host-owned.

Shared exercise surface, instructions, review, feedback and typography belong to the optional Plugin Web `practice` capability. Vocabulary acquisition belongs to the Services Practice repository. The concrete Hanzi plugin owns Write Hanzi and Build Hanzi feature orchestration, while the shared host retains scheduling, session persistence and evidence admission. See [exercise contributions](exercise-contributions.md).
