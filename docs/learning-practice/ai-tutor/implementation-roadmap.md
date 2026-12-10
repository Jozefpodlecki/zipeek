# AI Tutor implementation roadmap and acceptance

**Deferred:** approved product specification, no implementation authorized by this document. Complete curated dictionary, accepted runtime lexical difficulty, and outstanding foundational UI/UX fixes first. Continue current architecture work on its own merits; do not introduce speculative Tutor-only abstractions, new crates, migrations or dependencies merely to anticipate this feature.

## Source-grounded starting point (R818 WIP)

| Existing contract | Gap to validate before implementation |
| --- | --- |
| `zipeek-exercises/src/definition/mod.rs` and catalogue contain IDs, versions, material, external service and verdict authority | Independently hostable activity contracts, explicit media/assistance capabilities and Tutor-compatible preparation. |
| `zipeek-application/src/practice/session/`, web `practice/session_store/` | Independent Tutor lifecycle and common persistent admission; Practice now has portable inventory, storage mutation/admission, restoration, finalization and journal protocol ports, but its 1,000-round cap, journal compaction and cross-store transaction gaps are unresolved. |
| Web `app/routing/mod.rs` and `app/shell/app_shell/` contain current Practice route/shell | Dedicated immersive Tutor routes and shared gate across games, courses and standalone activities. Current routes include `/practice/session/:id`, `/stats`, `/settings`; no Tutor route. |
| `zipeek-application/src/preferences/model.rs` owns existing provider, speech, appearance and learning preferences | Add only missing Tutor settings, fixed provider binding, budget accounting. |
| `zipeek-ai-tools` registry/executor, AI protocol/client/core | Register scoped personal learning query/proposal tools; typed response validation and bounded orchestration. No automatic registration. |
| Existing [AI exercise audit](../practice/ai-capability-audit.md) | Some exercises already generate content or use AI grading; sentence material selection and more exercise configurations/assessment builders are portable. Not all exercises support optional images, independent execution or assistance-aware evidence. |
| [Difficulty framework](../pedagogy/difficulty-framework.md) | Authored methodology/projections do not establish accepted complete canonical scores or runtime readiness. |
| Pedagogy evidence/recognition, personal repositories, browser resource primitives, shared UI | Validate assistance semantics, durable commits/corrections, cache references, cancellation and accessible multimodal rendering. Existing ActivityFrame (now with a stimulus slot used by Translate Sentence and Sentence Builder), portable pronunciation provider/cooldown policy, browser playback/synthesis resource guards, and portable game and handwriting runtime controllers are foundations, not a complete Tutor activity host. Optional media support per activity and assistance-aware assessment remain to be validated. |

## Proposed placement (not new manifest edges)

Application: independent Tutor coordinator, objectives/plan, request handling, admission, budgets, fallback and lifecycle policies. Exercises: registered activity capabilities, preparation, interaction and grading. Pedagogy: eligibility, assistance-aware evidence and sufficient objective evidence. AI protocol: typed schemas and generated-content validation; AI tools: constrained registration/execution; AI core/client/server retain provider-neutral/transport/inference roles. Services: capability checks, generation and typed repository execution; DB: queries/transactions, canonical and personal persistence contracts. Browser: media handles, capture/cancellation/storage primitives. UI: reusable media and control layouts; Web: routes, full-screen workspace, reducer adapters, global Settings presentation and context-sensitive builder. Core/data-protocol/compiler retain canonical identity and curated asset authority. See [crate register](../../architecture/crate-responsibilities.md). No new crate or dependency approved.

## Phased work and gates

| Phase | Deliverable | Gate |
| --- | --- | --- |
| 0 | Curated dictionary and accepted difficulty; resolve foundational UX and inherited WIP | Verified runtime queries and reviewed material; applicable source acceptance. |
| 1 | Shared activity foundations | Existing Practice regression parity; capability declarations match actual engines; multimodal UI/accessibility. |
| 2 | Independent lifecycle and shared admission | Durable pause/resume/close, cross-tab exclusivity and recovery; bounded storage. |
| 3 | Deterministic coordinator | Evidence-aware cold start, diagnostics, fallback, assistance and objective constraints without AI. Internal verification only; new Tutor still requires AI at launch. |
| 4 | Typed AI integration | Scoped tools, validated proposals, budgets, fixed provider and bounded repair/cancellation. |
| 5 | Learner interaction | Request Builder, contextual shortcuts, explanations, reporting and skip; responsive full-screen host. |
| 6 | Initial multimodal release | Vocabulary, basic grammar, contextual sentences and optional media with cache/reuse and graceful degradation. |
| 7 | Acceptance and later expansion | Evaluate linguistic/pedagogical quality and resilience; expand compatible families only after verified foundation. |

## Acceptance scenarios (future, not executed)

- Cold start without evidence uses reviewed accessible vocabulary; unknown metrics not treated as easy; existing history selects appropriate diagnostics and revision.
- Repeated mistaken selection leads to varied reinforcement; semantic topic transitions remain eligible; instruction and fully revealed answers do not award independent mastery.
- Mid-activity help preserves partial state; correct assistance-specific evidence; skipped activity adds no failure; ambiguous/mismatched generated activity rejected or corrected through authoritative policy.
- Invalid template parameters, free-form request submission, stale IDs, arbitrary tool calls and generated executable markup rejected; autocomplete, multi-slot requests and follow-ups work with keyboard/touch.
- New session blocked without primary AI; established session survives AI/image/TTS/STT loss and budget exhaustion, resumes original provider; no automatic provider switch. Optional services refreshed on resume.
- Pause/close cancels work and stops capture; obsolete results cannot publish; budget limits apply across retries/reloads and cache use stays bounded. Repeated long sessions do not grow unbounded context/journal.
- Practice, Tutor, scored/unscored games and standalone activity admissions blocked while another unfinished session exists, including direct routes and concurrent tabs; passive reference access allowed after pause. Crash/failed persistence preserves recoverable ownership and idempotent evidence.
- Global Settings reused; font change preserves activity; optional service changes only invalidate affected plans; provider change requires close. Full viewport and collapsible desktop/mobile panel preserve exercise space, focus and accessibility.
- History retention/eviction preserves permanent evidence and active references; no canonical dictionary mutation or compiler personal tool exposure. Backup/reset behavior explicitly verified.
- Native/WASM compile and feature acceptance, owner tests, Chrome E2E under `/` and `/zipeek/`, Docs regeneration, reviewed generated Mandarin and representative model quality evaluation. Use deterministic fixtures plus real provider checks; do not infer learning efficacy from structural validity alone.

## Open implementation details

Exact schema/types, provider binding identity, admission transaction/lease mechanism, budgets/defaults/windows, retention/backup scope, evidence correction protocol, language quality thresholds and initial exact exercise subset need source-grounded design and approval where policy requires. These are not reopened product decisions. Follow [agent execution profiles](../../engineering/agent-execution-profiles.md) and [testing contract](../../testing-quality/acceptance/testing.md). This documentation checkpoint does not resolve inherited compiler/runtime acceptance.
