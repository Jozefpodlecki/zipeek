# AI server backend migration

The user prioritized replacing the removed llama-cpp-2 backend with their mistralrs dependency after upgrading Rust to 1.100.1.

Implemented source: local_model module, async SDK streaming, local GGUF loading, structured JSON Schema constraints, reasoning controls, cooperative cancellation, output validation and downstream Tauri imports. Lockfile no longer contains llama-cpp-2. Native all-target compilation is running; tests and actual model acceptance are pending.

Next: finish native checks, run focused AI server/client tests, check Tauri consumers and package a verified source snapshot. Preserve the earlier E2E repair edits; browser verification remains unfinished. Existing R731 and other acceptance work stays in [Tasks](tasks.md).
