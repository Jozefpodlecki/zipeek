## Typed transport follow-up

`zipeek-browser` shares one scoped `ObjectUrl` resource implementation between ordinary audio playback, local speech playback, browser microphone recorder playback, live worklet startup and pedagogy worker startup. Owned playback URLs are released after the audio element is detached. The microphone recorder retains the scoped URL until discard/disposal (or owner drop). The native browser microphone recorder and local/live speech capture now share the same track-stop implementation in `microphone::tracks`. Pending matching-audio URLs still use explicit transfer/disposal; full microphone state consolidation and runtime acceptance remain open.
The internal speech transport now returns a typed `web_sys::Response` for both the browser HTTP request and the Tauri IPC response adapter. Speech consumers use typed `Response::text`, `Response::blob`, and `Response::array_buffer` instead of reflective property/method dispatch. Fetching local object URLs uses typed `Window::fetch_with_str`. Dynamic JavaScript invocation remains where the Tauri bridge, high-resolution clock, and custom AudioWorklet boundary need it. The change addresses four user-reported compiler errors but requires a fresh wasm32 build and live speech-path verification before acceptance.

# Browser speech integration
The `zipeek-browser::local_speech` API is the browser speech boundary used by Yew. Local speech is limited to trusted origins and uses the existing local HTTP endpoint or Tauri IPC bridge. Independent typed TTS and STT preferences are persisted in the consolidated application preferences; neither is a runtime enable flag. Both default to Browser. Automatic provider fallback never changes either saved preference. No personal recording data is sent to another origin by this refactor.

## Typed state and ownership

`LocalState` tracks an opaque `SpeechGeneration`, an `OperationKind`, an abort controller, and separate playback and capture state. The generation token prevents stale asynchronous responses from operating on the current session. Cancellation invalidates the generation, aborts requests, pauses playback, stops microphone tracks and releases temporary URLs and audio contexts.

`ObjectUrl` owns a generated object URL until transferred into state or the prepared-audio handle. Dropping an uncommitted URL revokes it. `audio::AudioDecoder` wraps a typed `AudioContext`; explicit close awaits the browser promise and its drop fallback initiates closure if an async operation is dropped. Audio clips are validated before encoding as mono PCM16.

`SpeechError` names common browser failure categories (permission, device, unsupported API, recording, decoding, playback, transport, invalid audio and cancellation). Public Yew callers keep their existing `Result<_, JsValue>` surface and receive user-readable errors through the browser boundary; an API-breaking change to expose typed errors outside `zipeek-browser` requires separate review.

The local speech lifecycle module now scopes operation generations, playback listeners and MediaRecorder callbacks with drop guards. Dropping an active operation invalidates it and releases acquired resources; stale guards cannot cancel a newer generation. Recorder listener teardown detaches callbacks before stopping an active recorder. Deliberately retained playback transfers ownership to shared state until cancellation. Pending permission requests that have not returned a stream, missing browser stop events, broader capture decomposition and runtime cancellation acceptance remain outstanding.

## Browser API policy

Use typed pinned `web-sys` APIs for `Blob`, `MediaRecorder`, `AudioContext`, `AudioBuffer`, microphone streams, `RequestInit`, `Response`, `WebSocket`, playback elements, `Url` and abort signals. Keep reflective JavaScript interop confined to the Tauri-injected command bridge and dynamically registered `AudioWorkletNode`/port lifecycle, where the custom processor boundary benefits from explicit isolation. BrowserRecognition uses the pinned SpeechRecognition, SpeechRecognitionEvent, result/alternative, SpeechRecognitionError and SpeechRecognitionErrorCode bindings for configuration, event handlers, results, start and abort. Reflection is restricted to runtime lookup and construction of SpeechRecognition or webkitSpeechRecognition. A constructed instance is converted directly to the typed object, without requiring the unprefixed global for an instanceof check. API absence is distinct from constructor/start/recognition failure.

## Provider preference and operational capability

Settings exposes independent pronunciation and speech-recognition choices through icon cards with one descriptive label each. Pronunciation offers Browser synthesis, Local speech engine and Recorded Mandarin audio. Recognition offers Browser speech recognition and Local transcription engine. The application reads preferences through PreferencesService. Trust/origin admission, service capability results and the provider selected for an operation are separate from persistence. A trusted local provider can be used as a silent fallback when the preferred provider is unavailable or lacks the required capability. Successful fallback never publishes a notification. No suitable provider returns a typed NoSpeechProvider identifying the operation; transport and recognition errors retain their own categories.

