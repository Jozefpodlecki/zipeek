# R738 WIP: E2E reconciliation

Archive: `zipeek-R738-WIP-e2e-reconciliation-20261202-205738.zip`

Baseline: R737 data compiler; incoming Codex snapshot `zipeek-source-0.1.0-20261202-205402.zip`.

Imported the Codex E2E scenario runner, narrative and vocabulary fixtures, practice setup module split, scenario coverage, and supporting optional native inference feature gates. Retained R737 Browse page objects, assertions, filter selectors and route tests because the incoming snapshot targets the older Browse implementation. Integrated browser CI and E2E tasks without dropping Hanzi preparation. Existing pinned dependency versions and root lockfile unchanged. No lexical data, compiler, schema, Hanzi source or Browse application changes. Other incoming differences are not included because they are outside the requested E2E reconciliation scope and include reversions of approved changes.

Validation: archive CRC, selected baseline preservation, manifest syntax and E2E module layout checked. Rust toolchain, Cargo dependency resolution, formatting, Clippy and Chrome execution unavailable; the incoming tests and feature gates require local verification. No database regeneration is required for this reconciliation itself.

```powershell
cargo fmt --all
cargo check --locked -p zipeek-e2e --all-targets
cargo tree --locked -p zipeek-e2e -e normal
cargo test --locked -p zipeek-e2e --lib
cargo make e2e-browser
cargo make e2e-native-contracts
cargo test --locked -p zipeek-data-protocol -p zipeek-data-compiler
```

Next: complete the outstanding R737 compiler checks and begin manual lexical curation in a subsequent checkpoint. Prior acceptance gates and licensing blockers remain open.
