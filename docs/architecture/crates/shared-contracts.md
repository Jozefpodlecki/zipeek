# Cross-crate placement and shared feature contracts

Part of the [Crate responsibility register](../crate-responsibilities.md) contract.

## Cross-crate rules

- Entry points compose application and infrastructure contracts; lower layers must not depend on web or app. Portable application logic must not import Yew, Tauri or browser globals. Native infrastructure must not import Tauri.
- Database owns SQL and transactions; services owns runtime-dependent execution; application owns use-case policy and portable state transitions. Browser owns browser handles and resource lifecycles. UI owns reusable presentation, not business decisions.
- A manifest dependency is not permission to use unrelated internals. Preserve target boundaries, declared optional dependencies, serialized contracts and pinned external versions. Features are additive; runtime availability and authorization are separate. Keep full defaults unless a distribution change is approved.
- Prefer existing owning crates over new crates, forwarding shims or generic frameworks. Consult this register before changing dependencies or adding capabilities. Update it when ownership or feature declarations change.
- WIP debt is explicit below. Do not confuse intended placement with completed extraction; no compilation, feature-matrix or runtime acceptance has been performed for this checkpoint.

## Contextual visual stimulus ownership (R818 WIP)

- AI Protocol owns the optional contextual sentence response and independent validation; Application owns immutable scene metadata, persisted illustration preferences, seeded admission eligibility and current/next candidate selection.
- Services extends its existing `image-generation` feature with Application's existing `operations` capability for one optional request ticket. No new external dependency or pin. This ticket does not coordinate language, speech or essential image requests or guarantee provider cancellation.
- UI owns `ActivityVisual`, `VisualPlacement`, `AdaptiveStimulus` and backdrop/media presentation. Web owns ephemeral session image publication, concrete service calls and preferences UI. Durable exercise identity and assessment remain Application/Exercises-owned.
- The existing native inference gate and image job coordinator remain authoritative within their current scopes. Cross-service resource arbitration and durable cache/retention are deferred until their owning contracts are reconciled. See [shared exercise foundation](../../learning-practice/practice/shared-exercise-foundation.md).

## Approved future AI Tutor placement

[AI Tutor](../../learning-practice/ai-tutor/README.md) is deferred. These are prospective ownership constraints, not implemented modules, manifest edges or approval to start coding.

| Owner | Future responsibility |
| --- | --- |
| `zipeek-application` | Independent Tutor lifecycle, shared learning admission, objective planning, typed requests, budgets and fallback; no Yew or concrete storage handles. |
| `zipeek-exercises` | Independently executable registered activities, capability descriptors, configuration, state and assessment. |
| `zipeek-pedagogy` | Eligibility, assistance-aware evidence, sufficient objective evidence; no AI-assigned mastery. |
| `zipeek-ai-protocol`, `zipeek-ai-tools` | Authored response/tool schemas and validation; scoped handler registration and bounded execution. Application owns personal-learning handler policy. |
| `zipeek-ai-core`, `zipeek-ai-client`, `zipeek-ai-server` | Existing provider-neutral, transport and inference boundaries; no learning authority. |
| `zipeek-services`, `zipeek-db` | Capability/generation and repository execution; typed queries and durable transactions respectively. |
| `zipeek-browser`, `zipeek-ui`, `zipeek-web` | Browser resource lifecycles; reusable presentation; full-screen workspace, request-builder and settings composition respectively. |
| `zipeek-core`, `zipeek-data-protocol`, `zipeek-data-compiler`, `zipeek-db-gen` | Preserve canonical identities, curated data authority and generation pipeline; Tutor must not mutate dictionary assets. |

Reuse existing crates. See [roadmap and gaps](../../learning-practice/ai-tutor/implementation-roadmap.md); exact dependencies and implementations require a later approved source design.

## Declarative presentation ownership

Application owns typed lexical display descriptors, profile validation, ordering, visibility and reset transitions in its existing dictionary and preferences capabilities. Services owns `DictionaryEntrySummary::presentation_descriptor()` and existing bounded query execution; no additional SQL or canonical data authority is introduced. The existing product composition declares supported Browse fields and defaults. Web owns global Presentation settings, persistence feedback and the shared `LexicalEntryFields` renderer; `zipeek-ui` supplies generic input and presentation controls. PreferencesStore owns durable user preference writes. Future plugin-contributed renderers must use shared typed registration and never create a shared-to-plugin or inter-plugin dependency. See [presentation architecture](../presentation/README.md).

## Practice Material ownership

`zipeek-exercises::material::PracticeMaterial` owns portable vocabulary composition, dictionary filter values, personal/acquired collection references, canonical individual words, sentence material/Sentence Sets and independent transformation/narrative grammar. Exercise configuration owns behaviour only. Application owns `VocabularyPopulation`, `MaterialResolution`, minimum/failure policy and restoration of existing learner records at the established decode boundaries. Services execute repository queries; new lexical identity/count statements and decoded rows belong to DB. Web acquires concrete repository facts, fences inspection requests and renders the same result for preview, Summary and launch readiness. It retains no separate material-validation approximation. Existing exercise preparation owns catalogue-dependent and seeded round availability.

## Native preference dependency boundary

Application owns the portable preference document, defaults and semantic mutation policy. Native may consume those types through its optional `preferences` feature for the specialised authoritative repository; generic file replacement remains a private path/byte helper with no application imports. App composes the repository and Tauri IPC/events, Services adapts semantic preference operations, and Web owns reactive state and controls. This does not authorise application policy in generic filesystem infrastructure.

Preference changes identify individual fields and expected values. Portable policy rejects replacement of composite preference groups, unknown paths, stale changed fields and invalid typed values. The tagged AI provider is one atomic semantic value, including transitions between disabled, managed and remote configurations. The native repository applies the changes to its latest committed snapshot under the same mutex used through file replacement. Unrelated concurrent fields are preserved; same-field conflicts fail explicitly. The snapshot is advanced only after persistence succeeds. The single process composition owns one repository, with no second preference authority or host-owned transaction implementation.
