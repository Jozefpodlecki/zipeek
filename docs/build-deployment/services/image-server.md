# Local image generation service

The native `zipeek-image-server` executable provides the loopback-only image service on port 1431. The SDXL inference backend must be configured with local model files to generate learner-facing illustrations. The placeholder backend is preview-only and is explicitly rejected by the native generation service. Image bytes and metadata persist in the configured image data directory; job status is process-local.

## Build and stage

```powershell
cargo make desktop-sidecars-rebuild
cargo make desktop-dev
```

This rebuilds and stages the debug image, AI and speech sidecars, then launches the Tauri app. `desktop-dev` on its own reuses previously staged binaries. For an installer use `cargo make desktop-sidecars-release` or `cargo make desktop-build`.

## API contract

- `GET /health` returns `status` and `backend`.
- `POST /v1/images` accepts `{ "prompt": "red apple on a table", "width": 512, "height": 512 }`. Valid inference dimensions are 256, 512 or 768 per axis. A valid submission returns HTTP 202 and an image job.
- `GET /v1/jobs/{uuid}` returns a job with `id`, `status`, optional `image_url` and optional `error`. Status values are `queued`, `running`, `completed` or `failed`.
- `GET /v1/images/{uuid}` serves the persisted image bytes and content type.
- An API error returns an HTTP error status and `{ "code": "queue_full", "error": "image job queue is full" }`. The `code` is a typed machine-readable category; the `error` field remains for browser clients and diagnostics.

The protocol definitions are owned by `zipeek-image-server/src/protocol.rs` and reused directly in the Tauri native image client through its existing dependency. The browser uses its own small serializable request type because it cannot depend on the CUDA-enabled server crate.

## Native boundaries

`zipeek-app/src/commands/image.rs` contains only Tauri command adapters. `zipeek-app/src/services/image/` owns health checks, backend selection, job submission, polling, stored-image-reference validation and typed `ImageError`. Shared low-level loopback HTTP is in `zipeek-app/src/services/native_http.rs`. The Tauri command returns the persistent image ID rather than image bytes. The browser reconstructs the restricted loopback image URL for rendering and persisted-session recovery. It must never construct a URL from an unvalidated identifier.

The native polling loop runs in `spawn_blocking`, with a bounded 2-second interval and approximately 180-second limit. This prevents UI-thread blocking but still occupies a worker; true nonblocking polling would require an approved runtime scheduling change. Do not hand-edit generated files or persist browser `blob:` URLs in saved exercises.

## Validation

```powershell
cargo fmt --all -- --check
cargo test --locked -p zipeek-image-server -p zipeek-app -p zipeek-web
cargo check --locked -p zipeek-web --target wasm32-unknown-unknown
cargo make desktop-sidecars-rebuild
```

Verify real SDXL output, the placeholder rejection, an unavailable backend, invalid dimensions, queue saturation, and that an image still loads after a desktop refresh. Browser clients must remain compatible with root and `/zipeek/` deployment paths. The above checks have not been executed for this WIP checkpoint.
