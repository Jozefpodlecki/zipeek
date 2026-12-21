# Desktop app updates and model downloads

## Scope and implementation status

The user approved the updater dependency and download design on 2026-12-02, then approved runtime/UI implementation, the current model families, and update checks at startup plus a manual check. App updates replace installed application binaries; optional model downloads are an independent workflow. Source implementation is present. An actual signed installed-app upgrade and real model download/loading acceptance remain separate release gates.

`zipeek-app` owns native updates, transfers, selection and sidecar launch configuration. `zipeek-services::maintenance` owns typed IPC contracts and the desktop capability. `zipeek-web::components::desktop_maintenance` owns the provider, notice, Settings panel and reusable model cards. Browser mode shows none of the native update/model controls.

The desktop updater is pinned at `=2.14.1`. Model acquisition uses the already locked `reqwest =0.13.5`, workspace `sha2` and `fs2 =0.4.3` versions as direct dependencies; no existing package version was upgraded. The plugin is registered, while the WebView calls application-specific commands rather than receiving direct plugin installer permissions.

## App update workflow

After the application providers are ready, the maintenance provider checks once at startup when an endpoint and public key are configured. Settings > App updates also offers Check for updates. A newer version produces a dismissible shell widget with installed/available versions, a short summary and Download & install / Later actions. The widget opens update Settings. Later dismisses that version for the current app lifetime; a later version can appear again, and Settings retains access to the update.

Downloads require an explicit action in Settings. Show byte or indeterminate progress, signature verification and retryable errors. Verified installer bytes remain in native memory until installation or app exit; app downloads are not persisted or resumed across restarts. A second explicit Install & restart action begins installation. A failed installation retains verified bytes for Retry installation. Duplicate operations are rejected, and network failure is not presented as an up-to-date result.

Installation is allowed from Settings, after leaving the current activity. The frontend checks saved-practice readability, blocks invalid records and completed sessions still awaiting result saving, and preserves saved unfinished sessions. It keeps the installation screen mounted from command acknowledgement through the native terminal state and moves focus to its status panel. This is a settings-only installation flow, not an automatic interruption of active practice.

Native installation excludes other model/update operations with an OS file lock, claims shutdown ownership, blocks new owned-service starts, closes owned multiplayer resources, stops owned services and queues a personal DuckDB CHECKPOINT behind earlier requests. Cleanup, checkpoint or signature errors prevent installation. The ten-second service cleanup deadline returns a failure while a late worker retains the operation lock; starts remain blocked until that worker finishes. Checkpointing has a thirty-second deadline. External processes are never terminated. The platform installer runs only after these gates. Windows installer/relaunch and non-Windows restart behavior need installed-app acceptance.

`UpdateStatus` distinguishes unconfigured, idle, checking, current, available, downloading, verifying, ready, preparing, installing and failed states. Native state owns operations and verified bytes. The frontend rejects stale polls after actions, prevents overlapping client requests and retains action errors across successful polls.

## Release configuration

The default build contains an empty updater public key and endpoint list. It honestly displays Updates are not available for this build. No endpoint, signing key or publication is fabricated by this task.

Supply an owned HTTPS manifest endpoint and trusted signing public key through `plugins.updater.pubkey` and `plugins.updater.endpoints` in a Tauri release configuration overlay. Alternatively, compile with `ZIPEEK_UPDATER_PUBKEY` and `ZIPEEK_UPDATER_ENDPOINT`. These are compile-time values, not runtime environment overrides. Only the first configured endpoint is used. The WebView cannot provide installer/manifest URLs.

Enable `bundle.createUpdaterArtifacts` in the release overlay and build with the private signing key supplied through the Tauri signing environment. Keep the private key/password outside source, assets and archives. Publish signed platform artifacts and their matching Tauri manifest through the release workflow. Mandatory package signature verification remains enabled. This task does not upgrade the installed Tauri CLI or require a newer optional signed-version format.

A release overlay has this shape, with real values supplied by the release owner:

```json
{
  "bundle": { "createUpdaterArtifacts": true },
  "plugins": {
    "updater": {
      "pubkey": "PUBLIC_KEY_FROM_THE_RELEASE_OWNER",
      "endpoints": ["https://YOUR_RELEASE_HOST/latest.json"]
    }
  }
}
```

These documentation placeholders are not a working configuration. Endpoint/key provisioning and publication remain open release tasks.

## Model controls and current catalogue

Settings > Language AI contains Provider, Models and Diagnostics subtabs. Image Generation and Speech reuse the model download cards. The model controls show source, licence, size, hardware guidance, a theme-token transfer track, sampled transfer rate and estimated remaining time, and accessible icon actions for download, cancel, retry, resume and selecting a verified download. Browse local files explicitly selects an existing model. Selection is applied at the next service start; downloading does not change selection or restart a service.

