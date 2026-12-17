# UI, theme and plugin crates

Part of the [Crate responsibility register](../crate-responsibilities.md) contract.

## `zipeek-plugin-core` — Portable plugin registration and exercise gate

Owns portable plugin descriptors, validated stable plugin codes, duplicate-registration rejection and typed exercise plugin availability. Dependency-free. Does not own component renderers, dataset coverage, service availability, navigation preferences or executable exercise admission. `zipeek-db` projects persisted plugin codes and delegates the plugin-only availability gate to this crate. The executable composition supplies plugins; the frontend registry consumes these portable contracts. Plugins never depend on other plugins, and shared crates never import plugins; see [plugin architecture](../plugins/README.md).

## `zipeek-plugin-web` — Typed frontend plugin contributions

Owns Yew render functions, exact route and alias declarations, drawer contributions, workspace layout and route provider metadata, lexical-entry action contributions, atomic registration validation, typed product composition, versioned exercise renderer contracts and optional WASM typed service contexts, shared context-bound presentation/playback controls and Practice presentation. Does not own the router, drawer preferences, service provider lifetimes, storage, SQL, exercise dispatcher or concrete plugins. The registration-only profile depends on `zipeek-plugin-core`, Yew and the existing icon library. Optional WASM dependencies are `zipeek-ai-protocol`, `zipeek-application` (no defaults), `zipeek-browser` (no defaults), `zipeek-core`, `zipeek-db` (wasm), `zipeek-exercises`, `zipeek-pedagogy` and `zipeek-services` (no defaults), with existing `log`, `uuid` (v7, js), `web-sys`, `wasm-bindgen-futures` and `zipeek-ui` dependencies. No dependency on the shell or concrete plugins.

**Manifest-declared workspace dependencies:** `zipeek-plugin-core` (dependencies); `zipeek-ai-protocol` (target cfg(target_arch = "wasm32"); dependencies; optional); `zipeek-application` (target cfg(target_arch = "wasm32"); dependencies; optional; no defaults); `zipeek-browser` (target cfg(target_arch = "wasm32"); dependencies; optional; no defaults); `zipeek-core` (target cfg(target_arch = "wasm32"); dependencies; optional); `zipeek-db` (target cfg(target_arch = "wasm32"); dependencies; optional; features: wasm); `zipeek-exercises` (target cfg(target_arch = "wasm32"); dependencies; optional); `zipeek-pedagogy` (target cfg(target_arch = "wasm32"); dependencies; optional); `zipeek-services` (target cfg(target_arch = "wasm32"); dependencies; optional; no defaults); `zipeek-ui` (target cfg(target_arch = "wasm32"); dependencies; optional).

**Exact manifest feature declarations:** `ai-context` = `dep:log`, `dep:zipeek-ai-protocol`, `dep:zipeek-services`, `zipeek-services/ai-execution`; `appearance-context` = (empty); `browser-context` = `dep:web-sys`, `dep:zipeek-browser`, `zipeek-browser/static-assets`; `dictionary-context` = `dep:uuid`, `dep:zipeek-services`, `zipeek-services/dictionary`; `hanzi-context` = `dictionary-context`, `zipeek-services/hanzi`; `notifications-context` = `dep:zipeek-application`, `zipeek-application/notifications`; `presentation` = `browser-context`, `notifications-context`, `dep:wasm-bindgen-futures`, `dep:zipeek-ui`, `zipeek-browser/clipboard`, `web-sys/HtmlInputElement`; `product-composition` = `dep:zipeek-application`, `zipeek-application/dictionary`, `zipeek-application/preferences`; `practice` = `dictionary-context`, `preferences-context`, `dep:zipeek-exercises`, `dep:zipeek-pedagogy`, `dep:zipeek-ui`, `zipeek-application/practice`, `zipeek-services/practice`; `preferences-context` = `dep:zipeek-services`, `zipeek-services/preferences`; `speech-context` = `dep:zipeek-services`, `zipeek-services/speech`; `speech-controls` = `speech-context`, `notifications-context`, `dep:zipeek-ui`, `dep:log`, `dep:wasm-bindgen-futures`, `dep:zipeek-browser`, `zipeek-browser/audio`; `word-set-context` = `dep:zipeek-application`, `zipeek-application/personal-data`, `dep:zipeek-core`, `dep:zipeek-db`, `dep:zipeek-services`, `zipeek-services/word-sets`.

