# Application policy and runtime service boundary

The [crate responsibility register](../crate-responsibilities.md) owns placement and manifest declarations. This article describes the executable boundary between portable policy and runtime adapters; it does not establish build acceptance.

## Application entry points

`crates/zipeek-application/src/lib.rs` exposes `onboarding`, `runtime` and `service_providers` without a feature gate. The remaining public modules are gated by the corresponding features: dictionary, operations, preferences, speech, simulation, practice, statistics, personal-data (`personal_data`) and notifications. These are compile-time capabilities, not runtime permissions. Application may consume DB record types through optional dependencies; it does not own SQL execution or concrete browser handles.

## Runtime policy

`runtime.rs` defines `RuntimeKind`. The native platform mapping accepts windows, macos and linux as Desktop, android as Android, and other strings as Unknown. Browser is a distinct runtime selected by the host adapter.

| Runtime | Native database | Managed services | Remote AI permitted | Desktop controls |
| --- | --- | --- | --- | --- |
| Browser | No | No | No | No |
| Desktop | Yes | Yes | Yes | Yes |
| Android | Yes | No | Yes | No |
| Unknown | No | No | No | No |

These predicates express policy, not provider health, actual configuration or successful database initialization. Tests in `runtime.rs` cover Android separation, platform mapping and Unknown restrictions; execution remains outstanding.

## Scoped operations

`operations.rs` implements `RequestScope` using shared `Rc` and `Cell` state. Clones share generation, active ticket and closed state. `begin` invalidates the previous generation and admits a new ticket unless closed; `try_begin` rejects closed or already active scopes. `invalidate` advances the generation with wrapping arithmetic and clears admission. `close` permanently closes the shared scope and invalidates the ticket. `RequestTicket::is_current` checks active generation equality; `complete` releases only the current ticket and returns whether it did so. Dropping a stale ticket cannot release a newer operation. These are local publication/admission fences, not network cancellation, durable revision guards or thread-safe locks. Existing tests cover abandoned admission and obsolete ticket drop.

## Runtime adapters

`crates/zipeek-services/src/lib.rs` exposes `AppServices::detect_runtime` and asynchronous `create`. Creation detects runtime, loads a native bridge if present, and on WASM constructs personal database availability from the window and native-database policy. The service object retains runtime, optional shared native client, WASM personal database availability and, under image-generation, contextual request scope and vocabulary image cache. Its accessors construct typed maintenance, export, process, database, AI, image, multiplayer, window and lifecycle adapters; refinement is debug-only. The private desktop bridge accessor distinguishes Browser bridge absence from unsupported desktop capability. Native bridge absence remains a separate error. `ServiceError` preserves native, personal database and WASM browser database failures and distinguishes unavailable capability, invalid response and invalid image identity.

Feature-gated WASM adapters include dictionary, word sets, Hanzi, materials, Practice, speech, simulation and learning. Documents, preferences, image generation, monitoring and recorded audio have feature gates without a WASM gate at their public module declaration; that does not prove all operations work on native. `materials/mod.rs` exposes grammar/world/character-set contracts and wraps a cloned dictionary `Database` in `MaterialRepository`; it is not the Sentence Bank persistence owner.

## Integration and verification

Web composes providers and owns component lifetime and publication. Application owns portable transitions; Services executes runtime-dependent requests; DB owns queries and durable transactions. See [plugin service access](../plugins/service-access.md), [Practice session storage](practice-session-storage.md) and [Sentence Bank storage](../../dictionary-data/schema/sentence-bank-storage.md). Runtime and request-scope tests and Services capability tests exist in source; no execution evidence is asserted here. Detailed Practice, speech, storage and provider contracts remain in their specialist articles and require their own reconciliation.
