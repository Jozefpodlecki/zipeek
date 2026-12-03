## Typed transport follow-up
The internal speech transport now returns a typed `web_sys::Response` for both the browser HTTP request and the Tauri IPC response adapter. Speech consumers use typed `Response::text`, `Response::blob`, and `Response::array_buffer` instead of reflective property/method dispatch. Fetching local object URLs uses typed `Window::fetch_with_str`. Dynamic JavaScript invocation remains where the Tauri bridge, high-resolution clock, and custom AudioWorklet boundary need it. The change addresses four user-reported compiler errors but requires a fresh wasm32 build and live speech-path verification before acceptance.

# Browser speech integration
The `zipeek-browser::local_speech` API is the browser speech boundary used by Yew. Local speech remains opt-in, limited to trusted origins, and uses the existing local HTTP endpoint or Tauri IPC bridge. No personal recording data is sent to another origin by this refactor.

## Typed state and ownership

`LocalState` tracks an opaque `SpeechGeneration`, an `OperationKind`, an abort controller, and separate playback and capture state. The generation token prevents stale asynchronous responses from operating on the current session. Cancellation invalidates the generation, aborts requests, pauses playback, stops microphone tracks and releases temporary URLs and audio contexts.

`media::ObjectUrl` owns a generated object URL until transferred into state or the prepared-audio handle. Dropping an uncommitted URL revokes it. `media::AudioDecoder` wraps a typed `AudioContext`; explicit close awaits the browser promise and its drop fallback initiates closure if an async operation is dropped. Audio clips are validated before encoding as mono PCM16.

`SpeechError` names common browser failure categories (permission, device, unsupported API, recording, decoding, playback, transport, invalid audio and cancellation). Public Yew callers keep their existing `Result<_, JsValue>` surface and receive user-readable errors through the browser boundary; an API-breaking change to expose typed errors outside `zipeek-browser` requires separate review.

## Browser API policy

Use typed pinned `web-sys` APIs for `Blob`, `MediaRecorder`, `AudioContext`, `AudioBuffer`, microphone streams, `RequestInit`, `Response`, `WebSocket`, playback elements, `Url` and abort signals. Keep reflective JavaScript interop confined to the Tauri-injected command bridge and dynamically registered `AudioWorkletNode`/port lifecycle, where the custom processor boundary benefits from explicit isolation. Do not add generic constructor reflection for an API that has enabled `web-sys` bindings.

## Acceptance pending

This is a source-level WIP and is not accepted until the WASM target builds and browser behavior is exercised. Run `cargo fmt --all -- --check`, `cargo test -p zipeek-browser`, `cargo check -p zipeek-browser --target wasm32-unknown-unknown`, and `cargo clippy -p zipeek-browser --all-targets --target wasm32-unknown-unknown -- -D warnings`. Check both hosted and Tauri speech paths, mic permission rejection, unavailable device, rapid capture cancel/restart, TTS replay and stale response, waveform progress, WAV export, live WebSocket streaming and worklet teardown, navigating away during capture, and audio URL/resource disposal. None of these runtime checks ran in the package environment.

## Live STT binary Postcard frames
The approved live speech WebSocket endpoint `/v1/stt/live` now exchanges Postcard binary frames. `zipeek-tts-stt-client::live_protocol` owns the shared `LiveClientFrame` and `LiveServerFrame` enum schema used by the native speech service and the WASM browser. Client `Start`, `Audio`, and `Finish` frames and server `Connected`, `Ready`, `Partial`, `Final`, and `Error` frames are typed and encoded with `postcard::to_allocvec`, decoded with `postcard::from_bytes`. Audio payloads remain PCM16 byte vectors, not base64 or JSON. The browser's packetizer continues to produce bounded 16 kHz PCM samples, and the server retains packet, session-duration, origin, and concurrency validation.

Do not combine old one-byte tagged frames with the new Postcard frames. The browser frontend and speech sidecar must be rebuilt together. HTTP `/v1/tts`, `/v1/stt`, `/health`, and `/v1/capabilities` remain unchanged. Full native/WASM builds, Chrome/WebView permission and capture tests, long audio/timeout/cancellation verification, and live model acceptance are outstanding.


## Recorded audio precedence

`SpeechService` first attempts the optional local static recording archive for Mandarin pronunciation, then retains its existing trusted local synthesis and browser synthesis fallback. The dictionary Listen controls pass the canonical Pinyin where available; the Pinyin course examples and Tone Detective pass their authored reading. `zipeek-browser::recorded_audio` owns the media element, cancellation and object-URL lifetime. Index and full-archive fetches are shared within the application speech service and failed fetches retry after a cooldown. Silent E2E speech mode continues to record the same events without contacting audio assets. See [recorded audio assets](web-assets.md#recorded-mandarin-audio) for the acquisition and playback format. The recorded-audio implementation is a WIP source candidate until native and browser checks pass.
