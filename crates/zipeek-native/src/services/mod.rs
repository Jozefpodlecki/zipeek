#[cfg(feature = "ai")]
pub mod ai;
#[cfg(feature = "sidecars")]
mod error;
#[cfg(feature = "sidecars")]
mod health;
#[cfg(feature = "image")]
pub mod image;
#[cfg(feature = "sidecars")]
mod managed_child;
mod native_http;
#[cfg(feature = "sidecars")]
mod output;
#[cfg(feature = "sidecars")]
mod ownership;
#[cfg(feature = "sidecars")]
mod process;
#[cfg(feature = "sidecars")]
mod registry;
#[cfg(feature = "remote-ai")]
pub mod remote;
#[cfg(feature = "sidecars")]
mod startup;
#[cfg(feature = "sidecars")]
pub use startup::ServiceStartupStore;
#[cfg(feature = "speech")]
pub mod speech;
#[cfg(all(test, feature = "sidecars"))]
mod tests;
#[cfg(feature = "sidecars")]
pub use error::ServiceError;
#[cfg(feature = "sidecars")]
pub use registry::{
    NativeServices, ServiceFailure, ServiceFailureKind, ServiceKey, ServicePhase, ServiceStatus,
};
