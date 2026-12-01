## R711 WIP: WASM DuckDB connection and transaction ownership (unverified)

- Encapsulated the JavaScript `AsyncDuckDB` and `AsyncDuckDBConnection` bindings behind `duckdb_api::DuckDb` and `duckdb_api::DbConnection`.
- Added an exclusively borrowing `DbTransaction` with asynchronous begin, query, commit, rollback and `complete` cleanup.
- A transaction dropped before completion marks its connection unusable; the owning session closes the connection and worker rather than silently reusing it. No asynchronous rollback is attempted from the transaction destructor.
- Added structured transaction begin/commit/rollback/combined-cleanup error variants that retain both operation and rollback errors.
- Migrated personal learning event recording, recognition history recording, erase, and persistence simulation away from the free `run_transaction` helper.
- No new dependencies or database schema changes.
- Static source checks only. Rust toolchain, WASM compilation, tests and browser checks were unavailable and remain pending.

# R711 WIP — Recorded Statistics Evidence Integration

## Production Stats

- Expanded the default personal Practice dashboard from four to six sections: Overview, Exercises, Recorded Items, Skills Evidence, Needs Attention, and History.
- Added a 28-calendar-day activity timeline built from stored session timestamps and attempt counts, including days with no activity.
- Added capability-level evidence summaries and item-level UTC observation-day counts.
- Added diagnostic threshold-day counts that require ten unassisted correct item observations across three distinct saved sessions. These are **not** verified recognition days or mastery awards; learner-local calendar policy and further competency requirements remain outstanding.
- Added a saved-evidence-based needs-attention view ordered by incorrect observations, without inventing a review-due state.
- Stats reloads stored Practice history after the simulator run reaches a terminal phase while leaving ongoing writes alone.

## Simulator recording

- Saved Hanzi recognition observations from Matching or Multiple Choice now retain the canonical character target as `hanzi_recognition` capability evidence.
- Added `HanziRecognition` to the personal Practice evidence validator's allowed capability types.

## Scope

- No demonstration-data injection into the production Stats source.
- No learner-profile mastery awards, game journal, grammar/radical canonical item mapping, or course mosaic reveal implemented in this checkpoint.
- No dependencies added or lockfile changed.

## Verification

- Source and ZIP integrity verified; Windows case-insensitive archive collisions checked.
- Cargo/Rust/WASM compilation and browser interaction cannot be verified in this environment.

# R711 WIP - Profile Word Sets usability

- Constrained the selected Word Set's vocabulary to a keyboard-focusable, independently scrolling region below its persistent name and search controls.
- Constrained the sidebar's set picker to a bounded scroll region, displayed long collection names without truncating them to indistinguishable prefixes, and simplified the Practice action label.
- Moved Word Set JSON backup and restore from the set-management sidebar to a dedicated Profile tab.
- Replaced the two-click inline deletion state with a named-set confirmation dialog, explicit Cancel and Delete actions, initial focus and keyboard dismissal.
- Updated browser tests for the new backup tab and cancellable deletion dialog.
- Newly acquired curriculum Word Sets now use `Course title - N` identifiers rather than `(N/total)` labels; existing saved names are not rewritten.
- No database schema or third-party dependency changes.
- Static source checks completed. Cargo, Rustfmt and browser rendering were unavailable; compile and interaction verification remain outstanding.
