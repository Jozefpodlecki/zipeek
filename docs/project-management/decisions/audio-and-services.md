# Speech, AI and service availability decisions

Part of the [Web and UI](web-and-ui.md) contract. See [current product policy](current-product-policy.md) for superseding current requirements; dated entries are approval provenance, not implementation or acceptance claims.

## D32 Web Speech API for pronunciation

**Status:** Approved UX requirement, recorded 2026-10-27 in A22; not implemented.
**Owner:** UX,
[PRODUCT](../../product-ux/product.md),
[web-shell](../../architecture/modules/web-shell.md).
**Index row:** [D32](index.md#current-approved-policies).

Provide the existing yew_icons/lucide volume icon as a Listen action on the daily
card, match cards and MCQ prompts/answers displaying hanzi or pinyin. Use
window.speechSynthesis.speak with a SpeechSynthesisUtterance and lang='zh-CN'.
No audio files, assets or DB columns. Voice support/quality varies by OS/browser.

Apply the supplied fallback assumption: speak the simplified hanzi of the word
the control represents regardless of its displayed label. No alternative
per-surface rule has been selected. Tests spy/stub the invocation and its text/
language, never assert that sound was audible. Browser interop stays in web;
any feature/dependency additions still require an explicit implementation plan.


## A35 implementation amendment - 2026-10-28

D31 is implemented: Rust-source utilities, @theme aliases and critical bootstrap
exceptions replace the bespoke shell/card stylesheet. The legacy v3 config is
removed; no dependency pins/features change. D24/D25 shell cleanup is implemented
with label-only navigation and the repository icon in the footer. The user
explicitly approved a single horizontal footer row with attribution text allowed
to wrap inside its item at 400px. This refines the previous single-text-line
requirement without changing attribution or external repository-link semantics.

Light muted text changes from slate #64748b to #475569 to meet conservative
contrast checks over translucent surfaces. The landscape and other palette tokens
are preserved. Tailwind md/lg boundaries and full-width content implement the
recorded responsive policy; future exercise/Browse layouts remain their feature
tasks. D29 state/motion proposals and D32 pronunciation remain unimplemented.

## D43 Future settings and experimental AI/audio directions

Recorded and clarified by the user 2026-10-29 under A53. Remove matching green
success checkmarks in future A54, retaining clear matched state; MCQ feedback
icons are not included. Add future Settings/theme selection and a preference
to hide Listen icons and speak on a word/card click (A57).

Two future audio exercises are distinct: microphone pronunciation (A58) and
hearing a word then identifying it from three options (A60). Both are
experimental and independently toggleable in Settings. Eligibility is required;
the reported Chinese er/2 synthesis issue must be evaluated. Recognition,
voice qualification, defaults, option labels and scoring remain open.

Future sentence translation (A59) samples 20 random words and asks AI to make
a sentence using a useful subset, not necessarily all 20. Direction, grading
and generation/runtime architecture remain open. Local generator-side AI tags
are requested under A56, but taxonomy and schema are not resolved.

These are future requirements, not implemented routes, features, tag schema or
new approved runtime dependencies. FUTURE owns the
full requirements/open choices; TASKS owns their live status.


D43 amendment (2026-10-29): sentence translation is experimental and enabled
in Settings too. The user configures an AI connection, initially targeting
local LM Studio: endpoint/model and API token when required by server auth.
API-key necessity depends on server configuration, not merely on enabling the
feature. A57/A59 must validate browser CORS and hosted Pages local/loopback
permissions before claiming connection support; exact persistence and UI remain
open. No hosted provider/model, shared secret, proxy or dependency is approved
by this direction. See FUTURE's AI connection section for verified platform
references and the distinction between local development and Pages.


## D53 - Required AI service availability
**Status:** Approved product behavior, implementation and browser verification pending.

An exercise that depends on an AI service must be disabled when that service is unavailable, with an accessible and actionable explanation. A configured endpoint or selected model alone does not establish availability. Verify the actual required service capability and avoid stale probe results. Locally authored exercises that genuinely require no AI may remain available only when their contract identifies them as offline exercises. Never silently substitute fabricated AI output. Preserve retry and Settings navigation.

## D56 - Dual speech-recognition backends
**Status:** Approved product direction, provider integration and scoring acceptance pending.

The new speech-to-text exercise must support both browser recognition and a configured local speech-recognition service behind one typed capability and result boundary. Explicitly signal which provider is active, require microphone permission, handle unavailability and interruptions, and avoid uploading audio to an unapproved remote provider. Browser recognition may use a browser-managed service; disclose that characteristic before enabling it. A transcript match is not automatically pronunciation mastery: assessment confidence and scoring need separate approval and test evidence.

## R940 approved playback architecture

Desktop and standalone browser remain first-class. Frontend playback uses a private boxed dyn adapter in a tuple-struct semantic AudioService, shared through Rc. Resolve host capabilities at bootstrap using existing Tauri detection; never infer host from WASM target. Native output belongs to the desktop or Android host, not the speech server. Browser playback remains available. Speech generation, playback failure and cache lifecycles remain independent. Fallback must not duplicate partially played audio. R940 implements only the browser adapter foundation; native output, capability resolution, unified local speech progress/seek and shared preview ownership remain outstanding. Rodio/CPAL are not present in the current lockfile; dependency selection and native acceptance remain open.

R943 approves Rodio 0.23.0 and transitive CPAL, with native Windows, Linux, macOS and Android output. Keep Android minSdk 28 and browser playback independent. Resolve the root lockfile with Cargo and verify native targets before acceptance.
