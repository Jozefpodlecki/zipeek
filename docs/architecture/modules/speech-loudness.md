# Speech waveform measurement and loudness processing

`zipeek-tts-stt::acoustic_analysis` owns reusable mono waveform measurements. Model-specific tracing stays with Qwen inference; encoding and cached playback diagnostics stay with the audio codec. `audio_processing::SpeechLoudness` owns the shared processing policy, independent of speaker and checkpoint.

## Measurement contract

Measurements include sample rate, mono channel count, duration, peak, whole-waveform RMS/dBFS, DC offset, digital-full-scale percentage, leading/trailing silence, active duration/RMS/dBFS and whole-waveform peak-to-RMS ratio. Finite out-of-range decoder samples remain measurable so diagnostics can reveal pre-quantization clipping. Empty input, zero rate and nonfinite samples are rejected. Zero RMS has no finite dBFS value and serializes as null.

Active speech is an energy-gated approximation, not a semantic voice detector or an LUFS measurement. Non-overlapping 10 ms frames, including the final partial frame, use energy after subtraction of the global DC offset. The active threshold is the greater of −50 dBFS and 35 dB below the strongest frame RMS. Active RMS aggregates only those frames. Leading and trailing silence refer to the first and last active frame; an entirely inactive clip reports its full duration for both. Internal inactive frames are excluded from active duration. Whole-waveform RMS and crest factor retain the original DC component.

Debug events cover decoder output, processing input/output, PCM input, WAV output, FLAC encoding input, decoded cached FLAC and cache responses. Cache hits reuse processed audio without applying gain again.

## Conservative speech processing

The service resolves configuration once at startup. The default policy raises quiet speech toward −22 dBFS active RMS, with a maximum boost of 6 dB and a −1 dBFS peak ceiling. It never lowers already satisfactory speech solely to match the RMS target; peak protection can reduce gain. One constant gain applies to the entire clip, preserving duration, speaker conditioning and relative dynamics. There are no per-speaker constants, compression or blind peak normalization.

No boost is applied with less than 80 ms of active audio or active RMS below −45 dBFS. Silence, DC and very short clips are protected. The policy cannot distinguish all stationary noise from speech and does not claim perceptual loudness equivalence. The conservative gain cap deliberately leaves very quiet output below the target.

| Variable | Values |
| --- | --- |
| `ZIPEEK_TTS_LOUDNESS` | `conservative` (default) or `off` |
| `ZIPEEK_TTS_TARGET_RMS_DBFS` | Finite value from −30 to −18; default −22 |
| `ZIPEEK_TTS_MAX_GAIN_DB` | Finite value from 0 to 12; default 6 |

Invalid settings fail startup. Qwen processing runs on decoder floats before PCM conversion. The eSpeak adapter processes its canonical WAV before caching. The complete effective policy and fixed-block FLAC contract enter cache identity for both backends, even when gain is disabled. Old derivatives remain available for inspection; ordinary synthesis requests use new keys. No cache files are destructively deleted.

## Controlled local comparison

`qwen_tts_probe MODEL_ROOT CASES.json NEW_OUTPUT_DIRECTORY` bypasses service caches and accepts up to sixty-four bounded cases. It preserves original decoder floats (`.f32le`, 24 kHz mono), WAV, FLAC, acoustic codes, conditioning, timings and float/PCM measurements. The approved pronunciation policy remains temperature 0.65, top-k 25, top-p 0.90, random seed (explicit diagnostic override supported) and repetition penalty 1.05. Errors are recorded per case, including repeated-code rejection.

For the controlled Mandarin matrix, use `eric`, `dylan`, `vivian`, `serena` and `uncle_fu` where present in the checkpoint, with 找到, 你好, 谢谢, 中国, 妖魔鬼怪, 我终于找到了。 and 今天的天气很好。. Run the same cases separately against installed 0.6B and 1.7B CustomVoice checkpoints, preserving identical sampling and seed. Each case has a short ASCII `name`, `text` and `speaker`; for example `{"name":"eric-find","text":"找到","speaker":"eric"}` within a JSON array. Record missing checkpoints and rejected generations explicitly rather than replacing them with cached output.

`qwen_tts_probe process INPUT.wav NEW_OUTPUT_DIRECTORY` evaluates the configured shared policy on preserved audio, writes original and processed WAV plus processed FLAC, records before/after measurements, and verifies exact PCM preservation through the production FLAC decoder. It does not rerun the model. Compare preserved decoder output with an upstream decoder using identical codes to distinguish learned output characteristics from Rust decoding or conversion errors.

Listen to original and processed samples before claiming pronunciation, identity or perceived loudness acceptance. Numerical RMS and clipping checks establish signal properties only. See [persistent diagnostics](ai-service-logging.md) and [speech cache](speech-cache.md).
