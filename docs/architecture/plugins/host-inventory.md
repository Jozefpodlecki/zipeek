# Hanzi plugin extraction: host dependency inventory

Studio feature composition and both Hanzi exercise renderers are in `zipeek-plugin-hanzi`. The following boundaries are the current source contract; independent product build execution, mode data-coverage admission, plugin exercise admission and runtime acceptance remain outstanding.

| Source path (under `crates/`) | Ownership |
| --- | --- |
| `zipeek-web/src/main.rs`, `src/product/mandarin.rs` | Executable selects Mandarin plugin list, default drawer ordering and presentation defaults; `hanzi-studio` is an optional default feature. |
| `zipeek-web/src/app/product.rs` | Shared host validates the supplied composition against reserved core routes and stores one immutable registry. |
| `zipeek-web/src/app/routing/mod.rs` | Typed core routes plus generic registered route resolution; renderer, title and padding derive from the same contribution. The host mounts the existing Word Sets provider only for routes that declare the requirement. Unknown routes render not-found. |
| `zipeek-web/src/app/shell/navigation.rs`, `zipeek-application/src/preferences/navigation.rs` | Shared navigation enumeration, active-route identity, personal visibility/order and product defaults. |
| `zipeek-web/src/app/shell/app_shell/workspace.rs` | Generic registered workspace layout and responsive shell. |
| `zipeek-plugin-hanzi/src/contribution.rs`, `studio/` | Plugin identity, route and drawer contributions, Studio mode composition, canonical paths and numeric `word_id` query contract. No shell Route import. |
| `zipeek-plugin-hanzi/src/write_page/` | Vocabulary selection, search/ranking, selected word and character progression, Word Set picker, route query and feature effects. Uses the shared selected-character writing workspace. |
| `zipeek-plugin-hanzi/src/recognition/` | Recognition input and request lifecycle, AI prompt, offline recognition result resolution, dictionary hits, audio and Word Set actions. Uses typed shared service contexts and browser graphics capability. |
| `zipeek-plugin-web/src/contexts/` | Typed shared dictionary, Han repository, browser, preferences, Word Sets, appearance, notifications, speech and AI handles. The host retains initialization, retries and provider lifetime. |
| `zipeek-hanzi-writing-web/src/workspace/` | Selected-character writing reference loading, reducer, capture, resize, timers, presentation and completion evidence callback. Studio and the plugin-owned Write Hanzi renderer import `HanziWriting` directly; the shared writing frontend has no concrete plugin dependency. |
| `zipeek-hanzi-writing-web/src/stroke_preview/` | Read-only dictionary reference preview, motion-aware playback and request disposal. Dictionary details import `HanziStrokePreview` directly. |
| `zipeek-web/src/profile/page/collections/character_review.rs` | Profile character review uses the existing Services repository; no Studio dependency. |
| `zipeek-web/src/dictionary/spotlight_view/` | Renders the registered lexical-entry actions; absent Studio supplies no link. |
| `zipeek-plugin-hanzi/src/exercises/` | Write Hanzi and Build Hanzi renderers, their local interaction state, deterministic preparation and assessment callbacks. |
| `zipeek-plugin-web/src/practice/` | Typed renderer request, shared Practice repository hook, instruction, review, surface, feedback and typography presentation. |
| `zipeek-services/src/practice/selection.rs` | Shared vocabulary selection, repository loading and typed failures. |
| `zipeek-web/src/practice/session_ui/` | Shared Practice dispatcher resolves registered renderer by current identity/version; host retains session and evidence lifecycle. Setup configuration, catalogue admission and complete restore checks remain partial. |

Shared collection policy is portable Application state; Services owns persistence, storage-generation checks, conflicts, locks and notifications. The host owns the Word Set controller, reducer and provider lifetime. Speech execution belongs to Services; shared search, diagnostics and playback controls belong to Plugin Web, while recording remains host-owned. No additional contexts or duplicate service instances are introduced by P10.

See [frontend ownership](frontend-ownership.md), [registration](registration.md), [shared handwriting frontend](handwriting-frontend.md), [service access](service-access.md) and [implementation roadmap](../../project-management/linguistic-architecture-roadmap.md). Root/Pages routes, query/history behavior, independent WASM capability builds, product omission, desktop and integrated acceptance remain unverified.
