# AI Tutor session lifecycle

Requirements AT-01–05, AT-08, AT-14, AT-17. Independent Tutor and Practice coordinators share admission and activity/evidence infrastructure, not a single overloaded session model.

## Admission and exclusivity

One unfinished session per personal learning environment; ownership survives pause, reload and recovery. Both scored and unscored standalone learning activities and games are blocked, including direct-route attempts. Internal Tutor fallback activities execute under the same session ownership, not by launching standalone Practice. Passive reference operations (Dictionary browsing, pronunciation playback, Settings, Statistics, Docs) remain available after pause. Audit Courses, standalone writing/recognition/translation and game entry points against this policy. Use typed admission at application/persistence boundaries, not just disabled buttons. Serialize competing admission across tabs/windows; preserve storage-generation fences and existing personal-data safeguards. A conflict offers resume or explicit close of the existing session, not silent replacement.

## Lifecycle

| State/operation | Required behavior |
| --- | --- |
| Start | Check admission, global settings, original AI readiness, optional services, evidence and eligible targets; reserve admission during preparation. No new session without operational primary AI. |
| Preparing | Bounded first activity preparation; show progress/cancel. If primary AI fails before establishment, retry or cancel, release reservation safely. |
| Active | Full-screen instruction/assessment, bounded speculative preparation, valid evidence commits and explicit controls. Service degradation is orthogonal to lifecycle. |
| Pause | Checkpoint active activity and partial answer, accepted content, context and pending evidence; cancel outstanding work, stop capture/playback as appropriate, return to application shell only after recoverable state is safe. Keep admission. |
| Resume | Restore same identity, refresh settings, current evidence, optional capabilities and dictionary/contract versions. Original provider/model fixed; fallback if temporarily unavailable. Revalidate affected plans only. |
| Recover | Reload/crash/OS close or unexpected route exit must retain recoverable ownership; reject obsolete operations. No automatic destruction or duplicate admission. |
| Close | Explicit termination with confirmation; settle eligible evidence, cancel preparation, retain bounded history and release admission only after durable finalization. Show summary. |

No automatic end at a predetermined round count or milestone. Do not inherit the current Practice 1,000-step lifetime ceiling as a Tutor lifetime cap; use bounded rolling storage and durable evidence acknowledgements instead. Numerical queue/history limits are separate configuration decisions. No ordinary navigation inside the active workspace, hence no normal navigate-away auto-pause workflow; unexpected navigation still needs safe recovery.

## Concurrency and failure

Use session identity, activity identity, revision/generation tickets and storage-generation checks to reject stale preparation, results and callbacks after pause, skip, replan, reset or close. Cancel external work where supported; cancellation of a local future is not proof remote work stopped. A failed save or evidence commit must not silently release ownership or delete the last recoverable state. Preserve recording preferences and existing evidence submission/recovery rules. See [Practice storage](../../architecture/modules/practice-session-storage.md) for existing locks and unresolved atomicity limitations; future shared admission must be verified, not assumed.
