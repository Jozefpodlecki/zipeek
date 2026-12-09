# R818 WIP: Simulator engine and recording ownership

Archive: `zipeek-R818-WIP-simulator-engine-20261209-171806.zip`

Baseline: `zipeek-R818-WIP-portable-workflows-20261209-170723.zip`. Routine source checkpoint, not an accepted numbered release.

## Implemented

- Moved cooperative scenario generation (`GenerationObserver`, `GenerationOperation`, `generate_scenario`) into `zipeek-simulator`. Separated configuration, model, typed generation phases, progress, advancement and finalization. Preserved the existing phase order, Hanzi rotation draw, separate random streams, operation budgets, cancellation points, event ordering and verification logic at source level.
- Split the activity catalogue into identity, subject-policy and distribution modules; grouped recognition/rehearsal under scheduling; used a shared qualifying-session constant for configuration, scheduling and recognition projection. Split game tuning/outcome generation from game-specific round construction, and grouped recognition, knowledge and aggregate outcome reporting.
- Moved resolved catalogue validation, canonical item mapping, synthetic Icon Pairs resolution and study-set projection from application into the engine. Introduced the optional, default-enabled `resolved-catalogue` capability using the already existing `zipeek-core` crate for `WordId` and canonical FNV-1a. The engine remains platform-independent; there is no dependency on DB, Yew, Tauri, browser or services. Application and services request the feature explicitly. Service catalogue loading no longer enables application simulation; application simulation no longer directly enables core or exercises. The lockfile adds the internal simulator-to-core edge; external versions remain unchanged.
- Moved pure aggregate outcome reporting to the engine. The web caller passes the existing exercise-title function so grouping and displayed titles do not depend on changed label tables.
- Moved recording execution into `zipeek-application::simulation::record_scenario` through `RecordingPort`. The loop retains the existing import batch threshold, cancellation/fence checks, commit-before-accounting sequence, final count invariants and cooperative yields. Web retains typed error mapping, worker diagnostics, progress calculation, destructive history replacement admission and concrete commits.
- Updated owning Simulator documentation, the crate responsibility and feature contracts, coding standards, and the current backlog. Existing Docs paths, root README and AGENTS remain unchanged. No new crates or external dependency upgrades.

## Source inventory

| Crate | Previous Rust lines | Current Rust lines | Rust files |
| --- | ---: | ---: | ---: |
| `zipeek-simulator` | 3,136 | 3,780 | 14 → 38 |
| `zipeek-application` | 5,550 | 5,162 | 55 → 53 |
| `zipeek-web` | 89,529 | 89,521 | 903 → 904 |
| `zipeek-services` | 6,362 | 6,362 | 54 → 54 |

18 modified existing files, 35 added paths and 12 removed paths relative to the baseline; 2942 total files. Existing unit tests were relocated with their source, not added or executed.

## Outstanding and limitations

No compilation, unit tests, runtime/browser verification, Rustfmt, Cargo dependency resolution, Docs index regeneration or native unpack acceptance performed, in accordance with the requested source-only workflow and unavailable Rust tooling. Seeded output, feature closure, exact runtime behavior and error/progress equivalence are implementation objectives, not accepted verification results. Existing worker operations already dispatched are not atomically storage-generation fenced. Product-level Simulator gating is deferred. Practice session-store/observation coordination, bounded journal storage, speech lifecycle and other prior backlog items remain open; Windows sidecar access denial remains unresolved. No database schema, persisted-data format, generated asset or learning-data modifications intended. Archive integrity and byte inventory checks are delivery checks only.
