#[cfg(feature = "speech-recognition")]
mod recognition;
#[cfg(feature = "speech-recognition")]
pub use recognition::{BrowserRecognition, RecognitionError, available};

#[cfg(feature = "speech-synthesis")]
mod synthesis;
#[cfg(feature = "speech-synthesis")]
pub use synthesis::{BrowserSynthesis, BrowserSynthesisPlayback, SynthesisError, SynthesisOutcome};
