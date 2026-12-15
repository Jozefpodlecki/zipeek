# Feature plugin policies

Approved 2026-12-15. These decisions govern the plugin and handwriting workstreams; they do not establish runtime acceptance.

## No inter-plugin dependencies

Plugins must never import, require or call another plugin directly or indirectly through shared crates. Shared crates must never import plugins. Product composition may register independent plugins. Extract genuinely shared functionality into domain crates or approved services rather than a plugin dependency or initialization graph. Exercise implementations have at most one owning plugin and require functional capabilities, not other plugins.

## Layered UI ownership

Generic presentation and interaction primitives belong in `zipeek-ui`. Reusable domain-aware components belong in shared domain frontend crates when concrete reuse justifies extraction. Complete pages, workflows, executable feature contributions and registration belong in their owning plugin. Shared components must not depend on plugin implementations or shell internals. Do not introduce speculative crates or abstractions.

See [owning architecture](../../architecture/plugins/README.md) and [implementation roadmap](../linguistic-architecture-roadmap.md).
