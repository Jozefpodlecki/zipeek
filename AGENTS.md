# Zipeek agent guide

This is the only root-level agent instruction file. Zipeek is a Rust/Yew WASM Mandarin dictionary and learning application with a packaged DuckDB dictionary (read-only in production, directly writable in debug Tauri) and separate browser-local personal learning data. Hosted deployment uses `/zipeek/`.

## Before editing

- Follow explicit user decisions and approved project policy. Inspect current source, manifests and tests rather than relying on historical release notes.
- Read [current state](docs/project-management/current.md), the relevant owning documentation, and [agent workflow](docs/engineering/agent-workflow.md). Propose scope and obtain approval before editing; routine steps within approved scope need no further approval.
- No backward compatibility is required during active development. Do not add compatibility shims or migrations solely for obsolete formats. Destructive data changes and dependency changes still require approval.
- Preserve user changes, data integrity, licensing, dependency pins, reproducibility and private learning data. Do not hand-edit generated database or vendor binaries.
- Follow [coding standards](docs/engineering/coding-standards.md). In particular, `zipeek-web` contains application code only, grouped by domain; frontend tests belong in `zipeek-e2e`. Keep implementation details private, use ordinary `pub` for intentional exports, and avoid global warning suppressions.

## Documentation map

| Task | Read |
| --- | --- |
| All maintained documents | [Documentation index](docs/README.md) |
| Current work and policy decisions | [Current state](docs/project-management/current.md), [Decisions](docs/project-management/decisions/index.md) |
| Engineering conventions | [Coding standards](docs/engineering/coding-standards.md), [Agent workflow](docs/engineering/agent-workflow.md) |
| Crate, domain and UI boundaries | [Architecture](docs/architecture/architecture.md), [UI architecture](docs/architecture/ui-architecture.md) |
| Product and presentation | [Product](docs/product-ux/product.md), [UX](docs/product-ux/ux.md) |
| Lexical curation and database | [Editorial workflow](docs/dictionary-data/editorial-workflow.md), [DB](docs/dictionary-data/schema/db.md), [Personal data](docs/dictionary-data/personal/personal-data-storage.md) |
| Build, deployment and verification | [Testing](docs/testing-quality/acceptance/testing.md), [E2E](docs/testing-quality/e2e/e2e-architecture.md), [CI](docs/build-deployment/ci.md) |
| Source archive | [Release naming and acceptance](docs/build-deployment/release-naming.md) |

## Handoff

Run appropriate checks and report exactly what passed and what remains blocked. Update the owning specifications and concise current state, and regenerate and validate the Docs index when tooling permits. Deliver one complete source ZIP using the documented naming and unpack contract, with current root `RELEASE_NOTES.md`. Do not label a statically checked WIP archive as compiler-verified or accepted. Preserve source archive hygiene under the detailed agent workflow.
