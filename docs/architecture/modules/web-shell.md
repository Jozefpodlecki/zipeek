# Web shell and startup boundaries

This page describes the checked-in Rust/Yew implementation. Approved changes that have not been implemented are kept in [interface and platform policy](../../product-ux/foundation/interface-and-platform-policy.md), [visual review](../../product-ux/references/ui-screenshot-review.md) and [Current state](../../project-management/current.md).

## Bootstrap and theme

`crates/zipeek-web/index.html` provides the static loading shell before WASM mounts. `crates/zipeek-web/src/app/bootstrap.rs` applies the stored theme and appearance preferences before rendering `crates/zipeek-web/src/app/root.rs`. A static bootstrap failure must be distinguished from a dictionary initialization failure after Yew starts.

## Native preference bootstrap

The composition root now awaits `PreferencesStore::connect` after host readiness. Native clients subscribe to revision invalidations before hydration and read the authoritative host repository; subscription and read failures stop bootstrap rather than selecting browser storage. Each frontend retains a revision-fenced preference cache and scoped subscription. Successful changes publish existing configuration, navigation and recording notifications; theme and appearance observe the same store without persisting incoming events. Browser mode retains its own storage backend and serializes preference writes with Web Locks. Speech voices, AI URLs/models, Practice profiles and native onboarding now use the same preference document. Provider credentials remain session-local. The root publishes one reactive `Preferences` context; `use_preferences()` reads that snapshot, while the existing preference service performs asynchronous mutations. Persisted controls do not keep per-field copies of that state. Application owns typed `PreferenceError` validation and field-conflict errors; native persistence and IPC failures remain boundary errors.

## Database ownership

`DatabaseProvider` (`crates/zipeek-web/src/platform/database/provider.rs`) owns database state and retry commands. In `app/root.rs`, `OperationalApplication` wraps the operational providers, shell and route switch in `DatabaseBoundary`. The boundary renders loading, ready or failure content; operational routes (including Docs, Settings and Statistics) are not exempt in the current source. `EntryBoundary` separately controls onboarding; its enter callback requires ready status and a usable dictionary. The failure boundary exposes retry and a guarded dictionary WAL recovery action. Browser acceptance of startup and recovery remains outstanding. See [presentation lifecycle](ui-presentation-lifecycle.md) for ownership and publication limits.

## Navigation and practice shell

`AppShell` (`crates/zipeek-web/src/app/shell/app_shell/mod.rs`) owns the shared header, sidebar, footer, session reminder and route-specific layouts. Active local Practice sessions use a dedicated immersive shell with a compact desktop title bar that reuses native window controls and the New window action. The custom native frame remains enabled without mounting the application navigation workspace. Course lessons also use a dedicated layout. The general shell still computes and passes a centered route title to its header. Removing it to make space for the approved long dragon progress indicator is future work, not current source behavior.

## Other-tab detection

`OtherTabIndicator` (`crates/zipeek-web/src/app/shell/app_shell/other_tab/mod.rs`) uses a `BroadcastChannel` coordinator (`crates/zipeek-web/src/app/shell/app_shell/other_tab/coordinator.rs`) with periodic peer heartbeats. Its current UI is a bottom-right informational warning when peers exist. The coordinator observes presence, not ordered exclusive ownership, and the source does not implement the approved first-tab-wins full-screen blocking protocol. Do not claim multi-tab write exclusivity or crash takeover safety based on this warning.

## Deployment and verification

The hash router runs at local root and the hosted `/zipeek/` prefix. Static source checks establish file wiring, not successful boot, database loading, browser storage persistence or layout. Verify relevant startup and navigation journeys at both base paths with an actual build and browser test.

## Landing desktop download

The first-visit landing page offers a secondary **Download Zipeek** link only on the official browser deployment at `https://jozefpodlecki.dev/zipeek/`. It opens `https://github.com/Jozefpodlecki/zipeek/releases` in a new tab with `noopener noreferrer`, allowing the learner to select a release and installer. It is independent of the Get started action and preferences. The entire section is omitted elsewhere, including desktop, local root and local Pages builds, during onboarding and after entry.

`zipeek-application::onboarding` owns the portable eligibility predicate and release destination. `zipeek-web/src/platform/browser/deployment.rs` obtains the actual location and existing desktop runtime flag. HTTPS, the exact hostname, the default HTTPS port and the `/zipeek` path boundary are required; query and hash routing are irrelevant. Unreadable location fields fail closed. No production test switch, network lookup or release-build inference is used. [Shell coverage](../../testing-quality/e2e/shell.md) describes the authored, not yet executed, tests.

## Native application windows

Desktop `setup.rs` composes one `ApplicationWindows` with its `AppHandle` and shared registry. The service owns blocking window creation, unique labels, primary/secondary lifecycle, monitor-aware cascade, primary geometry persistence, exclusive Practice leases, native operation/maintenance admission and playback arbitration. Tauri commands receive the trusted calling window and delegate semantic operations. Every secondary loads the existing frontend at the dashboard, with its own router, component state and handwriting canvas. The existing navigation menu, compact header action and Ctrl+N or Cmd+N open another window. No separate native File menu is installed. Browser and Android additional-window controls remain capability-gated.

The frontend provider subscribes before its status read and fences revisions. Shared learning, Word Sets and dictionary changes invalidate affected views without replacing active session snapshots. Practice tokens change on reacquisition; delayed releases cannot clear newer ownership. Window destruction releases its ownership. Session mutations also check native ownership while holding the existing browser repository lock; secondary recovery surfaces focus the active owner and do not offer deletion. A close request routes the owner to its existing session exit surface; primary closure confirms the actual secondary count, while secondary closure retains shared resources. Playback grants wait for cancellation acknowledgements from other connected clients, and older grants cannot cancel newer playback.

Source implementation and selected Windows concurrency checks do not establish complete multi-window acceptance. Renderer-crash recovery, complete session/handwriting journeys, geometry across monitors and restart, audio device behavior, and cross-window maintenance of browser-held personal data still require acceptance. Full app reset retains the exclusive browser-storage guard, and native reset admission precedes browser cleanup. Backup restoration and other browser-held destructive operations still need a complete coordinated maintenance boundary. Do not interpret native database maintenance admission as covering an entire frontend backup or reset workflow.
