use io::Error as IoError;
use io::ErrorKind;
use io::Result as IoResult;
use std::env::args;
use std::error::Error as StdError;
use tokio::net::TcpListener;
use zipeek_local_tls::{ServerTls, service::ServiceKind};

use std::{io, net::SocketAddr, sync::Arc};

use zipeek_ai_server::{AiServer, local_model::*};
use zipeek_logging::{AiService, init_service};

fn bind_address(args: impl IntoIterator<Item = String>) -> IoResult<SocketAddr> {
    let mut args = args.into_iter();
    if args.next().as_deref() != Some("--bind") {
        return Err(IoError::new(
            ErrorKind::InvalidInput,
            "Expected --bind <loopback-address>",
        ));
    }
    let address: SocketAddr = args
        .next()
        .ok_or_else(|| IoError::new(ErrorKind::InvalidInput, "Missing bind address"))?
        .parse()
        .map_err(|_| IoError::new(ErrorKind::InvalidInput, "Invalid bind address"))?;
    if !address.ip().is_loopback() || args.next().is_some() {
        return Err(IoError::new(
            ErrorKind::InvalidInput,
            "Expected one loopback address",
        ));
    }
    Ok(address)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn StdError>> {
    let _logging =
        init_service(AiService::Language, "warn,zipeek_ai_server=info").map_err(IoError::other)?;
    tracing::info!(service = AiService::Language.name(), "AI service starting");
    let result = run().await;
    if let Err(error) = &result {
        tracing::error!(%error, "AI server failed");
    }
    tracing::info!(success = result.is_ok(), "AI server stopped");
    result
}

async fn run() -> Result<(), Box<dyn StdError>> {
    let address = bind_address(args().skip(1))?;
    let tls = ServerTls::local()?;
    let config = LocalModelConfig::from_environment()?;
    let backend = LocalModel::load(config).await?;
    let server = AiServer::new(Arc::new(backend), "local-gguf", 1)?;
    let listener = tls.listener(TcpListener::bind(address).await?)?;
    tracing::info!(%address, "AI HTTPS server listening");
    let control = server.control();
    axum::serve(
        listener,
        server.router_with_control(ServiceKind::Ai.is_managed_address(address)),
    )
    .with_graceful_shutdown(async move {
        tokio::select! {
            _ = control.wait_for_shutdown() => {},
            result = tokio::signal::ctrl_c() => {
                if let Err(error) = result {
                    tracing::error!(%error, "AI server shutdown signal failed");
                }
            },
        }
        tracing::info!("AI server shutting down");
    })
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requires_explicit_loopback() {
        assert!(bind_address(["--bind", "127.0.0.1:1430"].map(str::to_owned)).is_ok());
        assert!(bind_address(["--bind", "0.0.0.0:1430"].map(str::to_owned)).is_err());
        assert!(
            bind_address(["--fixture", "--bind", "127.0.0.1:1430"].map(str::to_owned)).is_err()
        );
    }
}
