use std::error::Error as StdError;
use std::io::Error as IoError;
use tokio::net::TcpListener;
use zipeek_tts_stt::{server::SpeechServer, speech::Speech, web};

#[tokio::main]
async fn main() -> Result<(), Box<dyn StdError>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .try_init()
        .map_err(IoError::other)?;
    let listener = TcpListener::bind(web::bind_address()?).await?;
    let speech = Speech::new()?;
    let server = SpeechServer::start(listener, speech).await?;
    tracing::info!(endpoint = %server.url(), "local Mandarin speech HTTPS service listening");
    tokio::select! {
        result = tokio::signal::ctrl_c() => result?,
        _ = server.wait_for_shutdown() => {},
    }
    server.shutdown().await?;
    Ok(())
}
