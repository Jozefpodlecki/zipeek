# Local Mandarin speech service

The native `zipeek-tts-stt` service owns inference, audio validation, codecs and service lifecycle. `zipeek-tts-stt-client` owns shared protocol types and native blocking transport; `zipeek-browser` owns browser resources. See [browser speech](browser-speech.md), [local TLS](../local-service-tls.md), [speech cache](speech-cache.md) and [streaming ASR](../native-streaming-asr.md).

## Runtime and transport

`cargo run -p zipeek-tts-stt` binds IPv4 loopback, default port 8799 (`ZIPEEK_SPEECH_PORT` accepts a nonzero u16). `main.rs` starts the HTTPS server and awaits Ctrl-C or service shutdown. The shared managed origin is `https://localhost:8799`. No public listener or automatic model download is implied.

| Route | Method | Contract |
| --- | --- | --- |
| `/v1/capabilities` | GET | Runtime capability and engine status |
| `/v1/tts` | POST | Pronunciation profile; text, maximum 4096 bytes; negotiated audio |
| `/v1/tts/expressive` | POST | Explicit expressive neural profile; same text and audio contract |
| `/v1/stt` | POST | Bounded audio; transcript |
| `/v1/acoustic-analysis` | POST | Descriptive acoustic measurements |
| `/v1/tts-cache` | POST | Typed cache maintenance |
| `/v1/tts-cache/audio` | POST | Cached WAV by digest (memory or disk) |
| `/v1/tts-cache/page` | POST | Bounded recording search and pagination |
| `/v1/tts-cache/directory` | GET | Actual cache directory for trusted desktop opener |
| `/v1/stt/live` | GET | WebSocket upgrade |

`web.rs::router` merges shared service control routes and applies the browser bridge middleware and body limit. Audio upload limit is 16 MiB; decoded STT samples are bounded to 30 seconds at 16 kHz. Acoustic response limit is 16 KiB. The exact origin allowlist includes HTTP/HTTPS localhost and 127.0.0.1 on ports 1420 and 1421, HTTP localhost. on 1420, and HTTP/HTTPS tauri.localhost and tauri://localhost. Multiple or unknown Origin headers are rejected. Hosted origins are not admitted. Do not weaken host/origin checks or equate them with remote gateway authentication.

## Engine ownership and readiness

`Speech::synthesis_available` requires a ready neural TTS engine when complete Qwen assets and decoder wiring are present; otherwise it checks the eSpeak executable and data directory. `recognition_available` checks the neural STT engine state, not checkpoint presence. A failed neural request is not evidence that eSpeak fallback was used. `speech_workers.rs` owns the persistent worker engines. The approved neural stack is Candle; whisper-rs and whisper.cpp remain prohibited. Kokoro Mandarin phonemization, checkpoint conversion/loading and inference remain separate research work; SenseVoiceSmall is an evaluation candidate, not a production backend.

## Persistent native inference workers

The `speech_workers` module now owns two independent thread-backed inference loops. Each holds an optional persistent Candle engine, accepts bounded requests through Tokio MPSC, and responds through oneshot channels. The HTTP-facing `Speech` coordinator retains the eSpeak subprocess fallback, WAV processing and the two capacity semaphores, but no longer owns mutable neural models or locks over inference. A queued or running request transfers its owned permit to the worker, preventing premature admission after an HTTP timeout. Dropped requests use cooperative cancellation; the worker does not promise preemptive interruption of a GPU kernel.

The neural model status machine distinguishes not installed, installed, loading, warming, ready and failed, using an atomic snapshot for nonblocking capabilities reads. TTS startup still runs actual `你好` synthesis; ASR startup loads weights without a waveform forward pass. The capabilities boolean is true only when a neural model is ready, or when the selected eSpeak fallback is usable in the absence of complete neural assets. Checkpoint presence remains separately queryable. Model failure invalidates the worker's cached engine and a later neural request can attempt reinitialization. Device names are validated at service construction. Backend error details are logged but not returned verbatim to HTTP clients.

