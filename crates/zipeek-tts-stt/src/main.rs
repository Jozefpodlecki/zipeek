use std::error::Error as StdError;
use std::io::Error as IoError;
use tokio::net::TcpListener;
use zipeek_logging::{AiService, init_service};
use zipeek_tts_stt::{server::SpeechServer, speech::Speech, web};

#[tokio::main]
async fn main() -> Result<(), Box<dyn StdError>> {
    let _logging = init_service(AiService::Speech, "info").map_err(IoError::other)?;
    tracing::info!(service = AiService::Speech.name(), "AI service starting");
    let result = run().await;
    if let Err(error) = &result {
        tracing::error!(%error, "speech service failed");
    }
    tracing::info!(success = result.is_ok(), "speech service stopped");
    result
}

async fn run() -> Result<(), Box<dyn StdError>> {
    let listener = TcpListener::bind(web::bind_address()?).await?;
    let speech = Speech::new()?;
    let server = SpeechServer::start(listener, speech).await?;
    tracing::info!(endpoint = %server.url(), "local Mandarin speech HTTPS service listening");
    tokio::select! {
        result = tokio::signal::ctrl_c() => result?,
        _ = server.wait_for_shutdown() => {},
    }
    tracing::info!("speech service shutting down");
    server.shutdown().await?;
    Ok(())
}
