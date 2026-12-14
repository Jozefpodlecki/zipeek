#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

use std::error::Error as StdError;
use std::io::Result as IoResult;
use std::path::PathBuf;

mod api;
mod config;
mod error;
mod inference;
mod jobs;
pub mod protocol;
mod storage;

use std::{net::SocketAddr, sync::Arc};

use config::{BackendKind, Config};
#[cfg(feature = "local-inference")]
use inference::SdxlBackend;
use inference::{ImageBackend, PlaceholderBackend};
use jobs::JobCoordinator;
use storage::ImageStore;
use tokio::{net::TcpListener, sync::oneshot, task::JoinHandle};
use zipeek_local_tls::ServerTls;
use zipeek_local_tls::service::{ServiceControl, ServiceKind};

pub struct ImageServerOptions {
    pub address: SocketAddr,
    pub data_dir: PathBuf,
    pub max_pending: usize,
    pub backend: ImageBackendOptions,
    pub allowed_origins: Vec<String>,
}

pub enum ImageBackendOptions {
    Placeholder,
    Sdxl { model_dir: PathBuf, steps: usize },
}

impl ImageServerOptions {
    pub fn placeholder(address: SocketAddr, data_dir: PathBuf) -> Self {
        Self {
            address,
            data_dir,
            max_pending: 4,
            backend: ImageBackendOptions::Placeholder,
            allowed_origins: Vec::new(),
        }
    }
}

impl From<Config> for ImageServerOptions {
    fn from(config: Config) -> Self {
        Self {
            address: config.bind,
            data_dir: config.data_dir,
            max_pending: config.max_pending,
            allowed_origins: Vec::new(),
            backend: match config.backend {
                BackendKind::Placeholder => ImageBackendOptions::Placeholder,
                BackendKind::Sdxl => ImageBackendOptions::Sdxl {
                    model_dir: config.model_dir,
                    steps: config.steps,
                },
            },
        }
    }
}

fn is_loopback_origin(origin: &str) -> bool {
    let Some(authority) = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
    else {
        return false;
    };
    let Some((host, port)) = authority.rsplit_once(':') else {
        return false;
    };
    matches!(host, "localhost" | "localhost." | "127.0.0.1")
        && port.parse::<u16>().is_ok_and(|port| port > 0)
}

pub(crate) fn is_default_dev_origin(origin: &str) -> bool {
    matches!(origin, "http://tauri.localhost" | "https://tauri.localhost" | "tauri://localhost")
        || (is_loopback_origin(origin)
            && origin.rsplit_once(':').is_some_and(|(authority, port)| {
                port == "1420" || (port == "1421" && !authority.ends_with("localhost."))
            }))
}

enum ImageTransport {
    LocalTls,
    ConfiguredTls(ServerTls),
    #[cfg(feature = "fixtures")]
    Fixture,
}

pub struct ImageServer {
    control: ServiceControl,
    address: SocketAddr,
    secure: bool,
    shutdown: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<IoResult<()>>>,
}

impl ImageServer {
    pub async fn run(options: ImageServerOptions) -> Result<Self, Box<dyn StdError>> {
        Self::run_inner(options, ImageTransport::LocalTls).await
    }

    pub async fn run_with_tls(options: ImageServerOptions, tls: ServerTls) -> Result<Self, Box<dyn StdError>> {
        Self::run_inner(options, ImageTransport::ConfiguredTls(tls)).await
    }

    #[cfg(feature = "fixtures")]
    pub async fn run_fixture(options: ImageServerOptions) -> Result<Self, Box<dyn StdError>> {
        if options.address.port() != 0 || !matches!(&options.backend, ImageBackendOptions::Placeholder) {
            return Err("Plaintext image fixtures require the placeholder backend and an ephemeral port".into());
        }
        Self::run_inner(options, ImageTransport::Fixture).await
    }

