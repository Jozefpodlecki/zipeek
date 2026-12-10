# AI Tutor multimodal content

Requirements AT-12, AT-15–16. Provide composable presentation capabilities, not duplicate exercise families. Supported activities may declare primary instruction, text stimulus, optional image/audio, context, answer mechanism, assistance and feedback. Images may enrich Translate Sentence, Fill Blank, Transformation, MCQ or other suitable activities only after their actual engine/host contracts support that combination. Shared UI owns layout and reusable controls; exercise/application owns semantics.

## Learning scenes

Reuse a generated contextual scene across objectives where appropriate: a person eating a red apple in a kitchen, wearing red clothing, with a banana on a table can support vocabulary, sentence translation, colour identification, grammar and listening. Scenes are contextual resources with explicit stimulus role, not canonical dictionary illustrations. Avoid overuse, ambiguous objects or revealing answers unintentionally; verify each activity independently and vary context when testing transfer.

## Resource ownership

Cache accepted images and audio locally under bounded retention with stable references from current/pending activities and retained history. Distinguish cache keys (content, generation settings and relevant provider/version) from temporary browser URLs and handles. Reuse compatible cached assets without charging a new generation request. Protect required active/recovery references against eviction; if storage cannot admit a resource, select an alternative rather than exceed hard ceilings or corrupt the session. Release rejected/obsolete unreferenced resources; reconstruct ephemeral handles on resume. Reference-aware eviction, expiry, missing/corrupt resource recovery and cache accounting require implementation design. Do not write generated assets into curated dictionary or packaged source assets.

Use existing image and speech services, browser playback/capture lifecycles and optional capability discovery. Audio listening and speech assessment are distinct; do not infer STT or pronunciation grading from TTS availability. Pause/close cancel pending generation and stop capture; stale results cannot attach to a superseded activity. Provider-side cancellation may be best effort. See [service resilience](service-resilience.md) and [persistence](persistence-and-privacy.md).
