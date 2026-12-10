# AI Tutor service resilience and generation budgets

Requirements AT-05, AT-08, AT-15–16. Bind the configured primary AI provider and model when starting; fixed until close, including pause. No automatic provider switch or conversation migration. AI must be operational to create a new session; initial failure offers retry/cancel. Existing sessions resume/continue with deterministic fallback when original AI is unavailable or budget exhausted; recover automatically at a suitable activity boundary when that provider is available and budget permits.

| Capability failure | Behavior |
| --- | --- |
| Image generation | Reuse valid cached images or choose compatible non-image activity; do not disable AI planning. |
| TTS | Use valid available recorded/cached audio or omit incompatible listening activities. |
| STT | Avoid activities requiring unavailable speech recognition; preserve unrelated skills. |
| Primary AI | Deterministic evidence-driven revision/reinforcement and appropriate curated activities; no arbitrary random selection. |
| Invalid generated content | Bounded repair or trusted replacement/fallback. |
| Storage or evidence commit failure | Recoverable error state; retain ownership and last safe checkpoint. Not a normal optional-service fallback. |

Refresh optional service availability on resume and relevant failures/changes. Distinguish unavailable, disabled, budget-limited and unsupported capabilities. Existing primary binding remains unchanged. Preserve session identity, objective context, progress and admission during fallback. Local request builder operations remain available; no fabricated tutor response. If no eligible activity exists, expose a recoverable blocked state rather than violate constraints.

## Budgets and bounded execution

Learner-configured via global Settings: limits for AI planning/explanations/content generation (including tool/token/operation use as supported), image generations, TTS and STT operations, preparation queue, retries and local media/history storage. Application enforces accounting, concurrency, size, timeout and hard safety ceilings; provider limits may further restrict. Define windows, defaults, units, quota persistence and retry accounting before implementation. No approved fixed numeric rates or prices. A zero generation limit disables new generation for that capability, not valid cached playback. Budget exhaustion selects compatible alternatives; do not bypass limits via retries, multiple tabs or resume.

Keep a small rolling queue; prepare ahead only within budget, adapt on meaningful events and discard obsolete work. Stop speculative work while paused or closed. Cancellation/revision fencing prevents late publication even where external providers cannot cancel. Bounded tool contexts and history compaction prevent indefinite accumulation. See [AI tool execution](../../architecture/modules/ai-tools.md) for current executor limits; do not mistake those defaults for final Tutor budgets.
