#[cfg(feature = "ai")]
pub mod ai;
#[cfg(feature = "image")]
pub mod image;
#[cfg(feature = "speech")]
pub mod speech;
mod native_http;
#[cfg(feature = "sidecars")]
mod error;
#[cfg(feature = "sidecars")]
mod health;
#[cfg(feature = "sidecars")]
mod managed_child;
#[cfg(feature = "sidecars")]
mod ownership;
#[cfg(feature = "sidecars")]
mod output;
#[cfg(feature = "sidecars")]
mod process;
#[cfg(feature = "sidecars")]
mod registry;
#[cfg(all(test, feature = "sidecars"))]
mod tests;
#[cfg(feature = "sidecars")]
pub use error::ServiceError;
#[cfg(feature = "sidecars")]
pub use registry::{NativeServices, ServiceFailure, ServiceFailureKind, ServicePhase, ServiceStatus};
