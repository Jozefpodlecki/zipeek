# Architecture

Workspace architecture overview. Current package membership must be confirmed against the root Cargo manifest. This file describes code boundaries, not older proposals or historical release snapshots. See [Product](../product-ux/product.md), [UX](../product-ux/ux.md) and [current state](../project-management/current.md).

## Workspace

See the [crate responsibility register](crate-responsibilities.md) for every member’s ownership, exclusions, dependency declarations, feature contracts, platform resources and remaining work.

The root Cargo workspace contains:

| Package | Role |
| --- | --- |
| `zipeek-web` | Yew CSR application, router, shell, components, context hooks and remaining application orchestration |
| `zipeek-games` | Game feature Yew components, game engines and semantic icon catalogues; application services injected through typed adapters |
| `zipeek-core` | Shared vocabulary and learning-material types, validated sentence content, revisioned collections and deterministic round-domain primitives |
| `zipeek-exercises` | Practice definitions, material capabilities and planning, validated setup drafts and pure exercise/session domains |
| `zipeek-ai-protocol` | Authored prompts, typed tool wire contracts and validation of model responses, including sentence analysis and generated exercises |
| `zipeek-ai-core` | Provider-neutral generation requests, native tool definitions/calls/history, validation, streamed events, cancellation and backend capability contract |
| `zipeek-ai-server` | Inference-only local GGUF server with native tool calls over HTTP JSON/SSE and a separate binary realtime endpoint; restricted origins and bounded concurrency |
| `zipeek-ai-client` | OpenAI-compatible JSON/SSE transport for native and WASM, including fragmented tool-call assembly |
| `zipeek-ai-tools` | Application-owned tool registry, supported argument validation, bounded dispatch and multi-step execution through the AI client |
| `zipeek-lexical-sources` | Native read-only lexical evidence providers; typed Taiwan Mandarin and Shufa DTOs, disk-backed Kaikki index and projections, shared desktop/AI-tool adapter |
| `zipeek-logging` | Native executable tracing setup, independent terminal and UTF-8 file sinks, configurable filters, rotation, exclusive per-run timestamped files and scoped file-writer lifecycle; no inference or application policy |
| `zipeek-db` | Native/WASM database infrastructure, typed queries and personal-storage probe |
| `zipeek-data-protocol` | Canonical lexical types, validation, Protobuf schema and Prost codec |
| `zipeek-data-compiler` | Strict JSONL validation, source coverage audit, Protobuf compilation and export |
| `zipeek-assets` | Database-independent acquisition, source verification, stroke/decomposition parsing and recorded audio preparation |
| `zipeek-db-gen` | Standalone native generator for the read-only DuckDB dictionary and manifest |
| `zipeek-ui` | Shared UI components and semantic presentation styles |
| `zipeek-browser` | Browser capabilities, resource lifecycle primitives, HTTP/static assets, audio and speech recognition, file export, events and broadcast channels, frame scheduling, clocks, OPFS/Web Locks, storage generation and scoped object URLs |
| `zipeek-services` | Runtime-dependent typed repository execution, desktop service bridge, documents, recorded audio, image and health clients |
| `zipeek-application` | Portable preferences and backup contracts, Practice sessions and observations, evidence encoding and submission sequencing, notification state and subscriptions, speech policy and catalogue, cooperative simulation generation and Statistics projections |
| `zipeek-native` | Native downloads, sidecar registry, process ownership, health, provider clients, multiplayer, database worker/FTS and debug refinement; no Tauri handles |
| `zipeek-app` | Tauri host, commands, composition, database/refinement adapters and updater |
| `zipeek-plugin-core` | Portable plugin descriptors, registration and exercise plugin availability |
| `zipeek-plugin-web` | Yew route, drawer and workspace contribution contracts, validated registry and optional typed WASM service contexts |
| `zipeek-plugin-hanzi` | Concrete Studio writing and recognition workflows, route and drawer contributions |
| `zipeek-handwriting` | Portable ink geometry, matching, ordered-stroke recognition, animation state and sequential writing sessions |
| `zipeek-hanzi-writing` | Han character policy, references, recognition configuration and guided writing activity |
| `zipeek-hanzi-writing-web` | Reusable selected-character writing workspace, stroke preview, board, replay, canvas rendering and feedback views |
| `zipeek-themes` | Theme providers and resolution |
| `zipeek-e2e` | Managed Chrome E2E harness, scenarios and in-process Rust AI fixture |
| `zipeek-image-server` | Optional local image service |
| `zipeek-cli` | Clap command orchestration, asset and native dependency preparation, source pack/unpack, dictionary publication orchestration; no native DuckDB linkage |
| `zipeek-static-server` | Tokio/Axum server for already-built static Trunk assets, supporting root and Pages prefixes |

