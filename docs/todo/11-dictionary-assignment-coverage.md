# Dictionary assignment coverage and overlap audit

Status: open (approved outstanding taxonomy audit; routine expansion remains closed).

## Objective and dependencies

Audit assignment quality against the existing 700 definitions and 66 roots. Preserve category identities and source evidence. Coordinate canonical entry/sense ownership with task 09 before changing reconciliation.

## Source entry points

`crates/zipeek-data-compiler/src/editorial.rs`, `crates/zipeek-data-protocol/src/coverage.rs`, `crates/zipeek-data-compiler/src/refinement/generation/inference/mod.rs`, `crates/zipeek-db-gen/data/categories.csv`, and the editorial workflow specification.

## Implementation

Inspect the existing classification audit and category frequencies. Distinguish missing assignments, justified uncategorized senses and overlapping or redundant assignments without classifying by gloss keywords. Extend the existing audit with concrete diagnostics where supported by canonical evidence. Correct only evidence-backed assignments through existing compiler workflows. Preserve taxonomy count, IDs, licensing, provenance and dependency pins. Do not invent categories to improve coverage percentages.

## Compilation and acceptance

Check data protocol, compiler and generator. Run directly relevant existing audit tests. Regenerate/install the dictionary if canonical data changes; physical schema version stays 1. Validate actual category references and representative Browse/filter results. Report remaining linguistic review separately from structural coverage.
