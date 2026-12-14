# Zipeek agent guide

The only root-level agent instruction file. Zipeek is a Rust/Yew WASM Mandarin dictionary and learning app with a Tauri host. The packaged dictionary is read-only in production; debug Tauri can refine the native dictionary. Personal learning data is separate. Hosted deployment uses `/zipeek/`.

## Required workflow

- Select the [agent execution profile](docs/engineering/agent-execution-profiles.md) from actual tools and current scope. Limited-toolchain ChatGPT sessions perform approved source refactors and documentation without unavailable build/test checks; deliver WIP and record deferred gates. Toolchain-enabled Codex sessions execute applicable acceptance checks; do not inherit temporary ChatGPT exclusions. Product name alone proves no capability.

- Follow explicit user decisions. Read [current state](docs/project-management/current.md), [agent workflow](docs/engineering/agent-workflow.md) and the relevant owning specifications; inspect current source, manifests and tests. Obtain approval before editing; routine steps inside approved scope require no second approval.
- Preserve user changes, private data, deterministic behavior, dependency pins, licensing and generated-asset boundaries. The physical dictionary schema version is always `1` during development, including after DDL changes. Regenerate and install the dictionary after structural changes; validate the actual structure. Do not change independent personal storage or interchange protocol versions to match it. No backward compatibility is required in active development: do not add legacy shims or migrations solely for obsolete formats. Destructive or dependency changes require approval.
- Follow [coding standards](docs/engineering/coding-standards.md) and the [crate responsibility register](docs/architecture/crate-responsibilities.md). Keep portable workflows, browser capabilities, native infrastructure, service adapters, SQL and presentation in their owning crates. Use domain folders, intentional exports and explicit capability features. Do not add frontend unit tests to `zipeek-web` or global warning suppressions.
- Reuse `zipeek-ui` controls and exact-match styles. Follow [UI architecture](docs/architecture/ui-architecture.md) for accessibility, diagnostic selectors, theme, motion, local interaction hooks and gallery rules. Keep feature state and services out of shared UI.
- Update owning documentation and concise current state; keep root README focused on onboarding. Follow [documentation maintenance](docs/project-management/documentation-quality.md) and regenerate/validate Docs when permitted. Use only docs-root-relative links within published articles.

## Find the owning contract

[Documentation index](docs/README.md) · [Architecture](docs/architecture/architecture.md) · [Approved decisions](docs/project-management/decisions/index.md) · [Commands](docs/build-deployment/commands.md) · [Testing](docs/testing-quality/acceptance/testing.md) · [Source handoff](docs/build-deployment/release-naming.md)

## Delivery

Report actual checks and limitations. Follow the source archive naming, root inventory, hygiene and acceptance contract; include current root `RELEASE_NOTES.md` in the single complete source ZIP. Never claim a WIP checkpoint is compiler-verified or accepted without evidence.
