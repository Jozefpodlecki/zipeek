# Architecture refactor opportunities (2026-11-28 source audit)

Read-only recommendations based on the R706 source tree. No items below are implemented by the service recovery change. Prioritize validated boundaries and tests over splitting files by length alone.

| Priority | Current source | Evidence and improvement opportunity |
| --- | --- | --- |
| 1 | `crates/zipeek-browser/src/local_speech/mod.rs` | Microphone capture, audio playback, origin checks and resource cleanup share one 1,054-line module and 45 functions. Extract a lifecycle-owning recorder/playback adapter with explicit cancellation and URL revocation tests. |
| 2 | `crates/zipeek-tts-stt/src/speech.rs` | An 832-line service implements model-path discovery, engine initialization, readiness, device configuration and shutdown. Separate engine lifecycle supervision from model/discovery policy while preserving capability responses. |
| 3 | `crates/zipeek-web/src/services/ai/mod.rs` | The 739-line client coordinates connection configuration, generation methods, translation and strict-scene response validation. Keep the protocol validator authoritative and isolate transport from UI-facing operations. |
| 4 | `crates/zipeek-app/src/database/mod.rs` | A 660-line native database layer combines path resolution, worker access, personal history and dictionary queries. Separate read-only dictionary operations from personal-data mutation and transaction boundaries. |
| 5 | `crates/zipeek-web/src/services/practice_generated.rs` | Generation preparation combines multiple exercise types, untrusted payload validation and mapping. Use typed per-mechanic validators and centralize allowed sizes/fields while keeping seeded generation stable. |
| 6 | `crates/zipeek-cli/src/archive/unpack.rs` | An 854-line installer implements ZIP limits, source validation, protected asset decisions, filesystem staging and rollback. Extract a pure install plan/validation layer from filesystem mutation, then failure-injection test atomic rollback. |
| 7 | `crates/zipeek-web/src/pages/learning/hanzi_writing/practice/controller.rs` | A 708-line controller owns pointer ink, replay gating, stroke feedback and asynchronous character selection. Isolate immutable session transitions and enforce cancellation on character changes. |
| 8 | `crates/zipeek-web/src/pages/learning/courses/guided_bank.rs` | A 718-line module contains course assembly, matching rules and selection state. Move answer acceptance and undo/replay rules into pure pedagogical domain logic if they are not already shared. |
| 9 | `crates/zipeek-e2e/src/harness/ai_fixture.rs` | A 757-line HTTP fixture builds responses and streams mock completions. Extract declarative scenarios while preserving native/hosted parity and malformed-response cases. |
| 10 | `crates/zipeek-web/src/services/practice_session_store/tests.rs` | 1,797 lines and 65 test functions span inventory, persistence, revision, scoring and restore behavior. Organize by domain behavior to make failures easier to trace, without weakening regression coverage. |

## Lifecycle hardening follow-up

The new Windows recovered-process path validates recorded PID, process creation time and executable. It does not authenticate the listening HTTP endpoint to the recovered PID. If stronger adversarial local-process resistance becomes a requirement, add a private IPC or authenticated handshake and Windows socket-to-PID verification as an explicitly approved security feature. Multi-instance ownership handoff, stale file recovery, shutdown retries, and process-handle permissions need live Windows testing before promotion.

## Suggested next batch

Begin with the three highest-consequence lifecycle boundaries: browser speech, native speech engine and AI transport. Keep dependency changes and personal storage/schema effects out of scope until approved and tested.
