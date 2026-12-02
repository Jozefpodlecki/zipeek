# R725 WIP frontend ownership fixes

Source checkpoint: `zipeek-R725-WIP-frontend-ownership-fixes-20261202-105243.zip`.

Corrected three Yew children-property errors and two ambient vocabulary moved-value errors reported in the local build of the reconciled R725 tree. The supplied log confirms native desktop compilation, not frontend acceptance. No dependency or database changes.

Verification: source corrections and archive integrity only. WASM build and runtime checks pending locally. Run `cargo check --locked -p zipeek-web --target wasm32-unknown-unknown` before desktop launch. Remaining migration, updater and model-download acceptance is listed in [Tasks](tasks.md).
