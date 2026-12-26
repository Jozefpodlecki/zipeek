# Crate responsibility register

Canonical placement and dependency contract for the workspace members. Read with [architecture overview](architecture.md), [UI architecture](ui-architecture.md) and [coding standards](../engineering/coding-standards/README.md). The root manifest determines membership; the dependency and feature sections below are a manifest snapshot of this WIP, not a Cargo-resolved feature closure or proof that every combination builds.

## Cross-crate rules

See [Cross-crate placement and shared feature contracts](crates/shared-contracts.md#cross-crate-rules).

## Contextual visual stimulus ownership (R818 WIP)

See [Cross-crate placement and shared feature contracts](crates/shared-contracts.md#contextual-visual-stimulus-ownership--r818-wip).

## Approved future AI Tutor placement

See [Cross-crate placement and shared feature contracts](crates/shared-contracts.md#approved-future-ai-tutor-placement).

## Declarative presentation ownership

See [Cross-crate placement and shared feature contracts](crates/shared-contracts.md#declarative-presentation-ownership).

## Practice Material ownership

See [Cross-crate placement and shared feature contracts](crates/shared-contracts.md#practice-material-ownership).

## `zipeek-ai-client` — Provider transport

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-ai-client---provider-transport).

## `zipeek-ai-core` — Provider-neutral AI contracts

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-ai-core---provider-neutral-ai-contracts).

## `zipeek-ai-protocol` — Authored AI wire and semantic contracts

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-ai-protocol---authored-ai-wire-and-semantic-contracts).

## `zipeek-ai-server` — Local AI inference runtime

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-ai-server---local-ai-inference-runtime).

## `zipeek-ai-tools` — Application tool execution

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-ai-tools---application-tool-execution).

## `zipeek-image-server` — Local image inference service

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-image-server---local-image-inference-service).

## `zipeek-tts-stt` — Native speech inference runtime

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-tts-stt---native-speech-inference-runtime).

## `zipeek-tts-stt-client` — Speech service wire client

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-tts-stt-client---speech-service-wire-client).

## `zipeek-local-tls` — Verified service TLS and identity

