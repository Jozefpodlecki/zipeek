#[cfg(feature = "document")]
pub mod document;
#[cfg(feature = "http")]
pub mod http;
#[cfg(feature = "static-assets")]
pub mod static_assets;
#[cfg(feature = "world-artwork")]
pub mod world_artwork;

#[cfg(feature = "microphone")]
pub mod microphone;

#[cfg(feature = "pedagogy-worker")]
pub mod pedagogy_worker;

#[cfg(feature = "speech-wav")]
pub mod speech_wav;

#[cfg(feature = "audio")]
pub mod audio;

#[cfg(feature = "local-speech")]
pub mod local_speech;

#[cfg(feature = "graphics")]
pub mod charts;

#[cfg(feature = "ai-configuration")]
pub mod ai_configuration;

#[cfg(feature = "websocket")]
pub mod text_socket;

#[cfg(feature = "clipboard")]
pub mod clipboard;

#[cfg(feature = "graphics")]
pub mod recognition_workspace;

#[cfg(feature = "graphics")]
pub mod recognition_state;

#[cfg(all(not(debug_assertions), not(feature = "release-e2e")))]
pub mod release_deterrent;

#[cfg(feature = "motion")]
pub mod motion;

#[cfg(feature = "events")]
pub mod events;
#[cfg(feature = "files")]
pub mod files;
#[cfg(any(feature = "time", feature = "learning-clock"))]
pub mod time;

#[cfg(any(feature = "speech-recognition", feature = "speech-synthesis"))]
pub mod speech;

#[cfg(feature = "interop")]
pub mod js_interop;
#[cfg(feature = "interop")]
pub mod reflection;
#[cfg(feature = "storage")]
pub mod storage;
#[cfg(feature = "object-url")]
mod object_url;

#[cfg(feature = "animation-frame")]
pub mod animation;