## Zipeek-owned Qwen3-TTS acoustic-code and waveform inference

The implementation contains a native Candle source path for Mandarin CustomVoice/Vivian speech synthesis. The Qwen3-TTS talker now runs a bounded sampled acoustic-code generation loop; the five-layer predictor emits 15 residual codebooks per frame, and the waveform decoder reconstructs all 16 quantizers, runs the published eight-layer sliding-window codec Transformer and causal convolutional upsampling/vocoder network. Its synthesis endpoint is designed to return 24 kHz mono PCM16 WAV, with the existing Opus response negotiation unchanged. No external neural TTS crate, system eSpeak dependency or additional Rust dependency is required by this neural code path. Existing eSpeak fallback remains separately available when model assets are absent.

This is **unverified source**, not proven audio synthesis: Cargo/rustfmt and the local 1.8 GB Qwen3-TTS weights are not available in the authoring environment. `NEURAL_WAVEFORM_DECODER_READY` selects the implementation when local model assets exist, but asserts **architecture wiring**, not runtime readiness or quality. The ignored `neural_tts.rs` test must execute with downloaded model files and save a non-silent `target/speech-e2e/mandarin_qwen3_tts.wav` before claiming working TTS. The codec mapping and output must be checked numerically against the upstream tokenizer; an inference error must not be reported as success. Text input support remains limited to uninterrupted Mandarin Hanzi, not general-purpose segmentation or full Unicode tokenization. GPU memory, latency, caching and reference-speech accuracy are not accepted.

## Purpose-specific synthesis profiles (WIP)

The shared client `SynthesisProfile` selects purpose, not language or text length. Existing callers use `Pronunciation`; explicit callers can use `SpeechClient::synthesize_with_profile` for `Expressive`. Both routes use the same validation, worker, cancellation, capacity and encoding paths. Expressive requests require the neural backend; eSpeak does not silently substitute for them.

| Profile | Temperature | Top-k | Top-p | Repetition penalty | Seed |
| --- | --- | --- | --- | --- | --- |
| Pronunciation | 0.4 | 20 | 0.9 | 1.05 | 659 |
| Expressive | 0.9 | 50 | 1.0 | 1.05 | Entropy |

These are experimental presets, not benchmarked optimal settings. The provider policy applies to both primary and residual acoustic code sampling. Fixed seeds improve reproducibility on the same runtime, not guaranteed bitwise parity across devices. Debug tracing records profile, policy and seed without logging input text. Existing duration and silence checks remain; non-finite decoded samples are rejected.

Neural cache identity includes the profile and actual sampling policy, preventing old or cross-profile cache hits. Old files remain on disk; no destructive cache reset occurs. Expressive requests can reuse their cached first accepted generation; entropy applies on a cache miss. eSpeak pronunciation identity is unchanged.

Outstanding quality gates: compare both profiles with real checkpoints, including repeated 无色 and other short words, longer sentences, tone accuracy, extra vocalizations, EOS, latency and CPU/CUDA reproducibility. Add bounded retry and independent content verification only after defining rejection thresholds and resource admission; STT agreement alone does not prove pronunciation correctness. Existing application callers are not yet routed to expressive synthesis by context. No new UI preference is introduced.

## Audio and native client boundaries

`audio_codec.rs` owns compressed input decoding and output negotiation. Keep strict PCM16 WAV validation, finite sample checks, duration limits and reference parity testing. Evaluate resampling quality before high-fidelity acceptance. `zipeek-tts-stt-client` depends on local TLS, postcard, serde and serde_json; its native TLS feature is target-gated. Native blocking calls require a blocking boundary in async callers. Browser capture is independent of this transport. Protocol validation does not establish microphone permission, inference quality or pronunciation mastery.

