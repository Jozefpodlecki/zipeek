# AI Tutor presentation and settings

Requirements AT-01–04, AT-11–14. Dedicated `/ai` landing page and `/ai/session/:id` session route proposed; use existing hash/base routing conventions. Landing page provides start or resume, service readiness and optional link to global Settings; no complex manual configuration. Start requires primary AI availability, not all optional services. Explain blocked admission and unavailable AI with actionable states.

## Full-screen workspace

Cover the entire application viewport like Practice, without ordinary shell navigation. Explicit Pause and Close (confirm termination), active learning objective, current activity and service notices. Preserve sufficient space for large interactive activities. Exercise-first presentation, collapsible desktop tutor sidebar and mobile drawer; tutor instructions can also be standalone unscored learning interactions. Render typed tutor blocks through registered components. Contextual request shortcuts and comprehensive builder, no free-text chat composer. Preserve partial exercise state on tutor interaction and panel collapse. Show help/assistance and its implications without revealing answers accidentally. Skip and structured report controls available.

Use existing typography, themes, accessibility, reduced motion and diagnostic selector conventions. Keyboard focus, screen-reader names, responsive drawer focus management, touch targets, scroll behavior and long Hanzi/explanation rendering must be verified. Use shared UI primitives, not AI-generated interface markup. Service status and preparation indicators should not flood the learner with repeated errors. Periodic progress summaries and final evidence-backed summary; no fixed duration or automatic end.

## Global Settings

Extend existing Preferences/Settings only where Tutor-specific learning preferences, explanation language, generation budgets, queue/cache/history limits and exercise preferences are needed. Reuse existing appearance, Hanzi sizing, accessibility, provider/model, TTS/STT and image-service settings. No duplicate persistence, separate configuration wizard or competing per-session overrides. Temporary Tutor requests modify current planning, not global preferences. Pause before opening Settings; resume same session and refresh changes. Font changes affect presentation, optional service changes revalidate affected activities. Primary provider/model cannot change for unfinished session; close before selecting a different one for Tutor. Exact UI placement and defaults require source design; no numerical values approved.