| Operation | Browser | Local | Recorded |
| --- | --- | --- | --- |
| Pronunciation playback | Speech synthesis | Local synthesis | Indexed MP3 recordings |
| Prepared pronunciation waveform | Unavailable | Generated audio buffer | Decoded recording clips |
| Matching audio and recording references | Unavailable | Specialized local audio | Unavailable in the specialized workflows |
| Microphone recognition | Web Speech recognition | Local microphone transcription | Not a recognition provider |
| Recorded-audio transcription | Unavailable | Local recorded-audio endpoint | Not a recognition provider |
| Live waveform transcription | Unavailable in the current adapter | Local live protocol | Not a recognition provider |

Record references and Practice audio prompts select for waveform capability. Record capture, pronunciation recordings and live transcription select for their own audio capability. These consumers never change preferences. Playback of already prepared audio is independent of provider preference. Permission refusal and cancellation do not cause a second microphone attempt. Browser recognition owns separate typed result, error and end closures, resolves its oneshot at most once and detaches handlers before abort on drop. Service generation tickets keep an obsolete completion from clearing a replacement recognizer or starting fallback capture.

## Speech settings test lifecycle

Speech Settings owns one reducer-backed operation phase with typed playback and recognition outcomes. An active request prevents competing settings tests; a controller-local request gate admits side effects synchronously and invalidates obsolete completions on cancellation or unmount. The effective recognition provider and local capture readiness are part of the phase, while microphone polling exists only during local capture initialization or recording. Components receive read-only state and semantic callbacks; local-provider capture operations remain behind SpeechService.

Tracked pronunciation requests settle on actual playback completion, terminal failure or cancellation, not merely on successful submission. Browser, recorded and local playback report whether output started so a later error does not cause automatic replay. Provider preferences are snapshotted for playback. Microphone provider availability is resolved before capture; only a browser startup failure may attempt local capture after a capability check and a generation guard. A runtime recognition failure does not automatically request another microphone recording. Explicit cancellation returns the settings test to idle and detaches obsolete browser handlers.

## Acceptance pending

This is a source-level WIP and is not accepted until the WASM target builds and browser behavior is exercised. Run `cargo fmt --all -- --check`, `cargo test -p zipeek-browser`, `cargo check -p zipeek-browser --target wasm32-unknown-unknown`, and `cargo clippy -p zipeek-browser --all-targets --target wasm32-unknown-unknown -- -D warnings`. Check both hosted and Tauri speech paths, mic permission rejection, unavailable device, rapid capture cancel/restart, TTS replay and stale response, waveform progress, WAV export, live WebSocket streaming and worklet teardown, navigating away during capture, and audio URL/resource disposal. None of these runtime checks ran in the package environment.

## Live STT binary Postcard frames
The approved live speech WebSocket endpoint `/v1/stt/live` now exchanges Postcard binary frames. `zipeek-tts-stt-client::live_protocol` owns the shared `LiveClientFrame` and `LiveServerFrame` enum schema used by the native speech service and the WASM browser. Client `Start`, `Audio`, and `Finish` frames and server `Connected`, `Ready`, `Partial`, `Final`, and `Error` frames are typed and encoded with `postcard::to_allocvec`, decoded with `postcard::from_bytes`. Audio payloads remain PCM16 byte vectors, not base64 or JSON. The browser's packetizer continues to produce bounded 16 kHz PCM samples, and the server retains packet, session-duration, origin, and concurrency validation.

Do not combine old one-byte tagged frames with the new Postcard frames. The browser frontend and speech sidecar must be rebuilt together. HTTP `/v1/tts`, `/v1/stt`, `/health`, and `/v1/capabilities` remain unchanged. Full native/WASM builds, Chrome/WebView permission and capture tests, long audio/timeout/cancellation verification, and live model acceptance are outstanding.


## Recorded audio precedence