See [AI, speech and image service crates](crates/ai-and-media.md#zipeek-local-tls---verified-service-tls-and-identity).

## `zipeek-assets` — Source asset preparation

See [Lexical data and database crates](crates/data.md#zipeek-assets---source-asset-preparation).

## `zipeek-data-compiler` — Lexical compilation and enrichment

See [Lexical data and database crates](crates/data.md#zipeek-data-compiler---lexical-compilation-and-enrichment).

## `zipeek-data-protocol` — Canonical lexical interchange

See [Lexical data and database crates](crates/data.md#zipeek-data-protocol---canonical-lexical-interchange).

## `zipeek-db` — Database and persistence contracts

See [Lexical data and database crates](crates/data.md#zipeek-db---database-and-persistence-contracts).

## `zipeek-db-gen` — Read-only dictionary artifact generation

See [Lexical data and database crates](crates/data.md#zipeek-db-gen---read-only-dictionary-artifact-generation).

## `zipeek-geo-assets` — Geographical artifact preparation

See [Lexical data and database crates](crates/data.md#zipeek-geo-assets---geographical-artifact-preparation).

## `zipeek-lexical-sources` — Read-only external lexical evidence

See [Lexical data and database crates](crates/data.md#zipeek-lexical-sources---read-only-external-lexical-evidence).

## `zipeek-application` — Portable application use cases

See [Learning and portable application crates](crates/learning.md#zipeek-application---portable-application-use-cases).

## `zipeek-core` — Foundational domain vocabulary

See [Learning and portable application crates](crates/learning.md#zipeek-core---foundational-domain-vocabulary).

## `zipeek-exercises` — Exercise domain and planning

See [Learning and portable application crates](crates/learning.md#zipeek-exercises---exercise-domain-and-planning).

## `zipeek-games` — Reusable game features

See [Learning and portable application crates](crates/learning.md#zipeek-games---reusable-game-features).

## `zipeek-handwriting` — Portable handwriting engine

See [Learning and portable application crates](crates/learning.md#zipeek-handwriting---portable-handwriting-engine).

## `zipeek-hanzi-writing` — Han-specific handwriting and activity

See [Learning and portable application crates](crates/learning.md#zipeek-hanzi-writing---han-specific-handwriting-and-activity).

## `zipeek-pedagogy` — Learning and recognition domain

See [Learning and portable application crates](crates/learning.md#zipeek-pedagogy---learning-and-recognition-domain).

## `zipeek-pedagogy-worker` — Independent recognition worker entry point

See [Learning and portable application crates](crates/learning.md#zipeek-pedagogy-worker---independent-recognition-worker-entry-point).

## `zipeek-simulator` — Portable simulation engine

See [Learning and portable application crates](crates/learning.md#zipeek-simulator---portable-simulation-engine).

## `zipeek-app` — Tauri entry point

See [Platform and runtime adapter crates](crates/platform.md#zipeek-app---tauri-entry-point).

## `zipeek-browser` — Browser platform capabilities

See [Platform and runtime adapter crates](crates/platform.md#zipeek-browser---browser-platform-capabilities).

## `zipeek-logging` — Executable tracing infrastructure

See [Platform and runtime adapter crates](crates/platform.md#zipeek-logging---executable-tracing-infrastructure).

## `zipeek-audio` — Native audio output

The desktop and Android Tauri hosts own a lazily initialized service and dispatches playback commands off its async event loop. Browser adapter routing is not yet connected.

Owns the Rodio output stream, decoding and playback worker. Native-only dependencies; no Tauri, speech generation or browser dependencies. See [platform crates](crates/platform.md).

## `zipeek-native` — Non-Tauri native infrastructure

See [Platform and runtime adapter crates](crates/platform.md#zipeek-native---non-tauri-native-infrastructure).

## `zipeek-services` — Runtime-dependent service adapters

See [Platform and runtime adapter crates](crates/platform.md#zipeek-services---runtime-dependent-service-adapters).

## `zipeek-static-server` — Static application hosting

See [Platform and runtime adapter crates](crates/platform.md#zipeek-static-server---static-application-hosting).

## `zipeek-plugin-core` — Portable plugin registration and exercise gate

See [UI, theme and plugin crates](crates/presentation.md#zipeek-plugin-core---portable-plugin-registration-and-exercise-gate).

## `zipeek-plugin-web` — Typed frontend plugin contributions

See [UI, theme and plugin crates](crates/presentation.md#zipeek-plugin-web---typed-frontend-plugin-contributions).

## `zipeek-plugin-hanzi` — Hanzi feature plugin

See [UI, theme and plugin crates](crates/presentation.md#zipeek-plugin-hanzi---hanzi-feature-plugin).

## `zipeek-hanzi-writing-web` — Reusable Han writing frontend

See [UI, theme and plugin crates](crates/presentation.md#zipeek-hanzi-writing-web---reusable-han-writing-frontend).

## `zipeek-themes` — Presentation theme contract

See [UI, theme and plugin crates](crates/presentation.md#zipeek-themes---presentation-theme-contract).

## `zipeek-ui` — Shared presentation design system

See [UI, theme and plugin crates](crates/presentation.md#zipeek-ui---shared-presentation-design-system).

## `zipeek-web` — Yew application composition

See [UI, theme and plugin crates](crates/presentation.md#zipeek-web---yew-application-composition).

## `zipeek-cli` — Developer and release tooling

See [Developer, documentation and testing crates](crates/tooling.md#zipeek-cli---developer-and-release-tooling).

## `zipeek-docs` — Documentation parsing and search

See [Developer, documentation and testing crates](crates/tooling.md#zipeek-docs---documentation-parsing-and-search).

## `zipeek-e2e` — End-to-end acceptance harness

See [Developer, documentation and testing crates](crates/tooling.md#zipeek-e2e---end-to-end-acceptance-harness).
