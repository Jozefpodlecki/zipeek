use std::error::Error as StdError;
use std::io::Error as IoError;
use zipeek_image_server::*;
use zipeek_logging::{AiService, init_service};

#[tokio::main]
async fn main() -> Result<(), Box<dyn StdError>> {
    let _logging =
        init_service(AiService::Image, "warn,zipeek_image_server=info").map_err(IoError::other)?;
    tracing::info!(service = AiService::Image.name(), "AI service starting");
    let result = run().await;
    if let Err(error) = &result {
        tracing::error!(%error, "image service failed");
    }
    tracing::info!(success = result.is_ok(), "image service stopped");
    result
}

async fn run() -> Result<(), Box<dyn StdError>> {
    let server = ImageServer::run(options_from_env()?).await?;
    tracing::info!(address = %server.address(), "image server listening");
    tokio::select! {
        result = tokio::signal::ctrl_c() => result?,
        _ = server.wait_for_shutdown() => {},
    }
    tracing::info!("image service shutting down");
    server.stop().await
}
