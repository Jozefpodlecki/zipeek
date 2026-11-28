## Active: R706 eighth Yew component refactor (2026-11-28)

Ten additional Yew components updated for async result ownership, transient state reset and memoization. `hooks.rs` is moved to `hooks/mod.rs` with the same public interface; Toast Provider E0614 is corrected. Source-only WIP, awaiting Windows Rustfmt, Rust/WASM build, strict Clippy and browser verification. Remaining GGUF/realtime and earlier Yew acceptance is still open in TASKS.
