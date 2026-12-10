# AI Tutor agent protocol

Requirements AT-05–12, AT-16, AT-18. Extend the existing [AI tools](../../architecture/modules/ai-tools.md) registry and bounded execution, not a parallel agent transport. Current executor is generic; Tutor personal-learning handlers are future application-owned registrations and must never be registered in compiler/refinement contexts.

## Typed capability groups

| Group | Conceptual operations (names not final APIs) |
| --- | --- |
| Discovery | Read operational services, exercise capabilities, relevant preferences and current session context. |
| Linguistic | Search curated lexical entries and senses, Hanzi, grammar, difficulty metrics, related/confusable vocabulary and topics. |
| Pedagogy | Query scoped target knowledge, revision/new-material candidates, recent mistakes, assistance requirements and activity outcomes. |
| Planning | Propose objectives, topic transitions, activity candidates and bounded plan revisions. |
| Content | Propose contextual examples, image/audio descriptions and typed response blocks; application admits and executes generation. |
| Interaction | Suggest follow-up requests from the validated request catalogue, never new executable request types. |

Use small expressive contracts, explicit registration, bounded results and canonical identifiers. Validate full tool call and argument schema, authorization, entity references, session/revision and budgets before executing. Prefer read-only queries; proposal responses do not commit side effects. Application-owned orchestration performs admitted mutations and generation with cancellation and idempotency as applicable. Reuse current tool rejection/correlation semantics; rejected results are not evidence. No arbitrary SQL, code execution, file access or unrestricted state mutation.

## Authority

AI may propose objectives, eligible targets, activity type, contextual content, assistance and explanations. Application validates and executes; deterministic pedagogy determines sufficient evidence; registered exercise verdict authority remains authoritative (including existing explicitly AI-assessed families). AI may not assign mastery, override a deterministic verdict, grant KP, write/delete arbitrary DB records, modify curated entries, change global/provider/privacy settings, grant microphone permissions, switch providers or end the session.

## Responses

Typed blocks: natural-language explanation, canonical vocabulary/Hanzi/grammar reference, sentence example, comparison, visual/audio resource reference, activity proposal, validated follow-up request, evidence-backed milestone or service notice. Treat all generated text and references as untrusted; use registered presentation components, escape/sanitize according to existing renderer rules, never render arbitrary executable HTML/JS. A response may instruct without scoring. Invalid blocks are rejected or repaired within bounded budgets; do not pass malformed content to a renderer.

## Planning and execution

One coherent tutor identity; specialized generation/validation operations may use separate prompts without independently autonomous agents. React to meaningful outcomes, assistance events and explicit requests, not every click. Maintain compact structured context and a small rolling queue; cancel/revalidate obsolete activities when evidence or requests change. Use revision-scoped resource preparation. Keep AI instruction language aligned with global preferences and progressively introduce Mandarin as appropriate. No unrestricted learner message channel; exercise answers remain governed by their own contracts, not forwarded as executable instructions.