**Declared Cargo features:** `ai-context` (Services ai-execution, protocol and logging); `appearance-context` (appearance values, callbacks and hooks, no extra dependencies); `browser-context` (Browser static-assets and DOM bindings); `dictionary-context` (Services dictionary, UUID scope); `hanzi-context` (dictionary-context and Services hanzi); `preferences-context` (Services preferences); `word-set-context` (Application personal-data, Core, DB wasm, Services word-sets). Additional features: `notifications-context` (Application notifications), `speech-context` (Services speech), `presentation` (browser and notification contexts, clipboard and UI), `speech-controls` (speech and notification contexts, browser audio and UI). `product-composition` enables Application dictionary and preferences for the executable configuration contract. `practice` enables dictionary and preferences contexts, typed exercise renderer requests, Practice repository access, shared feedback, instructions, review, exercise surface and typography, using Application and Services practice, Exercises, Pedagogy and UI. None is a default feature. See [service access](../plugins/service-access.md) for consumer and provider contracts and [registration](../plugins/registration.md) for the registry. Executable composition supplies registered navigation, route rendering, titles, workspace padding and lexical-entry actions; the Studio plugin consumes the typed contracts. Product omission acceptance, generalized data coverage and full runtime catalogue/session admission remain pending.

## `zipeek-plugin-hanzi` — Hanzi feature plugin

**Owns:** Studio mode selection, vocabulary workflows, writing target selection, offline/AI recognition orchestration, route/query identities, route/drawer contributions, Write Hanzi and Build Hanzi renderer contributions and local exercise workflows.

**Does not own:** Generic handwriting policy, shared selected-character writing or stroke preview, providers, dictionary storage, product registration or other plugins. Practice scheduling, persistence and evidence admission remain host-owned; full runtime catalogue admission and restore checks remain P18–P19 work.

**Platform and state:** WASM-only Yew feature modules; transient page/workflow state. Shared context instances are created and disposed by the host.

**Public consumer contract and placement:** `HANZI_PLUGIN` is the typed contribution optionally selected by the Mandarin executable composition. No other crate may import concrete Studio components. See [plugin boundaries](../plugins/dependency-boundaries.md).

**Manifest-declared workspace dependencies:** `zipeek-application` (target cfg(target_arch = "wasm32"); dependencies; no defaults; features: dictionary, practice); `zipeek-browser` (target cfg(target_arch = "wasm32"); dependencies; no defaults; features: graphics); `zipeek-core` (target cfg(target_arch = "wasm32"); dependencies); `zipeek-db` (target cfg(target_arch = "wasm32"); dependencies; features: wasm); `zipeek-exercises` (target cfg(target_arch = "wasm32"); dependencies); `zipeek-hanzi-writing` (target cfg(target_arch = "wasm32"); dependencies); `zipeek-hanzi-writing-web` (target cfg(target_arch = "wasm32"); dependencies); `zipeek-pedagogy` (target cfg(target_arch = "wasm32"); dependencies); `zipeek-plugin-core` (target cfg(target_arch = "wasm32"); dependencies); `zipeek-services` (target cfg(target_arch = "wasm32"); dependencies; no defaults; features: hanzi, practice); `zipeek-ui` (target cfg(target_arch = "wasm32"); dependencies); `zipeek-plugin-web` (target cfg(target_arch = "wasm32"); dependencies; features: ai-context, browser-context, dictionary-context, hanzi-context, practice, presentation, speech-controls, word-set-context).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:** None.

## `zipeek-hanzi-writing-web` — Reusable Han writing frontend

**Owns:** Selected-character workspace, reference request lifecycle, local assessment evidence construction/callbacks, dictionary stroke preview loading and playback, canvas coordinates, pointer capture and backing-store repaint, Yew adapter of the Han activity reducer, writing board and direction overlay, stroke replay, animation durations, completion scheduling policy and cancellable timers, geometry-aware canvas resize observation and disposal, writing view-state derivation and typed command callbacks, writing controls, progress and feedback views.

**Does not own:** Shell, navigation, vocabulary/target selection, repository SQL, complete feature orchestration or durable assessment evidence admission.

**Platform and state:** Yew/browser presentation driven by explicit properties and callbacks. The host includes the existing Hanzi stylesheet and Tailwind source scan. Existing application preference and practice configuration types are reused; the practice feature currently includes broader application contracts.

**Public consumer contract and placement:** Studio and the Write Hanzi renderer import `HanziWriting`; dictionary details import `HanziStrokePreview`. No dependency on `zipeek-web` or a concrete plugin. See [shared handwriting frontend](../plugins/handwriting-frontend.md).

**Manifest-declared workspace dependencies:** `zipeek-application` (dependencies; no defaults; features: practice); `zipeek-browser` (dependencies; no defaults; features: element-resize, motion); `zipeek-handwriting` (dependencies); `zipeek-hanzi-writing` (dependencies); `zipeek-ui` (dependencies); `zipeek-pedagogy` (target cfg(target_arch = "wasm32"); dependencies); `zipeek-services` (target cfg(target_arch = "wasm32"); dependencies; no defaults; features: hanzi); `zipeek-plugin-web` (target cfg(target_arch = "wasm32"); dependencies; features: appearance-context, browser-context, hanzi-context, preferences-context).

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:** None.

## `zipeek-themes` — Presentation theme contract

