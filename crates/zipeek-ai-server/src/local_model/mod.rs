#[cfg(feature = "local-inference")]
mod backend;
mod config;
mod error;
mod reasoning;
#[cfg(feature = "local-inference")]
mod request;
mod resolver;
mod structured_output;

#[cfg(feature = "local-inference")]
pub use backend::LocalModel;
pub use config::{DevicePlacement, LocalModelConfig};
#[cfg(feature = "local-inference")]
pub use error::ModelLoadError;
pub use error::{ModelConfigError, ModelResolutionError};
pub use resolver::{ModelOrigin, ModelPath, ModelResolver, ResolvedModel};
