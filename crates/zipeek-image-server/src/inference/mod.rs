use tokio::task::JoinError;
mod placeholder;
mod png;
#[cfg(feature = "local-inference")]
mod sdxl;

pub use placeholder::PlaceholderBackend;
#[cfg(feature = "local-inference")]
pub use sdxl::SdxlBackend;

use std::{error::Error, fmt, future::Future, pin::Pin};

#[derive(Debug)]
pub enum ImageGenerationError {
    Inference(Box<dyn Error + Send + Sync>),
    Worker(JoinError),
}

impl fmt::Display for ImageGenerationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inference(error) => write!(formatter, "Image inference failed: {error}"),
            Self::Worker(error) => write!(formatter, "Image worker failed: {error}"),
        }
    }
}

impl Error for ImageGenerationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Inference(error) => Some(error.as_ref()),
            Self::Worker(error) => Some(error),
        }
    }
}

pub struct GeneratedImage {
    pub bytes: Vec<u8>,
    pub media_type: &'static str,
}

pub trait ImageBackend: Send + Sync + 'static {
    fn generate<'a>(
        &'a self,
        prompt: &'a str,
        width: u32,
        height: u32,
    ) -> Pin<Box<dyn Future<Output = Result<GeneratedImage, ImageGenerationError>> + Send + 'a>>;
}

#[cfg(test)]
mod tests {
    use std::io::Error as IoError;

    use super::*;

    #[test]
    fn inference_error_preserves_its_source() {
        let error = ImageGenerationError::Inference(Box::new(IoError::other("device unavailable")));
        assert!(error.to_string().contains("device unavailable"));
        assert!(error.source().is_some());
    }
}
