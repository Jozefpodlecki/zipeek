# Local troubleshooting

Use the [local development guide](local-development.md) for prerequisites and the [command reference](../build-deployment/commands.md) for actual task definitions. Start with the observed symptom and its owning layer rather than rebuilding every artifact.

| Symptom | Investigate first | Next check |
| --- | --- | --- |
| App shell loads but Browse is unavailable | [Browser database](../architecture/modules/browser-db.md) or [native dictionary](../architecture/modules/tauri-native-database.md) | Installed manifest, compatible artifact, load state and recovery action |
| Dictionary generated but unchanged in browser | [Regeneration](../dictionary-data/schema/regeneration.md) | Explicit installation, correct static root and base path; do not hand-edit DuckDB |
| Practice cannot start | [Session builder](../learning-practice/practice/practice-session-builder.md) | Selected material, compatible catalogue, service readiness, recoverable session |
| Resume or finalization fails | [Practice storage](../architecture/modules/practice-session-storage.md) | Current record, storage availability, revision and history commit/readback; do not clear valid data by default |
| Speech not available | [Browser speech](../architecture/modules/browser-speech.md) and [local speech service](../architecture/modules/tts-stt.md) | Selected provider, permission and actual model readiness; capture and synthesis are distinct |
| AI requests fail | [AI client](../architecture/modules/ai-client.md), [AI server](../architecture/modules/ai-server.md) | Endpoint/model, trust boundary, streaming/structured result, explicit retry |
| Geography or images fail | [Web assets](../architecture/modules/web-assets.md) | Installed generated assets, manifest/schema, appropriate provider and correct deployment base |
| Docs article missing or search stale | [Docs renderer](../engineering/docs-markdown-renderer.md) | Generated index and article installation, relative route and heading ID |
| Windows packaging/unpack failure | [Release naming](../build-deployment/release-naming.md) and [CI](../build-deployment/ci.md) | Native parser, exact archive root, platform dependencies, MSI verification output |

Before resetting anything, preserve private data and identify the failing store. Dictionary generation, personal backup, Practice discard and complete application reset have different consequences. See [personal storage](../dictionary-data/personal/personal-data-storage.md). Report exact task, platform/base path, relevant diagnostics, reproduction and observed outcome without private text or credentials. Do not report generated assets or authored tests as execution success.
