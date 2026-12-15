# Registered drawer navigation

The shared drawer and Profile navigation preferences consume the same ordered list of core destinations and validated plugin contributions. Core identities use `core.<destination>`; registered plugin identities use `<plugin-code>.<destination-code>`. Neither display labels nor URL paths are preference identities.

The current Mandarin host adapter in `zipeek-web/src/app/product.rs` registers Hanzi Studio with writing and recognition routes, their existing aliases, a pen-tool drawer entry and compact workspace metadata. It supplies the product's default drawer order, preserving Studio between Browse and Sentences. This is a transitional registration inside the existing product host, not the extracted `zipeek-plugin-hanzi` crate. The shared drawer has no Studio-specific active-route branch or fixed Studio entry.

The registry validates route and navigation contributions before publication. The host supplies the core path reservations and enumerates registered navigation in declaration order. The renderer derives a plugin entry's href from its canonical route and active state from the current router location and all canonical/alias paths in its active-route group. Core destinations retain their existing typed active-route matching. P7 will replace the existing router's explicit Studio dispatch with the registered renderer; P8 will use registered workspace metadata. Unregistering the drawer contribution alone does not yet remove Studio routing or exercise execution.

## Personal preferences

`zipeek-application` owns the extensible string-backed `DrawerDestination` and visibility/order operations. The existing preferences document and storage key remain in use. Deserialize existing enum names and hidden URL paths into their corresponding namespaced IDs, including the previous Hanzi writing/recognition names; serialize canonical IDs on the next normal preference write. Unknown destination IDs remain valid personal preference values even when their plugin is absent. This normalization protects existing personal preferences, not historical dictionary formats.

Visibility is independent of registration: an absent destination never enters the drawer or Profile list; a registered destination uses its contributed default unless the user has explicitly shown or hidden it. Profile and Settings remain required core destinations. Saved ordering takes precedence, followed by product defaults and then remaining registered destinations. Moving two visible-in-settings entries swaps their positions while retaining saved identities for currently absent destinations; resetting order deliberately returns to product defaults. Hiding a drawer entry does not unregister its plugin or disable its exercises.

No new UI control or visual layout is introduced. Preserve the existing desktop/mobile drawer behavior, navigation diagnostics, labels, icon rendering and Profile preference notifications. Native/WASM and browser acceptance remain outstanding.

See [registration](registration.md), [dependency boundaries](dependency-boundaries.md) and [roadmap](../../project-management/linguistic-architecture-roadmap.md).