    async fn run_inner(options: ImageServerOptions, transport: ImageTransport) -> Result<Self, Box<dyn StdError>> {
        if !options.address.ip().is_loopback() {
            return Err("Image server requires a loopback address".into());
        }
        if options.max_pending == 0 {
            return Err("Image server queue capacity must be positive".into());
        }
        for origin in &options.allowed_origins {
            if !is_loopback_origin(origin) {
                return Err(
                    format!("Image server CORS origin must be loopback HTTP(S): {origin}").into(),
                );
            }
        }
        let tls = match transport {
            ImageTransport::LocalTls => Some(ServerTls::local()?),
            ImageTransport::ConfiguredTls(tls) => Some(tls),
            #[cfg(feature = "fixtures")]
            ImageTransport::Fixture => None,
        };
        let origins = options.allowed_origins;
        let (backend, backend_name): (Arc<dyn ImageBackend>, &'static str) = match options.backend {
            ImageBackendOptions::Placeholder => (Arc::new(PlaceholderBackend), "placeholder"),
            ImageBackendOptions::Sdxl { model_dir, steps } => {
                #[cfg(feature = "local-inference")]
                {
                    (Arc::new(SdxlBackend::new(model_dir, steps)?), "sdxl")
                }
                #[cfg(not(feature = "local-inference"))]
                {
                    let _ = (model_dir, steps);
                    return Err("SDXL inference is unavailable in this build".into());
                }
            }
        };
        let store = ImageStore::new(options.data_dir).await?;
        let coordinator = Arc::new(JobCoordinator::new(
            backend,
            store,
            options.max_pending,
            backend_name,
        ));
        let listener = TcpListener::bind(options.address).await?;
        let address = listener.local_addr()?;
        let (shutdown, receiver) = oneshot::channel();
        let secure = tls.is_some();
        let control = ServiceControl::new(ServiceKind::Image, backend_name)?;
        let router = api::router(coordinator, origins, &control, secure && ServiceKind::Image.is_managed_address(address));
        let server_control = control.clone();
        let task = if let Some(tls) = tls {
            let listener = tls.listener(listener)?;
            tokio::spawn(async move {
                axum::serve(listener, router)
                    .with_graceful_shutdown(async move {
                        tokio::select! {
                            _ = receiver => {},
                            _ = server_control.wait_for_shutdown() => {},
                        }
                    })
                    .await
            })
        } else {
            tokio::spawn(async move {
                axum::serve(listener, router)
                    .with_graceful_shutdown(async move {
                        tokio::select! {
                            _ = receiver => {},
                            _ = server_control.wait_for_shutdown() => {},
                        }
                    })
                    .await
            })
        };
        Ok(Self {
            control,
            address,
            secure,
            shutdown: Some(shutdown),
            task: Some(task),
        })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub fn url(&self) -> String {
        if self.secure {
            format!("https://localhost:{}", self.address.port())
        } else {
            format!("http://{}", self.address)
        }
    }

    pub async fn wait_for_shutdown(&self) {
        self.control.wait_for_shutdown().await;
    }

    pub async fn stop(mut self) -> Result<(), Box<dyn StdError>> {
        if let Some(sender) = self.shutdown.take() {
            let _ = sender.send(());
        }
        if let Some(task) = self.task.take() {
            task.await??;
        }
        Ok(())
    }
}

impl Drop for ImageServer {
    fn drop(&mut self) {
        if let Some(sender) = self.shutdown.take() {
            let _ = sender.send(());
        }
    }
}

pub fn options_from_env() -> Result<ImageServerOptions, Box<dyn StdError>> {
    Ok(Config::from_env()?.into())
}

#[cfg(test)]
mod tests {
    use std::env::temp_dir;

    use super::*;

    #[test]
    fn cors_origin_validation_rejects_remote_and_malformed_origins() {
        assert!(is_loopback_origin("http://127.0.0.1:1420"));
        assert!(is_loopback_origin("http://localhost:49152"));
        assert!(is_loopback_origin("http://localhost.:1420"));
        for origin in [
            "http://localhost:1420",
            "http://localhost.:1420",
            "http://127.0.0.1:1420",
            "https://localhost:1420",
            "https://127.0.0.1:1420",
        ] {
            assert!(is_default_dev_origin(origin));
        }
        for origin in [
            "http://remote:1420",
            "https://localhost:1422",
            "http://localhost.:1421",
            "http://localhost:1420@remote",
        ] {
            assert!(!is_default_dev_origin(origin));
        }
        for origin in [
            "https://remote:1420",
            "http://remote:1420",
            "http://127.0.0.1:1420/path",
            "http://localhost:0",
            "http://localhost:1420@remote",
        ] {
            assert!(
                !is_loopback_origin(origin),
                "unexpected valid origin: {origin}"
            );
        }
    }

    #[tokio::test]
    async fn rejects_non_loopback_bind_and_zero_queue_capacity() {
        let data_dir = temp_dir().join("zipeek-image-server-rejected-options");
        let options =
            ImageServerOptions::placeholder("0.0.0.0:0".parse().unwrap(), data_dir.clone());
        assert!(ImageServer::run(options).await.is_err());
        let mut options = ImageServerOptions::placeholder("127.0.0.1:0".parse().unwrap(), data_dir);
        options.max_pending = 0;
        assert!(ImageServer::run(options).await.is_err());
    }
}
