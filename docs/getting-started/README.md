# Getting started with Zipeek

Zipeek is a Rust/Yew WASM application for Chinese learning. The application uses a pregenerated DuckDB dictionary and has separate build, test, and E2E workflows.

## Before the first run

Read the [repository README](../../README.md) for current prerequisites and platform instructions. Consult [AGENTS](../../AGENTS.md) for code policy, approved-decision precedence and validation expectations. Do not run dependency upgrades without explicit approval.

## Find your way around

- [Product and UX](../product-ux/product.md) introduces the application.
- [Practice overview](../learning-practice/practice/practice-overview.md) explains the learner workflow and authoritative outcomes.
- [Architecture](../architecture/architecture.md) identifies the main runtime components.
- [Dictionary and regeneration](../dictionary-data/schema/db.md) describes data preparation and validation.
- [Build and deployment](../build-deployment/ci.md) documents build gates and CI tasks.
- [Testing](../testing-quality/acceptance/testing.md) explains the validation levels.
- [Project tasks](../project-management/tasks.md) distinguishes unfinished work from verified implementation.

## Rebuilding the dictionary

Run these commands from the repository root after completing the prerequisites in the repository README. Git and network access are required for the first acquisition of missing source data. Keep the acquired source manifests and pinned inputs for subsequent builds.

```powershell
cargo make prepare-decompositions
cargo make db-check
cargo make db-generate
cargo make db-compress
cargo make db-install
cargo make db-browse-check
```

| Step | What it does |
| --- | --- |
| prepare-decompositions | Acquires and verifies the pinned Hanzi component corpus. |
| db-check | Validates and imports source data in memory without publishing a database. |
| db-generate | Generates a fresh dictionary candidate under target/db-workflow/generated; automatically prepares the required decomposition source. |
| db-compress | Compresses the generated candidate for installation. |
| db-install | Installs the latest successful candidate and its associated reports and notices. |
| db-browse-check | Verifies the installed dictionary through the native browse check. |

Stop if any command fails. Do not install a failed candidate or modify DuckDB files manually. For missing tools, failed source verification or artifact recovery, consult the [regeneration reference](../dictionary-data/schema/regeneration.md). Once installation and verification succeed, run `cargo make serve` for the browser application or use the desktop launch instructions in the [repository README](../../README.md).

## First verification

From the project root, use the commands appropriate to the change. For documentation edits, regenerate the Docs index with `cargo make docs`, then run `cargo make docs-validate`. For Rust and browser work, follow the [testing specification](../testing-quality/acceptance/testing.md).

A successful documentation validation is not evidence that Rust, WASM or Chrome builds pass.
