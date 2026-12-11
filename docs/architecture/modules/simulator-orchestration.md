# Simulator orchestration

The Simulator creates deterministic synthetic learning scenarios and optionally records their events in the existing personal learning database. It is not a learner-facing source of actual knowledge evidence.

## Ownership

| Layer | Owns |
| --- | --- |
| `zipeek-simulator` | Configuration validation, seeded scenario planning, bounded synchronous/cooperative generation, cancellation, event ordering, activity selection, recognition/rehearsal scheduling, game outcomes, recognition/knowledge/outcome projections, and (with `resolved-catalogue`) validated catalogue identities, synthetic Icon Pairs resolution and study-set projection |
| `zipeek-application::simulation` | Learning-event encoding into existing history rows, recording batch sequencing, generation-fence requests, committed-record accounting and recording invariants |
| `zipeek-services::simulation` | Query execution and staged catalogue loading from dictionary and material repositories |
| `zipeek-services::learning` | Typed history repository operations |
| `zipeek-web::simulator` | Yew configuration, task lifecycle, preview versus history replacement, cancellation admission, progress, responsiveness diagnostics, browser storage-generation fencing and concrete batch import adapter |
| `zipeek-browser::time` | Cooperative event-loop yield |

The engine never accesses a database, network service, DOM, Yew or Tauri handle. The simulator's `resolved-catalogue` feature (enabled by default) adds the portable `zipeek-core` dependency for canonical `WordId` and FNV-1a identity resolution. Application and services explicitly request this feature. Services catalogue loading no longer activates the application simulation feature; services recorded audio retains its own application dependency. The portable engine may be selected without the resolved-catalogue feature. Reduced feature combinations are not yet compiler-verified; this is not a change to the default product or routes.

The web page uses a typed draft reducer for configuration edits and a separate toolbar receiving execution state and commands. The deterministic engine remains independent.

## Engine structure

- `scenario/`: configuration, domain model, bounded progress, synchronous and cooperative generation, and the private builder. The builder has typed vocabulary, Hanzi, radical, grammar, incidental vocabulary, games and finished phases. Advancement keeps the original draw and rehearsal ordering, including the Hanzi rotation draw. Finalization owns session ordering, knowledge projection and verification.
- `catalog/`: exercise identities, subject eligibility and weighted activity distribution. Existing catalogue order is significant for seeded draws.
- `resolved_catalogue/`: staged input validation, canonical item identities, synthetic Icon Pairs resolution and portable study-set construction. The caller supplies catalogue entries, not query handles.
- `scheduling/`: recognition and repeated rehearsal schedules; one qualifying-session quota serves scheduling, configuration bounds and recognition projection.
- `games/`: shared outcome tuning and typed game-specific round construction.
- `reporting/`: recognition and knowledge projections, plus aggregate scenario outcomes. `ScenarioReport::prepare` receives the canonical exercise-title mapping from the caller to retain existing labels and ordering without a dependency on the exercise implementation crate.

`SimulatorCatalogueBuilder` validates each loaded subject before the service reads the next. It cannot finish until all catalogue parts are supplied. Web supplies only static Icon Pairs identity strings (not icon handles or Yew types); the engine sorts, deduplicates and resolves deterministic observations. `generate_scenario` owns the bounded generation loop, cancellation checks, percentage calculation and cooperative yield points. Its `GenerationObserver` lets web retain responsiveness measurements and progress messages without injecting a browser clock into the engine. The seed, event sequence, identity format, quotas and random draw order are intended unchanged.

## Recording boundary

Preview performs no history replacement. A recording run preflights identities, generates the scenario, verifies that Practice records exist and encodes study sets before replacing history. The web task retains replacement admission, storage-phase transitions, the concrete destructive history operation and final storage-generation check.

`zipeek-application::simulation::record_scenario` uses a `RecordingPort` for generation guards, measured event preparation, committed study-set and event imports, committed-record notifications, progress and cooperative yield. It preserves the existing `IMPORT_BATCH_EVENTS` threshold and event-aligned flushing, cancellation checks and final count invariants. The web recording adapter supplies worker callbacks, typed storage errors, existing progress allocation and browser yield. Already-dispatched worker operations are not atomically fenced by storage-generation checks. Application does not directly erase or write history, and does not own Yew, Tauri or browser handles. Native/WASM evidence storage contracts and database schema remain unchanged.

## Outstanding

Compiler and runtime verification, independent feature-profile acceptance, exact deterministic output comparison and responsiveness measurement remain open. Product-level Simulator route gating is deferred until a reduced distribution is required. The destructive-history replacement and worker lifecycle remain intentionally with the host adapter. See [crate responsibilities](../crate-responsibilities.md) and [learning evidence](../../learning-practice/practice/learning-evidence.md).
