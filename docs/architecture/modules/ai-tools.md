# AI tool execution

`zipeek-ai-tools` owns application-owned handler registration, supported argument-schema validation, dispatch and bounded multi-step execution. Its dependency direction is `ai-tools` to `ai-client` to `ai-protocol`; the client does not depend on the executor. Protocol owns serializable tool definitions, choices, calls, assistant/tool messages and sequence validation. Client owns HTTP/SSE transport and fragmented-call assembly. Server remains inference-only. Dictionary, grammar, compiler sources and personal evidence handlers belong to their application owners and are not registered automatically.

## Registry and execution

`ToolRegistry::register` accepts an explicit function definition and async handler. Names are unique and definitions have bounded size. `ToolExecutor::run` accepts a prepared client, conversation, registry, limits, cancellation registration, caller-provided deadline future and final-response validator. The deadline future uses the caller's native/browser timer; common code requires no Tokio runtime. A timeout or cancellation drops the active HTTP/handler future. Handlers should be read-only and cancellation-safe: dropping a future cannot undo an external side effect already committed.

Calls execute only after the complete turn, IDs, names, JSON arguments, requested tool choice and registered schema have been checked. All calls in a batch are validated before dispatch. Tool results return with the exact call ID. Duplicate IDs, repeated identical lookups, unregistered calls and invalid arguments stop execution. Defaults permit four tool rounds, twelve total calls, 32 KiB per result and 256 KiB for conversation/output accounting. Protocol also bounds definitions, per-turn calls and arguments. These are byte bounds, not estimates of model token usage.

The schema validator deliberately supports explicit JSON types (including nullable type arrays), properties, required fields, boolean additionalProperties, array items, enum, numeric bounds, string/array length bounds and descriptions. It rejects unsupported keywords instead of pretending to validate arbitrary JSON Schema. Definitions and nesting are bounded. The application-supplied final validator must enforce its actual exercise/editorial contract. Provider-enforced structured final generation, transient retries and capability-based workflow selection remain unfinished.

## Privacy and authority

The executor grants no filesystem, SQL, shell, network or personal-database access to the model. A handler exposes only the capabilities its owner supplies. It does not log prompts, results, credentials or model reasoning. Partial tool arguments never reach a handler. Results expose only the validated final value and invocation count.

Runtime evidence handlers must enforce recording consent and applicable external-transfer permission before returning personal summaries. Compiler registries must never include personal-learning handlers. No personal evidence, proficiency updates, Knowledge Points writes or tool-aware exercise integration has been activated by introducing this crate.

## Status and checks

Native tests exercise actual loopback HTTP calls, correlated multi-call results, a final SSE response, schema and size rejection, repeated-call prevention, cancellation and deadlines. These are deterministic fixtures, not real-model acceptance. Standalone WASM compilation requires Core's approved deterministic-only Rand feature configuration; the dependency version stays pinned.

The pinned mistralrs source exposes tool definitions, selection, assistant calls and tool-result messages. The local adapter and AI core have not yet been connected to them. Until that integration is complete, the local HTTP server explicitly returns an unsupported-capability response for tool requests rather than silently running ordinary text generation. Existing non-tool exercise paths remain available. Actual local/external model acceptance, application lookup tools and personalised exercise integration remain subsequent stages.
