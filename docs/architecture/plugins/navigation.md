# Registered drawer navigation

The shared drawer and Profile navigation preferences consume the same ordered list of core destinations and validated plugin contributions. Core identities use `core.<destination>`; registered plugin identities use `<plugin-code>.<destination-code>`. Neither display labels nor URL paths are preference identities.

The executable's Mandarin composition in `zipeek-web/src/product/mandarin.rs` supplies its compiled plugin list, default drawer order and presentation defaults to `run`. The default `hanzi-studio` Cargo feature selects `zipeek-plugin-hanzi::HANZI_PLUGIN`; disabling default features omits this dependency and registration. The shared host reserves core paths and initializes the immutable registry from the supplied product. Studio retains its pen-tool entry between Browse and Sentences when registered. Route and drawer declarations belong to the plugin, with no Studio-specific active-route branch in the shared drawer.

The registry validates route and navigation contributions before publication. The host supplies the core path reservations and enumerates registered navigation in declaration order. The renderer derives a plugin entry's href from its canonical route and active state from the canonical route identity resolved by the shared router, including registered aliases and all routes in its active-route group. Core destinations retain their existing typed active-route matching. The host resolves non-core paths against the same registry for rendering, titles and workspace metadata (P7/P8). A missing registered route renders not-found; hiding a drawer entry does not remove the route. Exercise execution remains a separate integration task.

## Feature navigation

Studio mode owns its canonical hash links and the `word_id` query key used to build and decode writing links. The existing Yew Router location parser validates the numeric WordId; canonical paths and aliases retain the same query contract. Recognition still links to the core Browse route. Dictionary Spotlight renders registered lexical-entry actions. Studio contributes its writing route, label, icon and `word_id` query parameter; the registry generates the canonical hash link. An omitted plugin supplies no action. Root/Pages base paths, browser history, query links and omitted-plugin behavior require runtime verification.

## Personal preferences

`zipeek-application` owns the extensible string-backed `DrawerDestination` and visibility/order operations. The existing preferences document and storage key remain in use. Serialize and deserialize the current transparent string identity directly. Historical enum names and URL strings are not mapped or migrated; they do not match current registered destinations. Unknown IDs are inert while absent, preserving current namespaced preferences for temporarily omitted plugins. Reset the drawer order or restore visibility through Profile if old development preferences are present. This deliberately follows the zero-backward-compatibility policy; the existing route aliases are separate navigation contributions, not storage compatibility.

Visibility is independent of registration: an absent destination never enters the drawer or Profile list; a registered destination uses its contributed default unless the user has explicitly shown or hidden it. Profile and Settings remain required core destinations. Saved ordering takes precedence, followed by product defaults and then remaining registered destinations. Moving two visible-in-settings entries swaps their positions while retaining saved identities for currently absent destinations; resetting order deliberately returns to product defaults. Hiding a drawer entry does not unregister its plugin or disable its exercises.

No new UI control or visual layout is introduced. Preserve the existing desktop/mobile drawer behavior, navigation diagnostics, labels, icon rendering and Profile preference notifications. Native/WASM and browser acceptance remain outstanding.

See [registration](registration.md), [dependency boundaries](dependency-boundaries.md) and [roadmap](../../project-management/linguistic-architecture-roadmap.md).
