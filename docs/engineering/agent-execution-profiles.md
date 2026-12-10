# Agent execution profiles

This is the authoritative policy for selecting an execution profile when starting a Zipeek task or receiving a source handoff. It complements [agent workflow](agent-workflow.md), [testing and validation](../testing-quality/acceptance/testing.md) and [release naming](../build-deployment/release-naming.md). All profiles retain the same approval, data safety, deterministic behavior, dependency and crate ownership contracts.

## Select a profile at session start

Read root `AGENTS.md`, the current handoff (`RELEASE_NOTES.md`), [current state](../project-management/current.md) and relevant specifications. Identify the actual workspace or archive, available filesystem access, permitted actions and the user's current scope. Inspect the configured toolchain and available executables without running a build merely to establish availability. Check for Cargo, rustc, Rustfmt, cargo-make, target support, browser tooling and platform prerequisites as relevant. A missing executable, unavailable target, permission restriction or prohibited command is a limitation, not a successful check. Do not install or upgrade tooling or dependencies without applicable approval.

Select the profile below based on actual capabilities and task scope, not solely on the product name. State the profile briefly in the handoff. Reassess it if the environment or approved scope changes. A new session must make its own assessment; conversation memory is not a prerequisite.

| Activity | Limited-toolchain source session (typical ChatGPT chat) | Toolchain-enabled development session (typical Codex) | Read-only audit |
| --- | --- | --- | --- |
| Source and documentation inspection | Expected | Expected | Expected |
| Approved code and documentation changes | Yes | Yes | No |
| Architecture and crate refactoring | Yes | Yes | Recommendations only |
| Approved manifest and lockfile changes | Static edits; resolution deferred if unavailable | Resolve and check | No |
| New tests | Not required for the default source-only refactor; follow explicit scope | Author where applicable under testing policy | No |
| Cargo, rustc, Rustfmt, Clippy, cargo-make | Not run when unavailable or excluded by scope | Run applicable checks | Only non-mutating checks within approved scope |
| Native and WASM builds, tests and Chrome E2E | Defer unavailable/excluded checks | Perform applicable gates | No by default |
| Docs generation and validation | Static source/link review; generation deferred if unavailable | Regenerate and validate when affected | Inspect only |
| Full source ZIP | Default repository-change handoff | Follow requested delivery and handoff contract | No |
| Acceptance claim | Only for actual executed evidence; normally WIP | Only after applicable gates pass | No implementation acceptance |

## Limited-toolchain source session

The intended ChatGPT archive workflow is substantive source refactoring, architecture improvements, documentation maintenance, review of supplied compiler diagnostics and complete source packaging. When Cargo, rustc, Rustfmt or cargo-make are unavailable, or the user explicitly excludes execution, do not run those commands, claim their results or interrupt every approved batch to request local compilation. Continue approved source work to a coherent checkpoint. Do not substitute speculative build success for evidence, or use missing tools as a reason to deliver only a roadmap when feasible source edits were requested.

Inspect actual implementations and consumers, preserve approved behavior, keep module ownership and feature boundaries coherent, and inspect affected imports, manifests and serialized contracts. Existing tests may be relocated or adapted when necessary; preserve their coverage. For the default source-only refactoring scope, no new tests or build/runtime checks are required unless explicitly requested and feasible. Static source review and archive validation remain appropriate. Do not introduce changes solely to meet a release file-count quota.

Use a real timestamp and the current numbered WIP convention. Include all source files and the canonical root handoff, maintain published Docs links, preserve generated-asset exclusions and check archive integrity, paths and inventory. Do not claim native unpack acceptance without running it. If source edits or packaging are impossible, report the specific blocker and actual partial work rather than inventing a deliverable.

## Toolchain-enabled development session

The intended Codex workflow is implementation plus execution-based verification. Within the approved scope, use the configured Rust toolchain, run applicable formatting, native/WASM compilation, dependency resolution, tests, Clippy, cargo-make tasks, Docs generation and browser acceptance. See the [command reference](../build-deployment/commands.md) and [testing contract](../testing-quality/acceptance/testing.md) rather than duplicating commands here. Add or update appropriate tests in their owning crates; the prohibition on frontend unit tests in `zipeek-web` remains in force.

Temporary no-build/no-new-tests exclusions from a previous limited-toolchain session do not automatically apply. Do not seek additional approval merely to perform routine non-destructive verification already within approved development scope. A Codex session is not exempt from sandbox restrictions, platform prerequisites, destructive-operation approval, dependency pins, data safety or other project policy. If a check cannot run, record the precise blocker and remaining gate. Do not claim full acceptance based on a partial platform or feature configuration.

## Read-only audit

Inspect the supplied source and relevant documentation, identify ownership violations and recommend concrete changes. Do not edit source, manifests, task state or decisions or produce a modified project archive without implementation approval. Execute only permitted non-mutating checks when relevant to the audit; distinguish findings from measured evidence.

## Agent-to-agent handoff

The single root `RELEASE_NOTES.md` is the current handoff, not a historical release ledger. For each source checkpoint record:

- Actual execution profile, scope, baseline and archive identity.
- Implemented changes, affected crates, internal dependency/feature/lockfile changes and intentional behavior or data-contract decisions.
- Checks actually executed and their results, separating static checks, supplied logs and execution evidence.
- Deferred checks, their reasons, relevant commands or links to the owning verification contract, known failures and next actions.
- Outstanding acceptance inherited from the baseline; do not erase unverified work merely because the newest change is documentation-only.

A receiving toolchain-enabled agent should inspect the handoff and affected source, reconcile approved lockfile changes with Cargo, then perform the relevant outstanding gates before declaring acceptance. A receiving limited-toolchain agent may continue approved source refactoring and package a new WIP without implying that prior gates passed. Preserve unresolved failures and the latest source baseline. Full acceptance remains governed by the testing and release contracts; the profile changes how work is performed, not what counts as evidence.
