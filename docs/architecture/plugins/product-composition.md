# Product composition and omission

The executable, not the shared shell, selects the product. `zipeek-web/src/main.rs` passes `product::MANDARIN` to the sole startup entry point `run`. The Mandarin module supplies immutable plugin declarations, default drawer ordering, lexical Browse settings/preview and sentence-assessment registrations through the existing AI capability feature. The WASM `zipeek-plugin-web` `product-composition` capability exposes the typed `ProductComposition` contract and constructs the validated frontend registry from the host's reserved paths. The host initializes its composition exactly once before mounting providers. A failed registration is a startup error, not a partially registered product. No concrete plugin is referenced by the shared library source.

## Current builds

The default `hanzi-studio` Cargo feature enables the optional `zipeek-plugin-hanzi` dependency, Studio registration and its drawer position. The normal build retains both modes, aliases and Spotlight writing action. With default features disabled, the executable's plugin list is empty; the Studio route, drawer destination, Spotlight action and both Hanzi exercise renderers are not registered. An old saved preference does not make a missing plugin available. Generic route resolution returns not-found for absent contributions. The compiled package still targets Mandarin and includes existing Han-specific shared writing, dictionary, configuration and Practice code. This is a concrete Hanzi plugin-omission build configuration, not a language-neutral product or a claim that all Han code is removed.

Check the selected binary and normal dependency graph from the repository root:

```powershell
cargo tree -p zipeek-web --target wasm32-unknown-unknown --no-default-features -e normal
cargo check -p zipeek-web --target wasm32-unknown-unknown --bin zipeek-web
cargo check -p zipeek-web --target wasm32-unknown-unknown --bin zipeek-web --no-default-features
```

The omitted graph must not include `zipeek-plugin-hanzi`. These commands are acceptance gates, not recorded successes. The existing product stylesheet still imports the Studio stylesheet and scans its sources in both configurations; bundle-specific CSS elimination and separate language product build/package targets are not implemented. Studio and shared writing CSS implementations live with their owning crates.

## Capability boundaries

Compiled and registered plugin identity determines whether a route, drawer entry or lexical action exists. Route requirements determine whether the host mounts the existing Word Sets provider; the global dictionary boundary ensures a ready dictionary before operational feature rendering. Missing stroke references and AI model configuration are handled by the existing feature workflows. Studio now checks actual lexical entries and selected handwriting reference rows through Services before mounting the writing or recognition panel. Guided writing requires both; offline recognition requires handwriting references, while AI recognition remains available without those references if configured. A failed coverage query shows a retryable diagnostic, not an empty-data result. Coverage is refreshed for a changed dictionary identity or retry; individual character references still require validation. Executable exercise registration (P17) is implemented in source. Generalized contribution-level availability, complete database-driven runtime admission (P18) and resume validation (P19) remain outstanding. Neither a Cargo flag nor drawer visibility is an authorization or exercise-admission mechanism.

P11 and P13 Rust composition/route/link changes are source WIP, P12 is partial, and P14 acceptance is outstanding. Use [registration](registration.md), [navigation](navigation.md) and the [roadmap](../../project-management/linguistic-architecture-roadmap.md) for the owning contracts. No dictionary schema or personal storage version change is required by this composition change.
