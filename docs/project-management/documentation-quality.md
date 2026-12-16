# Documentation maintenance

The Docs route publishes current Markdown and linked assets from the `docs/` tree. Keep user instructions, engineering contracts, source attribution and active tasks. Do not publish completed-task chronologies, release histories or frozen audit snapshots. The single root handoff is separate.

Before editing, inspect the owning code and tests. Separate source implementation from runtime acceptance. Avoid fixed generated artifact counts in permanent guides. Keep approved requirements and pending work even when removing historical prose. Check article paths and relative links after edits. Regenerate the index and verify search, heading links and screenshots when the [execution profile](../engineering/agent-execution-profiles.md) permits; otherwise record deferred publication checks without claiming in-app acceptance. See [Docs renderer](../engineering/docs-markdown-renderer.md).

## Information architecture

The root README is a short product and onboarding entry point, not the command catalogue. Retain useful project identity, technology badges and live deployment status near its title; root `AGENTS.md` contains mandatory workflow, protections and links, not duplicate specialist standards. Root `RELEASE_NOTES.md` is the single current source handoff. All detailed instructions intended for the in-app reader belong under `docs/`.

- `getting-started/` separates learner onboarding from local development prerequisites.
- Each major Docs domain has a `README.md` entry guide. Keep links focused; the generated catalogue and search cover additional articles automatically.
- [Development commands](../build-deployment/commands.md) is the one grouped reference for all declared `Makefile.toml` tasks. Update descriptions and grouping when tasks change. Specialist guides explain prerequisites and risk; do not copy the whole task list into root README.
- [Crate responsibility register](../architecture/crate-responsibilities.md) owns all crate placement contracts; feature and dependency edges must match current manifests.
- Keep links and assets inside the published docs root. The renderer rejects traversal beyond `docs/`, so link to the detailed published policy instead of root `AGENTS.md`, root README or release notes. Refer to repository-only paths as code text. Preserve article paths where possible because routes and saved links use them.
- Prefer a meaningful first H1 and unique stable headings; use relative Markdown links rather than hardcoded hash routes. Avoid raw HTML and unsupported link forms.
- Keep `current.md` to a concise operational snapshot: active priorities, outstanding work, blockers and acceptance gates. Do not append checkpoint histories. Separate current work from completed checkpoint descriptions. Reconcile older unresolved work against owning specifications before removing it; do not discard an approved requirement or known failure during editorial cleanup.

The [Docs renderer](../engineering/docs-markdown-renderer.md) describes the catalogue, topic grouping, lazy search and direct article loading. When tooling is available regenerate and validate both assets, then check the in-app entry cards, topic navigation, direct article links and search under both `/` and `/zipeek/`.

Keep `docs/todo/` as a bounded active implementation queue (exactly ten active work packages, excluding README). Each task names source entry points, dependencies, implementation requirements and acceptance criteria. Delete completed task files after acceptance, record the result in the handoff, and replenish with the next unused ID from approved outstanding work. Keep partial tasks and update their remaining requirements. Disclose a genuine queue shortfall rather than invent work; do not accumulate historical checkpoints. Link the queue from current state rather than copying its details.