The WASM-only `zipeek-pedagogy-worker` library owns the independently compiled worker runtime and automatic `#[wasm_bindgen(start)]` initialization and typed readiness notification. The typed wire contract and recognition algorithms belong to `zipeek-pedagogy`; `zipeek-browser` owns the persistent request client. The application-scoped analysis provider in Statistics subscribes to committed learning notifications, respects learning-recording consent, coalesces refreshes, pauses during simulation, and terminates obsolete workers. It reads committed recognition observations through the existing personal database service; the worker never opens the database or writes authoritative learning projections.

Other workspace members include `zipeek-simulator`, `zipeek-geo-assets`, `zipeek-docs`, `zipeek-pedagogy`, `zipeek-tts-stt` and `zipeek-tts-stt-client`. `Cargo.toml` is authoritative for current members. Tool/version pins are enforced by manifests and lockfiles, not historical documentation.

## Capability boundaries (R818 WIP)

The default build retains the current capability set. Browser and services features group the newly separated capabilities; application features select portable domains and native download and service families are target-specific. Base services still include the desktop bridge and database adapter. The reduced feature combinations and native/WASM builds have not been compiler-verified. Product-level route and distribution gating is not introduced in this checkpoint.

Practice session transitions, evidence encoding and stale-write checks now belong to application; browser locking, durable storage and evidence submission orchestration remain in web. Native sidecar registry and process lifecycle belong to native; Tauri host composition remains in app. Speech catalogue ranking and provider policy are portable application logic while recognition is browser infrastructure. Learning history repository execution belongs to services. A separate speech crate is deferred until the remaining provider-independent boundary is established.

## Dictionary artifact boundary

The generator consumes curated Protobuf and produces a read-only DuckDB artifact. Source snapshots do not contain the generated database; inspect the local manifest after generation. See [database schema](../dictionary-data/schema/db.md).

The native data compiler separates mandatory lexical acquisition from independent difficulty and example enrichment. It owns deterministic source groups, durable lexical candidates, incremental 10,000-entry JSONL publication and digest-bound detached review. See [compiler architecture](modules/data-compiler.md) for state, identity, error and recovery contracts and current limitations.

## Native lexical evidence boundary

`zipeek-lexical-sources` owns typed remote/source DTOs, independently configurable Taiwan Mandarin and Shufa lookups and bounded disk-backed Kaikki lookup. Kaikki index headers and matching record DTOs are separate: the index retains sorted headword hashes and byte offsets, not a second in-memory dictionary. Its lookup returns typed, bounded evidence and distinguishes explicit Mandarin from unqualified Mandarin candidates. Remote providers decode typed DTOs and project bounded exact matches; transport and settings persistence are separate from projection. The desktop service and existing AI tool adapter share the same read-only provider API. Neither the providers nor the lookup tool mutate lexical tables or learning data. Both remote providers default disabled; native settings control each independently, without persistent response caching. Provider permission is not established by application configuration. See native lexical sources (`crates/zipeek-lexical-sources/README.md`) for configuration, transport and index contracts and verification limitations.

## Courses material ownership

Courses owns one workspace at `/courses`. Database-backed world features, associations and typed material sets replace the track pages, mosaics and course progression routes. The core crate owns validated domain identities; the dictionary owns immutable content; the separate personal database owns idempotent set acquisition. The web repository queries inventory and on-demand content, and its reducer rejects stale feature results. The final SVG renderer and contextual panel remain subsequent integration work. See [Courses world](../learning-practice/courses/unified-world.md).

The grammar domain is dictionary-owned. Material repositories query construction identities, categories, functions, realizations, examples and declarative recognition evidence; the pedagogy crate no longer builds or embeds a grammar catalogue. Portable selection and grading remain separate from catalogue storage and from practice evidence and recognition.

Browser functionality follows the [Rust/WASM interoperability contract](modules/rust-wasm-interop.md): Rust owns application state and lifecycle, `zipeek-browser` owns reusable browser bindings, Yew owns presentation, and permitted JavaScript stays a thin vendor/host boundary.