## Descriptive acoustic analysis groundwork

The native `acoustic_analysis` module accepts finite, normalized 16 kHz mono samples from the existing STT decoding contract, bounded by the 30-second audio limit. It reports duration, RMS, peak, near-full-scale sample fraction and 40 ms frame-centered optional F0 estimates using a provisional YIN-style normalized difference search in the approximately 60–500 Hz range. Unvoiced/low-periodicity frames have no estimate; short recordings may have no full frames. Invalid lengths and samples return typed errors. No extra neural model, dependency, persistent audio data or GPU work is required.

These are descriptive measurements, not pronunciation or tone scores. Near-full-scale fraction does not prove clipping; periodicity is not phonetic alignment or a reliable voicing classification for all real recordings. Thresholds, octave errors, pitch range, noise robustness and latency remain unvalidated. The dedicated trusted `POST /v1/acoustic-analysis` accepts bounded mono 16 kHz PCM16 WAV and returns validated postcard `AcousticMeasurements` defined in Speech Client, with `acoustic_analysis=true` negotiated independently of ASR readiness. One independent CPU semaphore admits a blocking analysis worker; the permit remains with the worker if the request is abandoned. No learner audio or analysis persistence is added. Existing Host/Origin policy applies. This is not global inference admission. Synthetic signal, wire and model-unavailable HTTP tests are authored but unexecuted. Rebuild matching sidecar and clients together. Portable speaker-relative presentation and provisional recording notices now consume the existing wire result without modifying the native endpoint. See [browser speech integration](browser-speech.md). Recording-quality calibration, acoustic alignment, calibrated assessment and actual provider cancellation remain outstanding.

### Model downloads (external to source archives)

Recommended local directories beneath the native executable's `resources/` tree:

- `qwen3-asr-0.6b/`: snapshot of `https://huggingface.co/Qwen/Qwen3-ASR-0.6B` including `model.safetensors`, `config.json`, `generation_config.json`, `preprocessor_config.json`, `vocab.json`, `merges.txt` and tokenizer metadata. This is the primary STT checkpoint.
- `kokoro-zh/`: snapshot of `https://huggingface.co/hexgrad/Kokoro-82M-v1.1-zh` including `kokoro-v1_1-zh.pth`, `config.json`, and the `voices/` directory, at least `zf_007.pt`. This is the first TTS target. The upstream checkpoint format needs a safe conversion/load strategy before any Candle inference.
- `qwen3-tts-0.6b/`: optional later snapshot of `https://huggingface.co/Qwen/Qwen3-TTS-12Hz-0.6B-CustomVoice` including the entire `speech_tokenizer/` subdirectory and root safetensors/config/tokenizer files. It is **not** required for the current milestone.

Snapshot whole repositories using `hf download <repository> --local-dir <directory>` from the installed Hugging Face CLI, rather than choosing a single weights file. Model directories are local runtime assets; do not put several gigabytes of weights in the project source ZIP. Review each repository's licence and download a pinned revision for reproducible development.

`ZIPEEK_CANDLE_STT_MODEL` defaults to the Qwen model path under the native executable's `resources/`. `ZIPEEK_CANDLE_TTS_MODEL` selects the Chinese Kokoro checkpoint; its current default is a project-relative path. `ZIPEEK_CANDLE_DEVICE=cpu|cuda` is recognized by the new explicit runtime device API, but no model request yet invokes it. GPU errors should be reported, never silently treated as successful CUDA execution.

## Acceptance

Run locked speech client/server tests, including malformed requests, origin rejection, cache maintenance and bounded errors (`web.rs` tests). Execute actual licensed Qwen checkpoints, numerical frontend/codec parity checks, Mandarin transcription and synthesis fixtures, latency and peak VRAM measurements, shutdown/cancellation and Windows/CUDA acceptance. Verify browser permission and playback separately. No runtime acceptance is established by this documentation revision.