The GGUF resolver is shared with the llama.cpp runtime. Resolution precedence is explicit selection, `ZIPEEK_AI_MODEL_PATH`, then an unambiguous GGUF in `models/ai` under the working or executable directory. The resolver validates the GGUF file header; managed selections additionally retain full pinned checksums at selection and startup. The overview does not rehash multi-gigabyte files on every poll. Selected model path and origin are distinct from the model path captured at managed-process launch. For external or recovered processes whose launch path is unknown, the UI does not infer it from the current selection. Reveal resolves the path natively rather than accepting arbitrary paths from the WebView. The progress indicator is shared with application updates and respects reduced motion.

The catalogue is compiled from `zipeek-native/src/downloads/catalog.json`:

| Service | Pack | Approximate download | Current use |
| --- | --- | --- | --- |
| Local AI | Qwen3.5 9B HauhauCS Q4_K_M GGUF | 5.24 GiB | Existing llama.cpp text inference |
| Images | SDXL Base 1.0, FP16 VAE fix and both CLIP tokenizers | 6.62 GiB | Existing CUDA backend and required layout |
| Text to speech | Qwen3 TTS CustomVoice 0.6B, including speech tokenizer | 2.33 GiB | Existing Qwen TTS worker |
| Recognition and Live STT | Qwen3 ASR 0.6B | 1.75 GiB | Both current endpoints share the ASR worker/model |

The shared recognition pack reflects current source. No separate model contract is invented for the experimental streaming-transducer modules. CPU/CUDA configuration remains existing service configuration; no new performance claims are made.

Each file uses an immutable full Hugging Face commit, expected length and SHA-256 hash. SDXL's combined identity hashes all constituent pinned records. Files retain the loader's required names, including TTS codec files and SDXL auxiliary sources. The source catalogue contains URLs/hashes, not weights or learner data. Upstream README/license notices are included in downloaded packs; SDXL includes LICENSE.md and auxiliary source notices.

Model metadata uses frozen revisions, published LFS SHA-256 metadata and hashes of small source/config/tokenizer files. The obsolete root pinning script has been removed. Updating revisions requires explicit source/licensing review; no replacement pinning command has been implemented. Installed-app users need neither Python nor the Hugging Face CLI.

## Storage, integrity and process selection

Models live under Tauri's per-user `app_local_data_dir()/models/<pack-id>/<revision>/`. Partials live under `model-downloads/<pack-id>/<revision>/`; selections live in `model-selections.json`. These are separate from personal learning records, dictionary assets and source.

One active process-local transfer and a native OS file lock exclude overlapping writers and other instances. File/directory checks reject symlinks, traversal, invalid destination names and non-regular assets. Disk capacity is checked with a reserve. Streaming bounds bytes by the manifest, validates supplied Content-Length and hashes completed files. I/O and hashing run on a blocking worker; HTTP uses the native async runtime with read/connect timeouts and cooperative cancellation.

Resume uses a strong ETag and an exact Content-Range matching the pinned length. Ignored Range causes a clean restart. Changed identity or malformed ranges fail without appending; Retry restarts after removal of the invalid resume marker. Interrupted/cancelled partials remain available. HTTPS and credential-free URLs are required; Hugging Face redirects are restricted to its HTTPS host/CDN suffixes. No authorization token is embedded or forwarded.

Every required file is verified before staged publication. Selection and service startup reverify managed hashes. File presence on a card is distinct from revalidation on selection. Repair of an invalid installation retains its prior directory as `<revision>-replaced` and restores it if publication fails; those bytes are never selected as a fallback. An existing prior repair directory causes a review error instead of deletion. There is no automatic model deletion/retention policy.

Selections use a synchronized temporary file and atomic rename. An invalid selection file produces an error rather than silently discarding choices. Recovery: stop Zipeek, retain or rename the damaged model-selections.json for inspection, then select again. Learning data and weights need no reset/regeneration. Use existing model opens a native picker and validates current loader requirements; external files are not copied or deleted.

The host uses `tauri-plugin-dialog` 2.9.0 through Rust `DialogExt` instead of depending directly on RFD. Preserve the XDG Desktop Portal backend on Linux. Register the plugin in the Tauri builder; the WebView continues to invoke the existing validated model-selection command, not the plugin's guest IPC. No new dialog or filesystem capability permissions are granted. The blocking picker runs on the existing blocking worker, not the main event loop. Cancellation leaves selection unchanged. File results must convert to a filesystem path before native model validation; image model selection still chooses a directory. Both local model selection and model reveal explicitly reject mobile targets. Android document import/export will require a separate content-URI-aware design; the plugin does not provide a mobile folder picker. This does not complete mobile host composition. The plugin requires Tauri 2.13 and Rust 1.94 or later; the host now declares Tauri 2.13.1, tauri-build 2.8.1 and serde_json 1.0.157. Cargo must reconcile those upgrades, the new plugin and its transitive desktop RFD and filesystem dependencies before locked builds.