## Runtime

`crates/zipeek-web/index.html` is the canonical HTML template. The CLI generates `index.web.html` for browser builds and `index.desktop.html` for Tauri; both produce `index.html` in their respective distribution directories. Trunk builds the Yew/WASM app, which mounts the router and providers. Shared global state includes theme, dictionary readiness, Word Sets and exercise contexts. The app uses the `/#/` hash router for static hosting and `/zipeek/` as the Pages base path.

The database transport loads the generated compressed/verified artifact under `crates/zipeek-web/static/`. DuckDB-WASM opens it read-only and serves typed queries to Browse and Practice. Debug reads typed storage statistics through the database service and, in development builds only, offers an Overview/DuckDB/SQL tabbed view with a 100-row bounded SELECT terminal against the packaged read-only dictionary. Its SQL parser guardrails are not a security sandbox and it never connects to personal OPFS data. The displayed generator storage-compatibility version is manifest metadata, not proof of the WASM engine's default physical file storage version. Native generator and browser engine versions are distinct from manifest storage compatibility metadata.

Browser bootstrap owns an installation generation independent of preferences and onboarding completion. The root storage lifecycle hook owns its browser listeners and visible-document polling. A missing or replaced identity returns the document to onboarding through a full reload, not the destructive Settings reset runner. Selected persistence boundaries check the captured generation, and Simulator teardown cancels future batches. Already-dispatched worker operations are not atomically fenced. See [personal data storage](../dictionary-data/personal/personal-data-storage.md) for scope and limitations.

## Practice and AI data flow

The learner selects Practice options in the four-step setup. `zipeek-exercises::practice_draft` validates choices. Every supported Practice start creates a UUID v7 session in `PracticeSessionStore`, then navigates to `/practice/session/:id`. The only Practice routes are `/practice` and `/practice/session/:id`. The session stores a shared typed configuration map and per-step configuration references; old standalone exercise routes have been intentionally removed. `practice_generated.rs` generates a validated sentence using Settings-owned AI endpoint/model and saved direction; `pages/practice/generated_session.rs` renders its tiles, obtains model evaluation and sends a scored result to the host. `pages/practice/local_session.rs` manages advancement, interruption, restoration and completion cleanup.

The generation request carries a reproducible sampled vocabulary pool of at most ten entries. Model output is a Chinese and English sentence pair; Zipeek constructs sentence tiles and their canonical answer metadata. Other exercise families retain their dedicated runtime boundaries where applicable. The standalone sentence generation route and the free-text translator are not the same as UUID-backed Practice.

## Storage boundaries

- Generated dictionary: immutable/read-only DuckDB asset, manually regenerated and installed.
- Preferences and non-secret AI settings: `zipeek.preferences.v1` localStorage.
- Personal Word Sets/course progress/exclusions: separate localStorage categories with JSON backup and explicit deletion.
- Unfinished UUID Practice: `zipeek.practice.session.v1.*`, removed after finishing.
- Optional API key: tab-memory only.
- Personal OPFS/DuckDB: diagnostics/snapshot/probe and an unverified opt-in Practice-outcome writer; the latter is not yet browser-verified.

## Testing and deployment

The Rust E2E harness owns test servers, isolated Chrome sessions and a Rust AI fixture. The optional [native AI service](modules/ai-server.md) has its own runtime prerequisites and acceptance requirements. Test cases cover concrete routes under local root and Pages base paths. `cargo make e2e-full` compiles WASM and test targets before Chrome execution. See E2E, [data flow](modules/data-flow.md), [DB](../dictionary-data/schema/db.md) and [current acceptance](../project-management/current.md).

### Practice setup boundaries

`pages/practice/setup/page.rs` coordinates the setup reducer and page panels. Its sibling `validation.rs` computes launch eligibility without UI state changes, `launch.rs` owns route and session launch effects, `profiles.rs` owns the Yew profile controls while delegating persistence to `services/practice_profiles.rs`, and `session_recovery.rs` renders the existing-session recovery screen. The authoritative duplicate-session check remains in `PracticeSessionStore::create()`. This source-level refactor still requires WASM compilation and Chrome journey acceptance.


## Related components

See the component guides in this section for specific ownership and boundaries. The [editorial workflow](../dictionary-data/editorial-workflow.md) describes the active lexical refinement task.
