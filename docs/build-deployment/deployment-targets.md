# Deployment target selection and release acceptance

The following are source-supported build paths, not accepted releases. Use the [command reference](commands.md) for task syntax and [CI policy](ci.md) for workflow permissions and approved dictionary provenance.

| Target | Build owner | Deliverable | Acceptance status |
| --- | --- | --- | --- |
| Windows x64 MSVC | Tauri desktop | MSI and NSIS EXE | Native installation pending |
| Linux x64 GNU | Tauri desktop | deb and AppImage | WSL development launch only; packages pending |
| Android ARM64 | Windows-hosted Android CLI | APK and Android bundle | Actual APK acceptance pending |
| Standalone browser | Trunk | Static dist directory at root | Current runtime acceptance pending |
| GitHub Pages | Validation-gated Actions | Static dist at /zipeek/ | Hosted execution pending |

## Common release inputs

Use the locked Rust workspace and npm assets, matching wasm-bindgen CLI, generated Docs and pedagogy worker. Verify the approved dictionary manifest and redistribution rights before publishing. Do not distribute private source inputs, personal stores, local CA keys or signing credentials. Record the source commit, target, tool versions, dictionary manifest digest and output hashes in release evidence. Keep host packages separate from inference service candidates unless explicitly selecting the supported Windows with-services profile.

## Release gates and recovery

Before publication, verify the actual artifact on the target platform, not only its compilation. Exercise startup without a development server, dictionary search and FTS, personal progress persistence after restart, unavailable-service behaviour, Docs navigation/search and accessibility. Test upgrades on disposable data with a backup; never clear a real personal store to repair deployment. Record failures and withhold publication when required checks fail. Retain the previous approved artifact and its provenance; rollback must not silently downgrade or overwrite personal storage. No automated rollback guarantee is established by the current workflows.

## Platform runbooks

- [Windows desktop release](windows-desktop.md)
- [Linux desktop](linux-desktop.md)
- [Android native application](android-native-duckdb.md)
- [Browser and GitHub Pages](browser-deployment.md)
