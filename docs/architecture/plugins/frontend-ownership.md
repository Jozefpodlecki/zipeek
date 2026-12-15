# Frontend component ownership

| Layer | Owns | Examples |
| --- | --- | --- |
| Generic UI | Presentation and interaction primitives without linguistic or exercise knowledge | Buttons, dialogs, inputs, disclosure panels, progress bars |
| Domain frontend | Reusable domain-aware components with explicit inputs and events | Ink canvas, stroke animation, assessment overlay, Han-specific writing guides |
| Feature plugin | Complete workflows, pages, feature-specific orchestration and registration | Hanzi Studio, Write Hanzi, Build Hanzi |

Reuse `zipeek-ui` controls and existing services. A handwriting canvas may be shared by Studio, exercises and dictionary previews without any consumer importing a plugin. `zipeek-hanzi-writing-web` now owns the shared Han writing board, canvas rendering, stroke replay, controls and feedback views. Studio and Write Hanzi use the board through their existing workspace; dictionary preview imports the same replay component directly. A separate generic `zipeek-handwriting-web` is deferred until an actual cross-script consumer warrants extraction. Domain components must not import application shell state or feature implementations. See [UI architecture](../ui-architecture.md) and [crate responsibilities](../crate-responsibilities.md).
