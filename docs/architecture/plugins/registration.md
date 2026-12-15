# Plugin registration and frontend contributions

`zipeek-plugin-core` owns `PluginDescriptor` and `PluginRegistry`. Descriptors carry a stable lowercase hyphen-separated code and nonempty display name; `core` is reserved for shared application identities. Registration rejects invalid and duplicate codes. The dictionary exercise catalogue compares its persisted owner code against this same registry. There are no inter-plugin dependencies.

`zipeek-plugin-web` owns the Yew contribution contract and `WebPluginRegistry`. The product composition root supplies the compiled `WebPlugin` values and the shared host's reserved route paths. The registry validates all contributions before committing the portable descriptor and the frontend contribution set. Failed registration leaves both unchanged. Do not maintain a separate mutable registry for exercise availability; use the frontend registry's read-only portable registry.

| Contribution | Contract |
| --- | --- |
| Route | Plugin-local code, canonical absolute path, optional exact aliases, title, typed renderer `fn() -> Html`, workspace layout |
| Navigation | Plugin-local code, label, icon, local destination route code, additional active routes, default visibility |
| Workspace | Standard or compact content padding; host remains responsible for layout and responsive behavior |

Route and drawer codes are local to a plugin. The drawer preference identity is `plugin-code.destination-code`, for example `hanzi.studio`. A route is resolved by its exact canonical path or alias, or by the plugin code and local route code. All paths are slash-separated lowercase hyphen-separated ASCII code segments; `/` is reserved for the host. Query and hash handling belong to the host router, not the registry. No parameterized plugin paths or wildcard route patterns are introduced. The existing Studio `word_id` query remains a host/router concern.

The host supplies reserved exact paths and subtrees for core routes, including parameterized route namespaces. Subtree matching respects path-segment boundaries. The registry rejects conflicting canonical paths or aliases within or between plugins, duplicate local IDs, blank labels/titles, unknown local navigation targets, and overlapping active-route groups. It does not register partial contributions. Navigation enumeration retains product registration and declaration order; saved preference ordering and default positioning are host policies described in [registered drawer navigation](navigation.md).

Render functions construct component HTML; they do not execute hooks outside a component. Existing typed services and domain frontend components must be exposed through appropriate shared boundaries before extraction. No unrestricted application context, service locator or dependency on `zipeek-web` is introduced. P9 owns the remaining concrete service extraction. Exercise implementations will contribute to the existing typed execution registry in P17 rather than introduce another dispatcher.

The contracts, registry and P5/P6 navigation integration are source WIP. The transitional Mandarin product adapter registers Studio routes and its drawer contribution inside the existing host. The drawer and Profile consume this registry and the host supplies its reserved route inventory. P7/P8 must connect route renderers, deep links, titles and workspace padding. P10/P11 extract and register the independent Hanzi feature crate. P17–P19 align exercise execution and runtime admission. See [host inventory](host-inventory.md) and [implementation roadmap](../../project-management/linguistic-architecture-roadmap.md).