`SpeechService` respects the selected pronunciation provider and filters its explicit priority order by language and availability: Browser → Recorded → Local; Local → Recorded → Browser; Recorded → Local → Browser. Recorded and local candidates are Mandarin-only. Missing recordings, unavailable sources and startup failures may fall back without changing the saved preference; after audio starts, failures do not replay the request through another provider. Settings Playback reports the actual source after successful sample completion, using an explicit authored sample reading to allow recorded syllable lookup. Silent mode does not report a fabricated source. Specialized Matching and recording-reference preflight remains local-only. The dictionary Listen controls pass the canonical Pinyin where available; the Pinyin course examples and Tone Detective pass their authored reading. `zipeek-browser::audio::AudioPlayer` owns the media element, cancellation and object-URL lifetime. Index and full-archive fetches are shared within the application speech service and failed fetches retry after a cooldown. Silent E2E speech mode continues to record the same events without contacting audio assets. See [recorded audio assets](web-assets.md#recorded-mandarin-audio) for the acquisition and playback format. The recorded-audio implementation is a WIP source candidate until native and browser checks pass.

## Prepared pronunciation

The application speech service resolves pronunciation independently of playback. A resolved payload is either native browser speech or audio-backed clips from recorded assets or local synthesis. The selected source and optional validated waveform belong to the prepared payload. Audio-backed playback uses one Blob player; visual consumers derive peaks from bounded decoded samples, while ordinary playback does not decode waveform data. Silent E2E mode exposes neither audio samples nor a fabricated waveform. The existing recording and Matching reference-audio operations retain their specialized local contracts.

Prepared Listening exercises reuse the same audio on replay. Source fallback occurs during preparation; a playback failure after preparation is reported rather than silently changing the source represented by the waveform. Playback tickets scope cancellation and prevent obsolete results; aborting a future does not guarantee cancellation of native service work. Recorded archive acquisition remains a shared full-archive cache.

Live recognition enables Finish only after both the Ready event and connection ownership are established. Terminal events schedule connection disposal outside the event callback; request generations prevent obsolete disposal from affecting a later session. Live microphone levels use validated waveform peaks and the shared semantic waveform presentation. Pending browser permission acquisition is not actively aborted by this checkpoint.

## Lifecycle audit follow-up

Source inspection confirms generation invalidation, AbortController cancellation, microphone track stopping, audio context closure, playback detachment, object URL revocation and existing media RAII helpers. Do not duplicate these mechanisms. Follow-up acceptance should exercise cancellation during permission requests, capture teardown and playback, matching-audio disposal, and asynchronous context closure. No speech runtime changes or leak measurements were made in this checkpoint.


## Recorded audio inspection

Speech Settings has an independent Recorded Audio tab. It owns archive validation and debounced Hanzi or Pinyin lookup against the existing validated audio index. The index remains authoritative and uses deterministic five-record pages; lookup does not fetch the archive. Exact playback and MP3 export validate the selected revision, key and range against the index before slicing the cached archive. Exact playback bypasses pronunciation resolution, provider fallback and synthesis and uses the existing audio player. Word comparison invokes normal pronunciation resolution with an explicit reading where available. The ticket-correlated result exposes the actual selected provider and archive ranges. Row state owns operation admission, revision-correlated completion and cancellation; navigation cancels only its own playback. AudioDecoder reports duration, channels and the decoded buffer sample rate (not the encoded MP3 sample rate). Original filenames are not retained by the current index; export names derive from byte offset and length. No asset format or database changes. Browser download and physical playback require runtime verification.

## Local speech operation ownership

`zipeek-browser::local_speech::operation` owns the generation, trusted environment, typed idle/playback/recording operation and its abort controller. Cancellation detaches the operation, playback and capture resources in one state mutation, then invokes resolver, close, abort, media release and track stop outside the mutable state borrow. Browser speech capture, VAD, playback and protocol operations continue using their existing generation guards. The public API and configured origin policy remain unchanged. Full state-machine isolation and runtime cancellation acceptance remain outstanding.

## Playback listener lifetime

`zipeek-browser::audio::PlaybackListeners` owns ended/error callbacks and the abort listener. Both Blob playback and local speech use this guard. Drop detaches listeners before releasing closures, including when a playback future is dropped before its normal cleanup path. A playback lease also stops its own media and clears only its matching player slot when the future is dropped; an obsolete lease cannot clear a replacement playback. Audio elements, abort controllers and object URLs retain their existing owners. This corrects listener lifetime on cancellation; browser cancellation and physical playback acceptance remain required.

## Browser synthesis ownership

The `speech-synthesis` browser capability owns `BrowserSynthesis`, including native voice selection, utterance creation and start/end/error handlers. It returns a one-shot `SynthesisOutcome` (completed or failed with whether playback started). Terminal events settle only the currently matching utterance identity; cancellation detaches callbacks before cancelling the browser queue and closes the pending receiver. Web retains the application playback ticket, Mandarin-only pre-start fallback, error conversion and notifications. Terminal delivery is now asynchronous through the receiver; the adapter rechecks the ticket before publishing or attempting fallback. The existing recognition and local speech features are separate; native synthesis Web APIs no longer need to be declared by web or local-speech. No provider order or voice-selection policy change is intended. Physical playback, cancellation, provider fallback and independent feature builds still require verification.

## Portable pronunciation policy

Application owns `PronunciationRequest` (nonblank input, at most 128 characters, unchanged language/reading), `PronunciationPlan` (ordered eligible sources) and `PronunciationRetry` (30-second recorded and 60-second local failure cooldowns; local success clears the local cooldown). The web adapter supplies the current preference, availability and performance-clock timestamp. Local and recorded sources remain Mandarin-only (`zh-CN`), and provider ordering and source labels remain unchanged. Web retains actual preparation, waveform decoding, recorded cache invalidation, playback tickets, browser/native resource invocation, pre-start fallback and terminal notifications. No new provider, audio format or retry behaviour is intended.
