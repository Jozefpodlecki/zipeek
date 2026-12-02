#[cfg(feature = "local-inference")]
mod backend;
mod config;
mod reasoning;
mod structured_output;

#[cfg(feature = "local-inference")]
pub use backend::LocalModel;
pub use config::{
    LocalModelConfig, ModelOrigin, ModelPath, ModelResolutionError, ModelResolver, ResolvedModel,
};
