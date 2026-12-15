# Declarative presentation architecture

Presentation is an application-wide capability that determines which linguistic information is shown, its order and its permitted formatting. It is independent of appearance (theme, palette, typography and density), content management (editorial creation, classification and reconciliation), and search admission. The learner configures presentation in global Settings, not Development Diagnostics. The [approved policy](../../project-management/decisions/presentation-policy.md) establishes these boundaries.

## Data flow and ownership

| Layer | Responsibility | Owner |
| --- | --- | --- |
| Canonical linguistic data | Entry/form/sense, script, orthography, transcription, property and proficiency facts, with evidence and identities | Dictionary schema and compiler |
| Bounded query projection | Retrieve the information needed by the current view with deterministic ordering | DB and Services |
| Typed descriptor | Expose available facts in a display-oriented, language-neutral read contract | Application |
| Product capabilities and defaults | Define which fields, renderers, contexts and selectors the compiled product supports, and appropriate defaults | Product composition |
| User overrides and effective profile | Persist personal choices; admit supported choices and apply required-field/context rules | Application and PreferencesStore |
| Renderer | Compose the effective fields into the view, preserve accessibility and retain typed actions | Web/domain frontend |

The descriptor is not an authoritative database entity. A materialized projection may exist for performance but must derive from canonical data. A profile does not contain entry data, arbitrary executable SQL, HTML, CSS or JavaScript. Editing a profile never changes dictionary facts, lexical identities, learning progress, session content or grading. Profiles do not initiate AI requests or editorial enrichment. No additional dictionary table is required for user preferences.

Read the [profile contract](profiles.md), [lexical entry descriptor](lexical-entries.md), [future contribution and capability contract](capabilities.md), [representation-aware search](search.md), and [Settings UX](../../product-ux/pages/ux-presentation.md). Track work in the [presentation roadmap](../../project-management/presentation-roadmap.md).

## Current scope

The first source implementation supports configurable lexical Browse results in the existing Mandarin product. Seven typed field capabilities and defaults are declared in the product composition. The Settings editor and results use the same field renderer and portable profile resolver. This is not yet the complete E5 canonical descriptor, an extensible plugin presentation registry, or a second language product. Unsupported contexts are not offered as settings. DP7 has a Mandarin representation-aware search source implementation with boundary-preserving keys and SQL ranking; additional language projections and product search configuration remain pending. Native/WASM compilation, browser and desktop acceptance remain pending.
