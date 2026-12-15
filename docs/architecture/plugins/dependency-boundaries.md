# Plugin dependency boundaries

A plugin must never import, call or require another plugin. Shared crates cannot import concrete plugins. Product composition selects and registers independent implementations. No dependency graph, inter-plugin service locator or topological initialization is needed. When two plugins need the same functionality, move it to a shared domain crate or use an existing approved service contract. Functional capabilities describe actual data, services or execution support, not another plugin's presence.

`zipeek-plugin-core` owns portable registration and the single-owner exercise availability gate. It has no frontend or database dependency. `zipeek-plugin-web` provides typed route, drawer and workspace contributions and validates registration without importing the shell. It exposes the same portable registry for exercise availability. The planned `zipeek-plugin-hanzi` owns Han-specific features, not the generic handwriting engine. Product registration, implementation admission and drawer visibility are separate concerns. See [exercise catalogue](../../dictionary-data/schema/exercise-catalogue.md).

Acceptance requires checking direct and transitive workspace dependency edges and a product build that omits the Hanzi plugin without editing the shared shell. The concrete plugin extraction and build checks remain pending.
