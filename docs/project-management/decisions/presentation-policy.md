# Declarative presentation policy

Approved by the user on 2026-12-15. This is an architectural and product requirement, not evidence of completed runtime acceptance.

- Presentation is a first-class production section in global Settings, distinct from Appearance and from editorial content management. Development Diagnostics may inspect the effective contract, not serve as the primary editor.
- Canonical linguistic data remains independent from typed descriptors, presentation profiles, product defaults and personal overrides. Do not store duplicate content or arbitrary executable markup in presentation configuration.
- Presentation is shared application infrastructure. Independent plugins may contribute typed fields and renderers through registered contracts; shared crates do not import concrete plugins and plugins never depend on one another.
- Applicable capabilities and language-appropriate defaults are selected by product composition. Users customize supported presentation options with ordered fields, visibility and an accurate preview. Persist choices through existing personal preference storage, independently of the dictionary artifact.
- Offer only implemented, applicable controls. Exercise presentation must honor the assessed prompt and answer-disclosure contracts; user customization must not expose answers or change assessment evidence.

The [presentation architecture](../../architecture/presentation/README.md) owns the technical specification and the [Settings UX](../../product-ux/pages/ux-presentation.md) owns learner interaction. The [roadmap](../presentation-roadmap.md) distinguishes the current source implementation from outstanding canonical projection, additional context and contribution work.
