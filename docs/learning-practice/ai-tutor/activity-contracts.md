# AI Tutor activity contracts and validation

Requirements AT-01, AT-07, AT-10, AT-12, AT-14. An activity is independently executable by a registered engine; Practice and Tutor are separate consumers. Instructional activities (introduce, explain, demonstrate) are distinct from assessment. Reuse existing engines, not AI-specific duplicates.

## Capability discovery and preparation

Extend `zipeek-exercises` definitions with machine-readable supported material/targets, configuration constraints, answer modes, presentation/media roles, assistance and evidence semantics, service requirements, verdict authority and contract version where needed. Current `ExerciseDefinition` includes `material`, `external_services`, `session_host`, version and verdict authority; it does not prove independent Tutor hosting or image support for sentence exercises. See [current audit](../practice/ai-capability-audit.md). Do not advertise unsupported combinations. Preserve existing IDs (e.g. `sentence-translation`, `image-vocabulary`, `fill-blank`).

Conceptual proposal: registered exercise ID/version, objective and canonical targets, structured content and accepted alternatives, answer mechanism, distractors, optional visual/audio stimuli with explicit roles, assistance policy, required capabilities and provenance. Application resolves and validates before resources are acquired and before presentation. Accepted activity content is immutable for its assessment identity; replacements get distinct identities. Use existing answer/assessment contracts, including existing Translation evaluator where applicable; planner cannot override verdict authority.

## Validation gates

1. Validate schema, size, supported configuration, entity identity and eligibility/difficulty.
2. Validate curated assessed targets, sense/entry references, controlled incidental language and grammar. Do not silently introduce uncurated assessed words or use display spelling as identity.
3. Validate answer banks, distinct options, accepted alternatives, grammatical naturalness, translation and semantic uniqueness against the complete stimulus. Multiple valid answers must be accepted by the engine or the activity rejected/repaired.
4. Validate media availability, correspondence and assistance effects; answer-revealing imagery must be intentional instruction or reflected in evidence semantics.
5. Check current session/revision/capability/budget and evidence authority before admission. Bounded repair, trusted replacement or deterministic fallback on rejection; no learner penalty.

Example: 我喜欢吃 ___。 with 苹果/香蕉/梨 is ambiguous if no further context. A clear apple image and explicit instruction to match it may disambiguate it, provided the assessment actually measures the intended skill. Structural checks alone cannot guarantee linguistic or visual correctness; use curated material and appropriate quality review/validation, with AI checks as safeguards rather than proof.

## Skip and report

Skip with optional predefined reason is allowed; do not record incorrect-answer evidence or fabricate a successful outcome. Preserve legitimate prior evidence and inform replanning. Provide categories for ambiguous/missing answer, wrong translation, unnatural Mandarin, mismatched image and inappropriate difficulty. Quarantine questionable activity, validate and replace or continue safely. If invalid, prevent unsupported evidence and protect learner from penalty. Already committed evidence needs an authoritative, auditable correction policy consistent with existing personal storage; exact correction semantics must be designed and verified before enabling such assessments. AI may never delete/rewrite records itself. No unimplemented correction guarantee is assumed.
