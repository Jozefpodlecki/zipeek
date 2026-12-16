use std::io::Error as IoError;
use super::AndroidConfig;
use crate::harness::{HarnessResult, server::OwnedProcess};
use serde_json::Value;
use std::{net::SocketAddr, path::Path, process::Command, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::{Instant, sleep, timeout},
};

pub struct AppiumServer {
    owned: Option<OwnedProcess>,
}

impl AppiumServer {
    pub async fn start(config: &AndroidConfig, directory: &Path) -> HarnessResult<Self> {
        AndroidConfig::validate_address(config.server)?;
        let owned = if config.external_server {
            None
        } else {
            if TcpStream::connect(config.server).await.is_ok() {
                return Err("Appium port is occupied; set ZIPEEK_APPIUM_EXTERNAL=1 to explicitly reuse a server".into());
            }
            if !config.appium_script.is_file() {
                return Err(format!(
                    "Missing Appium {}; install Appium or set ZIPEEK_APPIUM_SCRIPT",
                    config.appium_script.display()
                )
                .into());
            }
            let mut command = Command::new(&config.node);
            command.env("APPIUM_HOME", &config.appium_home);
            command.arg(&config.appium_script).args([
                "--address",
                "127.0.0.1",
                "--port",
                &config.server.port().to_string(),
                "--log-no-colors",
            ]);
            if let Some(home) = &config.java_home {
                command.env("JAVA_HOME", home);
            }
            Some(OwnedProcess::spawn(
                &mut command,
                &directory.join("appium.log"),
            )?)
        };
        let mut server = Self { owned };
        let deadline = Instant::now() + Duration::from_secs(45);
        loop {
            if let Some(owned) = &mut server.owned {
                owned.check_running()?;
            }
            if ready(config.server).await {
                return Ok(server);
            }
            if Instant::now() >= deadline {
                return Err(
                    "Appium /status did not report ready within 45 seconds; inspect appium.log"
                        .into(),
                );
            }
            sleep(Duration::from_millis(250)).await;
        }
    }

    pub fn stop(&mut self) -> HarnessResult<()> {
        if let Some(owned) = &mut self.owned {
            owned.stop()?;
        }
        Ok(())
    }
}

async fn ready(address: SocketAddr) -> bool {
    timeout(Duration::from_secs(2), async {
        let mut stream = TcpStream::connect(address).await?;
        stream
            .write_all(b"GET /status HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        let mut response = Vec::new();
        stream.take(65_536).read_to_end(&mut response).await?;
        Ok::<_, IoError>(status_ready(&response))
    })
    .await
    .is_ok_and(|result| result.unwrap_or(false))
}

fn status_ready(response: &[u8]) -> bool {
    let Some(split) = response.windows(4).position(|part| part == b"\r\n\r\n") else {
        return false;
    };
    let header = &response[..split];
    let status_ok = header.starts_with(b"HTTP/1.1 200 ") || header.starts_with(b"HTTP/1.0 200 ");
    status_ok
        && serde_json::from_slice::<Value>(&response[split + 4..])
            .is_ok_and(|body| body["value"]["ready"] == true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readiness_requires_success_and_webdriver_ready() {
        assert!(status_ready(
            b"HTTP/1.1 200 OK\r\n\r\n{\"value\":{\"ready\":true}}"
        ));
        assert!(!status_ready(
            b"HTTP/1.1 500 Error\r\n\r\n{\"value\":{\"ready\":true}}"
        ));
        assert!(!status_ready(
            b"HTTP/1.1 200 OK\r\n\r\n{\"value\":{\"ready\":false}}"
        ));
        assert!(!status_ready(b"HTTP/1.1 200 OK\r\n\r\n<html/>"));
    }

    #[tokio::test]
    async fn existing_server_requires_explicit_reuse_and_is_not_stopped() -> HarnessResult<()> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let mut config = AndroidConfig::from_environment()?;
        config.server = listener.local_addr()?;
        config.external_server = false;
        let output = crate::harness::artifacts::run_directory("android-server-test")?;
        assert!(AppiumServer::start(&config, &output).await.is_err());
        let responder = tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut request = [0; 1024];
                if socket.read(&mut request).await.unwrap_or(0) == 0 {
                    continue;
                }
                let response = b"HTTP/1.0 200 OK\r\n\r\n{\"value\":{\"ready\":true}}";
                let _ = socket.write_all(response).await;
            }
        });
        config.external_server = true;
        let mut server = AppiumServer::start(&config, &output).await?;
        server.stop()?;
        let still_ready = ready(config.server).await;
        responder.abort();
        assert!(still_ready);
        Ok(())
    }
}
