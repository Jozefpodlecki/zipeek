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
- Split substantial multi-domain articles by ownership, not line count. Keep the original route as an entry or heading-level navigation when moving contracts; update relative paths and heading links using the actual renderer ID algorithm. Use the registry and test matrix as canonical inventories instead of copying counts.
- Prefer a meaningful first H1 and unique stable headings; use relative Markdown links rather than hardcoded hash routes. Avoid raw HTML and unsupported link forms.
- Keep `current.md` to a concise operational snapshot: active priorities, outstanding work, blockers and acceptance gates. Do not append checkpoint histories. Separate current work from completed checkpoint descriptions. Reconcile older unresolved work against owning specifications before removing it; do not discard an approved requirement or known failure during editorial cleanup.

The [Docs renderer](../engineering/docs-markdown-renderer.md) describes the catalogue, topic grouping, lazy search and direct article loading. When tooling is available regenerate and validate both assets, then check the in-app entry cards, topic navigation, direct article links and search under both `/` and `/zipeek/`.

Keep `docs/todo/` as a bounded active implementation queue (exactly ten active work packages, excluding README). Each task names source entry points, dependencies, implementation requirements and acceptance criteria. Delete completed task files after acceptance, record the result in the handoff, and replenish with the next unused ID from approved outstanding work. Keep partial tasks and update their remaining requirements. Disclose a genuine queue shortfall rather than invent work; do not accumulate historical checkpoints. Link the queue from current state rather than copying its details.

## Claim-level reconciliation and quality gate

Maintain an external audit register rather than publishing a frozen snapshot. For each article record its owner, source paths and symbols, claim or requirement, evidence type, discrepancy, resolution and outstanding checks. Classify each claim as approved requirement, statically supported implementation, runtime-verified behavior, historical context or unresolved. Path existence alone is not behavioral evidence. Trace producers, consumers, schemas, manifests and tests where applicable; test existence is not a passing test. Do not silently change approved requirements to match implementation drift.

Review each of the following dimensions independently. The 9.5/10 target means at least 95% of applicable, explicitly enumerated checks pass in each dimension, with no unresolved critical contradiction, broken ownership boundary or false acceptance claim. Record denominators, evidence and exclusions; do not assign a score when checks have not been enumerated and executed. Deferred checks remain outstanding rather than counted as passes.

| Dimension | Evidence required |
| --- | --- |
| Organisation | Domain indexes and clear canonical owners. |
| Modularity | Cohesive responsibilities, stable routes and no unnecessary duplicate articles. |
| Ownership | Crate, service, state and persistence boundaries match approved contracts. |
| Technical detail | Inputs, outputs, invariants, failures and lifecycle covered where applicable. |
| Source alignment | Claim-level source inspection and explicit implementation gaps. |
| Tasks | Dependencies, entry points, actionable requirements and acceptance scenarios. |
| Writing | Clear terminology, grammar and distinction between observations and requirements. |
| Consistency | No conflicting active contracts or duplicated authoritative inventories. |
| Navigation | Valid paths, heading links, generated catalogue and search. |
| Acceptance | Traceable executed evidence and explicit deferred runtime gates. |

A static review cannot establish runtime acceptance. Preserve the existing publication and build gates.
