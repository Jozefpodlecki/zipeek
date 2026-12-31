use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::oneshot,
    task::{JoinHandle, JoinSet},
};
use zipeek_e2e::HarnessResult;
use zipeek_local_tls::{ClientTls, TlsFixture};
use zipeek_tts_stt::{server::SpeechServer, speech::Speech};

pub struct PronunciationService {
    server: SpeechServer,
    shutdown: Option<oneshot::Sender<()>>,
    task: JoinHandle<io::Result<()>>,
    endpoint: String,
    comparisons: Arc<AtomicUsize>,
}

impl PronunciationService {
    pub async fn start() -> HarnessResult<Self> {
        let tls = TlsFixture::new()?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let missing = std::env::current_dir()?.join("target/e2e-pronunciation-unconfigured");
        let speech = Speech::with_paths(
            missing.join("espeak"),
            missing.clone(),
            missing.join("asr/model.safetensors"),
        );
        let server = SpeechServer::start_with_tls(listener, speech, tls.server).await?;
        let address = server.address();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
        let endpoint = format!("http://{}/assessment", listener.local_addr()?);
        let (shutdown, mut receiver) = oneshot::channel();
        let comparisons = Arc::new(AtomicUsize::new(0));
        let counter = comparisons.clone();
        let task = tokio::spawn(async move {
            let mut requests = JoinSet::new();
            loop {
                tokio::select! {
                    _ = &mut receiver => break,
                    connection = listener.accept() => {
                        let (stream, _) = connection?;
                        let tls = tls.client.clone();
                        let counter = counter.clone();
                        requests.spawn(async move {
                            tokio::time::timeout(Duration::from_secs(15), forward(stream, tls, address, counter)).await.map_err(io::Error::other)?
                        });
                    }
                    Some(result) = requests.join_next(), if !requests.is_empty() => { result.map_err(io::Error::other)??; }
                }
            }
            requests.abort_all();
            while requests.join_next().await.is_some() {}
            Ok(())
        });
        Ok(Self {
            server,
            shutdown: Some(shutdown),
            task,
            endpoint,
            comparisons,
        })
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn comparison_count(&self) -> usize {
        self.comparisons.load(Ordering::SeqCst)
    }

    pub async fn stop(mut self) -> HarnessResult<()> {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        let proxy = (&mut self.task).await?;
        let native = self.server.shutdown().await;
        proxy?;
        native?;
        Ok(())
    }
}

async fn forward(
    mut browser: TcpStream,
    tls: ClientTls,
    address: SocketAddr,
    comparisons: Arc<AtomicUsize>,
) -> io::Result<()> {
    let mut request = Vec::new();
    let mut buffer = [0u8; 8192];
    let end = loop {
        let count = browser.read(&mut buffer).await?;
        if count == 0 {
            return Err(io::Error::other("Incomplete speech fixture headers"));
        }
        request.extend_from_slice(&buffer[..count]);
        if request.len() > 2 * 1024 * 1024 + 8192 {
            return Err(io::Error::other("Speech fixture request exceeds limit"));
        }
        if let Some(index) = request.windows(4).position(|part| part == b"\r\n\r\n") {
            break index + 4;
        }
    };
    let headers = std::str::from_utf8(&request[..end]).map_err(io::Error::other)?;
    let cors = "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, OPTIONS\r\nAccess-Control-Allow-Headers: content-type\r\nAccess-Control-Allow-Private-Network: true\r\n";
    if headers.starts_with("OPTIONS /assessment ") {
        return browser.write_all(format!("HTTP/1.1 204 No Content\r\n{cors}Content-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).await;
    }
    if !headers.starts_with("POST /assessment ")
        || !headers
            .lines()
            .any(|line| line.eq_ignore_ascii_case("content-type: application/octet-stream"))
    {
        return Err(io::Error::other("Unexpected speech fixture request"));
    }
    let length = headers
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse::<usize>().ok())
        .filter(|value| *value <= 2 * 1024 * 1024)
        .ok_or_else(|| io::Error::other("Invalid speech fixture request length"))?;
    while request.len() - end < length {
        let count = browser.read(&mut buffer).await?;
        if count == 0 {
            return Err(io::Error::other("Incomplete speech fixture body"));
        }
        request.extend_from_slice(&buffer[..count]);
    }
    let mut native = tls.connect(address).await?;
    native.write_all(format!("POST /v1/pronunciation-assessment HTTP/1.1\r\nHost: localhost:{}\r\nContent-Type: application/octet-stream\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n", address.port()).as_bytes()).await?;
    native.write_all(&request[end..end + length]).await?;
    comparisons.fetch_add(1, Ordering::SeqCst);
    let mut response = Vec::new();
    native.take(32768).read_to_end(&mut response).await?;
    let end = response
        .windows(4)
        .position(|part| part == b"\r\n\r\n")
        .ok_or_else(|| io::Error::other("Incomplete native speech response"))?;
    browser.write_all(&response[..end + 2]).await?;
    browser.write_all(cors.as_bytes()).await?;
    browser.write_all(&response[end + 2..]).await?;
    Ok(())
}
