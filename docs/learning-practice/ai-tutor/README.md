# AI Tutor — approved future feature

**Status:** Approved product requirements; implementation deferred. R818 WIP documentation only. Proposed architecture, schemas, numerical limits and acceptance scenarios are not evidence of implementation. This domain is the authoritative future-feature contract, not an instruction to implement it during unrelated refactoring.

AI Tutor is an independent, continuous, full-screen learning session in which AI proposes adaptive instruction and activities, while Zipeek validates content, executes existing exercise engines and owns pedagogical evidence. Learner requests are constrained, not arbitrary chat. Zipeek remains local-first.

## Specification

- [Product specification](product-specification.md): scope, decisions and boundaries.
- [Session lifecycle](session-lifecycle.md): admission, pause, resume, close and recovery.
- [Learning policy](learning-policy.md): objectives, difficulty, mistakes, assistance and progression.
- [Agent protocol](agent-protocol.md): typed tools, authority and response contracts.
- [Request builder](request-builder.md): predefined requests and canonical autocomplete.
- [Activity contracts](activity-contracts.md): exercise capabilities, preparation, validation and reports.
- [Multimodal content](multimodal-content.md): shared scenes, audio and bounded media cache.
- [Presentation](presentation.md): immersive workspace, global Settings and accessible interaction.
- [Service resilience](service-resilience.md): provider binding, budgets, fallback and cancellation.
- [Persistence and privacy](persistence-and-privacy.md): personal data, history, recovery and local-first boundaries.
- [Implementation roadmap](implementation-roadmap.md): prerequisites, source gaps, placement and acceptance.

Related current contracts: [Practice overview](../practice/practice-overview.md), [learning evidence](../practice/learning-evidence.md), [difficulty framework](../pedagogy/difficulty-framework.md), [AI tools](../../architecture/modules/ai-tools.md), [crate responsibilities](../../architecture/crate-responsibilities.md). Existing implemented behavior is not changed by this specification.
