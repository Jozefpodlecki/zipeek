# Persistent AI service diagnostics

Every production AI executable initializes `zipeek-logging::init_service` before parsing its service configuration. Speech, language and image services retain their logging guards until the server has stopped. Console logging remains on stderr. Logging initialization errors fail startup explicitly; subsequent startup failures and shutdown results are traced before the guard flushes.

## Local files and overrides

With no logging environment configuration, services write structured JSON lines with daily UTC rotation and retain fourteen files per service. The filenames are `zipeek-tts-stt.jsonl.YYYY-MM-DD`, `zipeek-ai-server.jsonl.YYYY-MM-DD` and `zipeek-image-server.jsonl.YYYY-MM-DD`.

| Platform | Directory |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Zipeek\logs` |
| macOS | `$HOME/Library/Logs/Zipeek/logs` |
| Linux | `$XDG_STATE_HOME/Zipeek/logs`, otherwise `$HOME/.local/state/Zipeek/logs` |

Paths are independent of the working directory and installation directory. Standalone development executables and packaged Tauri children use the same discovery. The native launcher inherits environment settings and captures a bounded console tail; it does not replace the child's persistent sink. An unavailable absolute user directory or unusable sink is an explicit error.

Existing overrides remain supported:

| Variable | Behavior |
| --- | --- |
| `RUST_LOG` | Console filter; also the file filter unless separately configured |
| `ZIPEEK_LOG_FILE` | Explicit path; existing explicit-path defaults are text, no rotation and no retention pruning |
| `ZIPEEK_LOG_FILTER` | Independent file filter, such as `warn,zipeek_tts_stt=debug` |
| `ZIPEEK_LOG_FORMAT` | `json` or `text` |
| `ZIPEEK_LOG_ROTATION` | `daily`, `hourly` or `never` |
| `ZIPEEK_LOG_PER_RUN` | `true` creates a timestamp/PID file exclusively; requires explicit `ZIPEEK_LOG_ROTATION=never` |

When retaining the default path, rotating logs retain fourteen files. Explicit file destinations retain the existing caller-managed retention policy. Use distinct explicit paths when launching services together. The blocking bounded writer queue avoids silently dropping events; the guard flushes queued events on ordinary shutdown. Log files and diagnostic audio remain local generated artifacts outside source archives.

## Payload policy and correlation

Default events identify service lifecycle, backend/device readiness, request identity, counts, timings and failures. They do not intentionally emit synthesis text, transcripts, prompts, raw audio, generated images or credentials. Debug waveform diagnostics record numerical summaries only. Diagnostic probes explicitly preserve local audio and acoustic tokens for investigation and should use an isolated output directory.

Speech request spans use a process ID and monotonic request number, with cache digest, backend and profile. Their context crosses the inference thread and cache read/write tasks. The model logs checkpoint location, actual execution device, FP32 precision, speaker/language conditioning, sampling policy, seed, token/frame counts and inference/decoder durations. Speech waveform scans and extra WAV decoding run at debug level; active-RMS measurement required by enabled loudness processing is normal processing work.

Image jobs use their UUID for queue, inference and outcome events. Language requests retain the existing correlated start/finish events and model placement diagnostics. Browser audio emits a debug console event with media volume, mute state and playback rate at element creation. Browser console events are separate from native service log files.

See [speech synthesis](tts-stt.md), [speech cache](speech-cache.md), [AI server](ai-server.md) and [managed services](tauri-managed-services.md). Packaged lifecycle, actual device placement and perceptual quality require their own runtime acceptance.
