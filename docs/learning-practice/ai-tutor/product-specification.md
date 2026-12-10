# AI Tutor product specification

**Status:** Approved future product requirements. See [roadmap](implementation-roadmap.md) for implementation gates and unapproved technical details.

## Vision and scope

AI Tutor provides adaptive, coherent Mandarin instruction, rather than an unrestricted chatbot or random exercise generator. It combines explanations, demonstrations, assessments, contextual reinforcement and revision. The learner delegates activity selection, not ownership of their data or the authority to assess their knowledge.

The initial release focuses on vocabulary, basic grammar, contextual sentences and optional image/audio enrichment. Design for later expansion to listening, speaking, writing and other compatible exercise families; do not promise all families at launch. Local non-AI exercises, including Matching and Write Hanzi where appropriate, provide continuity during service degradation; unscored writing is not independent mastery evidence.

Prerequisites: mature curated dictionary, accepted lexical difficulty metrics available at runtime, reliable pedagogical contracts, independently executable exercises, composable UI and resolved foundational UI/UX issues. No substitute difficulty heuristic or speculative feature implementation before these gates.

## Approved decision register

| ID | Requirement |
| --- | --- |
| AT-01 | Separate AI Tutor entry and independent session model; do not extend complex manual Practice setup. Reuse shared learning infrastructure. |
| AT-02 | Full application viewport, ordinary navigation hidden, explicit Pause, Resume and Close. Continuous session, periodic milestones, no automatic completion. |
| AT-03 | One unfinished learning session owns admission even while paused. Block other Practice, AI Tutor, games and standalone learning activities, scored or unscored. Passive Dictionary browsing and pronunciation playback remain available. |
| AT-04 | Reuse global Settings, with Tutor-specific preferences/budgets only where needed; no competing settings store or session setup. |
| AT-05 | Primary AI operational at creation; provider and model fixed for session lifetime. Existing session may degrade to deterministic fallback; no automatic provider switching. |
| AT-06 | Query existing evidence first; diagnostic activities only for uncertainty; introduce, demonstrate and assess according to knowledge. |
| AT-07 | All assessed targets curated; incidental language controlled and separately validated. Difficulty from accepted canonical metrics. |
| AT-08 | Small rolling plan, cancellable preparation, adapt after meaningful outcomes and explicit requests; investigate mistakes as hypotheses using varied activities. |
| AT-09 | AI proposes objectives; deterministic pedagogy determines sufficient evidence. Respect learner requests within constraints and explain significant conflicts. |
| AT-10 | Configured explanation language with progressive Mandarin introduction. Assistance may be requested mid-assessment; preserve state and distinguish assisted evidence. |
| AT-11 | Predefined localisable learner requests, typed multiple parameters, autocomplete, contextual shortcuts and validated AI-suggested follow-ups; no arbitrary tutor message text. |
| AT-12 | Natural-language explanations plus typed response blocks rendered by registered UI components. |
| AT-13 | Full-screen exercise-first workspace with collapsible desktop tutor sidebar and mobile drawer. |
| AT-14 | Allow skip with optional predefined reason; no incorrect-answer evidence for skipping. Provide structured content reports, validate issues and protect evidence. |
| AT-15 | Reuse contextual learning scenes where appropriate; bounded local cache with session references. |
| AT-16 | Learner-configured limits for all generation operations; application enforces budgets, cancellation and safety ceilings. |
| AT-17 | Bounded local history of explanations, activities and summaries after close; authoritative learning history separate. |
| AT-18 | Local-first; reuse personal DB, existing provider settings and data policies, bounded relevant tool results; no separate privacy subsystem. |

## Non-goals

No arbitrary chat composer, executable AI markup, duplicate exercise engines, parallel mastery system, new personal database by default, autonomous dictionary editing or automatic provider migration. No additional crate is mandated. Route names `/ai` and `/ai/session/:id` are the intended design; exact routing and identifiers must be reconciled with current conventions before coding.

## Learner journey

Open AI Tutor, inspect readiness and start without manual exercise setup. Existing knowledge informs the initial objectives; when evidence is absent use accessible accepted curated material. Learn through varied activities and explanations, request assistance or a topic through the Request Builder, receive periodic evidence-backed summaries, pause to change global preferences, resume the same session or explicitly close it. New sessions build on permanent evidence, not a requirement to retain all previous conversations.
