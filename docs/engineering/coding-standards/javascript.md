# JavaScript

Application behavior is Rust/Yew-first. Browser API adapters belong to `zipeek-browser`; shared JavaScript interoperability contracts are documented in [Rust/WASM interop](../../architecture/modules/rust-wasm-interop.md). Do not introduce a parallel JavaScript application state store.

- Keep substantial browser test scripts under `crates/zipeek-e2e/fixtures/browser_probes/`, grouped by domain. The Rust harness owns scenario intent, typed inputs, timeouts, assertions and cleanup. Supply values as arguments rather than interpolating arbitrary strings into scripts.
- Use explicit selectors and semantic test attributes; return bounded serializable observations. A probe should not bypass user-visible actions or silently change the production workflow. If synthetic browser input or fixture state is necessary, identify that limit in the acceptance evidence.
- Pair listeners, timers, media tracks, object URLs, workers and pending requests with ownership and disposal. Reject stale continuations; abort and actual remote cancellation are distinct. No unconditional global state introduced for convenience.
- Validate external and browser-storage data before passing it across the Rust boundary, handle rejected promises and unavailable browser APIs as typed failures, and avoid recording secrets or personal inputs in diagnostics.
- Keep generated DuckDB/vendor/runtime assets pinned and unmodified. Source-owned glue and generated artifacts have separate ownership. See [web assets](../../architecture/modules/web-assets.md).
- Validate syntax of changed source scripts as appropriate and execute the owning browser journey. A syntactically valid probe does not prove browser behavior.

Follow [Yew](yew.md) for state ownership and [testing](testing.md) for evidence contracts.