Selections map to `ZIPEEK_AI_MODEL_PATH`, `ZIPEEK_IMAGE_MODEL_DIR`, `ZIPEEK_QWEN_TTS_MODEL` and `ZIPEEK_CANDLE_STT_MODEL` in owned child environments. A selected image pack selects SDXL. Without selection, existing development/environment/default discovery remains in effect. No process-global environment mutation is used. Confirmed Reset app clears native model-selection preferences while preserving downloaded weights and partial downloads. The reset holds the shared operation lock, and service launch configuration removes cleared paths instead of retaining stale cached selections.

## Privacy and remaining acceptance

Downloads disclose the requested model and connection metadata to Hugging Face/CDNs. They send no prompts, handwriting, audio, history or personal database content. Only public ungated packs are included. Gated/private authentication, credentials, automatic upgrades and retention/removal require separate designs.

Focused native tests cover catalogue/path validation, locking, selection persistence, publication, resume ranges/ETags, restarted/interrupted transfers, size/checksum rejection and cancellation. Update tests cover duplicate/unverified requests and shutdown ownership. IPC contract and reducer tests are separate from Chrome acceptance. The Chrome suite uses a mocked native bridge to exercise controls at root and Pages paths; it does not run an installer or download weights.

Before public release, verify a signed upgrade between two installed versions, bad signatures, actual owned-sidecar replacement, pending result saves and failure recovery. Separately download each actual pack, load it through its service, confirm inference and review license/hardware requirements. Desktop WebView, non-Windows installers and broader visual/audio/model-quality acceptance remain separate gates. Keep unresolved outcomes in [Current state](../../project-management/current.md).

## References

- [Tauri dialog API and platform support](https://v2.tauri.app/plugin/dialog/)
- [Tauri updater setup, signing and release manifests](https://v2.tauri.app/plugin/updater/)
- [Hugging Face pinned downloads](https://huggingface.co/docs/huggingface_hub/en/guides/download)
- [SDXL layout and auxiliary sources](../../build-deployment/services/sdxl-image-server.md)
- [Native ownership and shutdown](tauri-managed-services.md#desktop-shutdown-lifecycle)


## settings and diagnostics

The shared update status DTO carries optional native failure stage, failure kind, HTTP status and credential-free server origin. Known updater error variants are mapped at the native boundary; a generic ReleaseNotFound does not prove an unreachable server, HTTP error or malformed JSON. The page shows a themed status surface and copyable diagnostic details, without bypassing signature verification or changing install authorization. Speech and Language AI reuse the model cards and transfer-progress implementation.


R818 WIP: the download catalogue, transfer, installation/storage and coordinator live in `zipeek-native::downloads`. The host resolves the application data path, supplies the Tokio runtime handle, and retains command registration, dialogs and shell reveal. Native service-process lifecycle remains in `zipeek-app`.

## Native ownership

`zipeek-native::downloads` owns transfer and installation. `zipeek-native::services` owns native sidecar processes, registry, health checks and provider clients; `zipeek-app` supplies host paths, command permissions and shutdown composition. Blocking registry operations use the active Tokio runtime. See the [crate responsibility register](../crate-responsibilities.md).

## Repository speech checkpoints (R908 WIP)

The desktop model overview lists detected Qwen TTS 0.6B, TTS 1.7B and ASR 0.6B checkpoints separately from managed downloads. Discovery searches ancestors of the working directory and executable for the first models/speech directory, matching the speech runtime search order. Existing external-file validation checks required nonempty files; this is not checksum or inference validation. Selection persists the absolute external checkpoint path through the existing selection mechanism; it takes effect on the next service start. Managed download status remains separate. Automatic restart, rollback, loaded-model confirmation and a pinned 1.7B download manifest are outstanding.

### Applying speech checkpoints

Save the desired TTS/STT selections, then use **Apply & restart speech service**. The native command validates configured paths before stopping an owned service through the existing shutdown lifecycle, configures the new paths and starts the service. A stopped service can also be started this way. External or transitioning services are rejected. Success requires an owned healthy endpoint; this is not proof of loaded model identity or inference correctness. Active speech may be interrupted. Automatic rollback and cross-command restart fencing remain outstanding.
