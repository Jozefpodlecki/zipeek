# Shared handwriting frontend

`zipeek-hanzi-writing-web` is a domain frontend, not a feature plugin. It depends on existing handwriting domain types, Yew, browser canvas APIs, application configuration and `zipeek-ui`. It never imports the shell or a plugin.

| Interface | Consumer and ownership |
| --- | --- |
| `WritingBoard` | Host guided writing workspace used by Studio and Write Hanzi; the board renders supplied study, guidance, animation and pointer callbacks. |
| `StrokeReplay` | Board and dictionary preview; the caller supplies stroke paths, medians, namespace and playback speed. |
| `WritingControls`, `StrokeProgress`, `HanziTrainingStatus` | Presentation of supplied study and feedback; commands and evidence stay in the host. |
| `normalized_pointer`, `paint` | Host canvas input adapter; existing normalized coordinates, guide, theme tokens and ink rendering. |
| Animation duration constants | Host timer lifecycle and overlay share one timing contract. |

The current application configuration types are reused through the application practice feature rather than duplicated. A smaller configuration boundary may be considered when a concrete consumer requires it. Host CSS remains authoritative: `zipeek-web/styles/main.css` scans the new crate and imports the existing Han animation and layout styles. The host still owns pointer capture, resize, timers, reference requests, selection and assessment dispatch. The dictionary preview retains its own loading and playback state.

Do not move a complete feature workspace into this crate merely to extract a plugin. Keep feature orchestration in the product's feature implementation and share only the concrete presentation dependencies. A generic frontend handwriting crate is not yet warranted by a cross-script consumer. See [frontend ownership](frontend-ownership.md) and [handwriting domain](../modules/hanzi-writing.md).

Source extraction is WIP. Locked WASM compilation, styling build, browser pointer/resize, animation, preview and hosted exercise acceptance remain outstanding.