**Owns:** Theme definitions, resolution and provider interfaces.

**Does not own:** Domain state, storage policy, browser resources outside theme integration.

**Platform and state:** Presentation library; theme values and presentation state.

**Public consumer contract and placement:** Use existing semantic tokens in shared UI; web decides preference persistence.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-ui` — Shared presentation design system

**Owns:** Native control primitives, typed styles, layout, interaction hooks, feedback, progress and overlay presentation, including descriptive absolute and relative pitch contour presentation and the composable ActivityFrame shell with a host-supplied optional stimulus slot.

**Does not own:** Domain services, routes, learning rules and app notification scheduling.

**Platform and state:** Yew presentation; local control state only.

**Public consumer contract and placement:** Reuse established shared controls and semantic styles; gallery remains hosted by web diagnostics. Large-scale consolidation is complete for this architecture pass; specialized interaction hooks, exhaustive gallery variant coverage and visual/accessibility acceptance remain outstanding.

**Manifest-declared workspace dependencies:** None.

**Exact manifest feature declarations:** No explicit feature table.

**Declared Cargo features:**

No explicit feature table (dependency defaults and target declarations still apply).

## `zipeek-web` — Yew application composition

**Owns:** Routes, pages, feature views, hooks, context, presentation reducers, typography mapping, app shell and diagnostic gallery; consent-aware persistence adapters, lock ownership, reset navigation and remaining task orchestration.

**Does not own:** Portable preferences/backup/observation/reporting models, Practice evidence submission/finalization/mutation/restoration sequencing, observation selection and journal validation, sentence material selection, browser speech utterance ownership, cooperative scenario generation, local notification bus or queue policy, generic frame scheduling or broadcast resources, SQL and native service processes.

**Platform and state:** WASM app; UI state and remaining browser storage/workflow integration.

**Public consumer contract and placement:** Use portable application models and browser capability APIs directly; retain Yew composition and presentation. Consume the registered plugin navigation list in drawer and Profile; the executable supplies its product composition to the host startup. The shared library source imports no concrete plugin. Own Practice lock and durable snapshot/observation adapters, generation fences around local mutations and asynchronous history boundaries, shared consent/time adapter reads and focused outbox setup, Simulator replacement admission, concrete recording imports and responsiveness reporting, and notification timers and icons. Continue extracting remaining durable Practice orchestration and provider coordination where cohesive.

**Manifest-declared workspace dependencies:** `zipeek-local-tls` (dependencies); `zipeek-application` (dependencies); `zipeek-core` (dependencies); `zipeek-simulator` (dependencies); `zipeek-exercises` (dependencies); `zipeek-games` (dependencies); `zipeek-docs` (dependencies); `zipeek-pedagogy` (dependencies); `zipeek-plugin-hanzi` (dependencies; optional); `zipeek-hanzi-writing` (dependencies); `zipeek-hanzi-writing-web` (dependencies); `zipeek-ai-protocol` (dependencies); `zipeek-ai-client` (dependencies); `zipeek-themes` (dependencies); `zipeek-db` (dependencies; features: wasm); `zipeek-ui` (dependencies); `zipeek-browser` (dependencies); `zipeek-services` (dependencies); `zipeek-plugin-web` (dependencies; features: ai-context, appearance-context, browser-context, dictionary-context, hanzi-context, notifications-context, preferences-context, practice, presentation, product-composition, speech-context, speech-controls, word-set-context).

**Exact manifest feature declarations:** `default` = `hanzi-studio`; `hanzi-studio` = `dep:zipeek-plugin-hanzi`; `release-e2e` = `zipeek-browser/release-e2e`.

**Declared Cargo features:**

- `default`: `hanzi-studio`
- `hanzi-studio`: optional concrete `zipeek-plugin-hanzi` dependency and registration in the Mandarin binary
- `release-e2e`: `zipeek-browser/release-e2e`

### Multimodal local quiz ownership

Core owns directional modality taxonomy and stable format tokens; Exercises owns count policy, distinct/sense eligibility, required media projection and selection/assessment transitions. Application persists and validates the policy and declares media preflight requirements. Services selects eligible reviewed glosses and provides existing image generation; Browser owns prepared audio URLs and playback. UI owns waveform presentation and image containment/load notifications only. Web coordinates preparation tickets and composes the existing shared activity and review slots. No provider execution is introduced into UI or the portable quiz model.

### Discovery media

Application owns persisted discovery mode preferences, seeded policy and exploratory contextual `DiscoveryScene` prompts, distinct from assessed stimuli. Services owns reviewed lexical gloss retrieval and bounded shared vocabulary image URL reuse. Exercises owns the existing strict assessed visual-gloss eligibility/prompt policy. Web dictionary owns spotlight history, media admission/publication and reveal state; Web speech owns prepared playback and optional recording. UI owns generic visual decoding/presentation. No duplicate Discover inference backend or assessment lifecycle is introduced.
