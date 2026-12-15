# Presentation capabilities and contributions

This article defines the target contribution boundary. The current lexical Browse allowlist is compiled in the Mandarin product adapter; no plugin field registry or cross-language capability negotiation is implemented yet.

## Registration

Presentation is a shared application capability, not a feature plugin. Product composition selects independent compiled plugins and supported presentation contexts. The future typed registration contract must identify the context/entity type, stable namespaced field identity, descriptor input, display label, supported formatting/options, renderer and eligibility constraints. It must declare which fields are required in that context and provide valid product defaults. Registry validation rejects duplicate identities, unsupported context or input contracts, missing required core fields, invalid defaults and incompatible renderers before exposing settings. No executable database-supplied code, arbitrary query expressions or unrestricted service context is admitted.

Only the product composition imports concrete plugins. Shared crates never import plugins, and plugins never import other plugins. A Hanzi stroke-preview contribution can provide a renderer through a shared typed contract without adding Hanzi branches to the generic lexical view. Shared geometry and reusable controls remain in their owning domain frontend crates. Use the existing plugin contribution infrastructure and service capabilities rather than a second general-purpose plugin manager; exact extension types and feature dependencies require inspection of a concrete consumer. Do not add speculative crates or a direct plugin dependency.

## Context admission

The registry supplies supported fields to the Settings editor for the chosen context and effective product. Availability reflects compiled capability, appropriate domain support and relevant observed data coverage, not language assumptions embedded in shared components. Entries may individually lack an optional value. A missing renderer must not become an uncallable user setting; the effective profile skips absent optional capabilities and restores approved required defaults. Keep product defaults distinct from user overrides and presentation distinct from search ranking.

Potential contexts include detailed lexical entries, search suggestions, personal collections, graphic units, grammar constructions, phonology and morphology. Introduce each only with a real typed descriptor and consuming renderer. The same field identity may have context-specific constraints and formatting; the editor must not offer controls that have no effect. Language-specific defaults (for example Han readings, Japanese kana and Polish grammatical properties) belong in product composition, not a shared UI switch on the target language.

## Learning and assessment safety

Non-assessed learning previews may consume a context profile when their admitted data and controls match the descriptor contract. Assessed prompts, response choices, hints, media and grading have independent exercise contracts. Their allowed presentation fields are determined by the exercise and stage, including explicit answer-disclosure policy. A user profile can only choose among approved non-answer-bearing presentation options; it cannot reveal a hidden target, change candidate identity, replace required media, change assessment inputs or mutate evidence. Keep this restriction in the typed admission/rendering boundary, not just in Settings labels or CSS. No existing exercise uses the new Browse profile.

Development Diagnostics may later inspect registered capabilities, effective profile, coverage and validation failures. It is read-only for presentation configuration and never the primary settings interface. See [plugin policies](../plugins/dependency-boundaries.md) and [frontend ownership](../plugins/frontend-ownership.md).
