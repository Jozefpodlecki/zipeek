use super::{DeviceId, LanServerTls, store::GrantStore};
use crate::{pairing::PairingBundle, services::speech::NativeSpeech};
use axum::{
    Router,
    body::Bytes,
    extract::{ConnectInfo, DefaultBodyLimit, State, connect_info::Connected},
    http::{HeaderMap, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use std::{
    collections::HashMap,
    fs::{self, OpenOptions},
    io::Write,
    net::{IpAddr, SocketAddr, SocketAddrV4},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{
    net::TcpListener,
    sync::{Semaphore, oneshot},
    task::JoinHandle,
};
use zipeek_local_tls::TlsListener;

struct Rate {
    since: Instant,
    count: u16,
}

struct GatewayState {
    grants: GrantStore,
    authority: String,
    admission: Arc<Semaphore>,
    rates: Mutex<HashMap<IpAddr, Rate>>,
}

impl GatewayState {
    fn admit_peer(&self, address: IpAddr) -> bool {
        let Ok(mut rates) = self.rates.lock() else {
            return false;
        };
        rates.retain(|_, rate| rate.since.elapsed() < Duration::from_secs(60));
        if !rates.contains_key(&address) && rates.len() >= 128 {
            return false;
        }
        let rate = rates.entry(address).or_insert_with(|| Rate {
            since: Instant::now(),
            count: 0,
        });
        rate.count = rate.count.saturating_add(1);
        rate.count <= 120
    }

    async fn authenticate(&self, authorization: String) -> Option<DeviceId> {
        let grants = self.grants.clone();
        tokio::task::spawn_blocking(move || grants.authenticate(&authorization))
            .await
            .ok()?
            .ok()
            .flatten()
    }
}

#[derive(Clone)]
struct Peer(SocketAddr);

impl Connected<axum::serve::IncomingStream<'_, TlsListener>> for Peer {
    fn connect_info(stream: axum::serve::IncomingStream<'_, TlsListener>) -> Self {
        Self(*stream.remote_addr())
    }
}

pub struct SpeechGateway {
    state: Arc<GatewayState>,
    address: SocketAddrV4,
    ca_der: Vec<u8>,
    shutdown: Option<oneshot::Sender<()>>,
    task: JoinHandle<std::io::Result<()>>,
}

pub struct PairingFile {
    pub device: String,
    pub path: PathBuf,
    pub endpoint: SocketAddrV4,
}

impl Drop for SpeechGateway {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        self.task.abort();
    }
}

impl SpeechGateway {
    pub async fn start(root: PathBuf, address: SocketAddrV4) -> Result<Self, String> {
        let (tls, grants) = tokio::task::spawn_blocking(move || {
            let grants = GrantStore::new(&root)?;
            let tls = LanServerTls::prepare(&root, address).map_err(|error| error.to_string())?;
            Ok::<_, String>((tls, grants))
        })
        .await
        .map_err(|_| "Gateway preparation stopped")??;
        let ca_der = tls.ca_der().to_vec();
        let listener = TcpListener::bind(address)
            .await
            .map_err(|error| error.to_string())?;
        let listener = tls.listener(listener).map_err(|error| error.to_string())?;
        let state = Arc::new(GatewayState {
            grants,
            authority: address.to_string(),
            admission: Arc::new(Semaphore::new(4)),
            rates: Mutex::new(HashMap::new()),
        });
        let router = Router::new()
            .route("/v1/capabilities", get(proxy))
            .route("/v1/tts", post(proxy))
            .route("/v1/tts/test", post(proxy))
            .route("/v1/tts/regenerate", post(proxy))
            .route("/v1/tts/expressive", post(proxy))
            .route("/v1/tts/expressive/test", post(proxy))
            .layer(DefaultBodyLimit::max(4096))
            .with_state(state.clone());
        let (shutdown, receiver) = oneshot::channel();
        let task = tokio::spawn(async move {
            axum::serve(
                listener,
                router.into_make_service_with_connect_info::<Peer>(),
            )
            .with_graceful_shutdown(async move {
                let _ = receiver.await;
            })
            .await
        });
        Ok(Self {
            state,
            address,
            ca_der,
            shutdown: Some(shutdown),
            task,
        })
    }

    pub const fn address(&self) -> SocketAddrV4 {
        self.address
    }

    pub async fn pair_device(&self, directory: PathBuf) -> Result<PairingFile, String> {
        let grants = self.state.grants.clone();
        let address = self.address;
        let ca_der = self.ca_der.clone();
        tokio::task::spawn_blocking(move || {
            if !directory.is_absolute() || directory.is_symlink() {
                return Err("Pairing export requires a private absolute directory".into());
            }
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder
                .create(&directory)
                .map_err(|error| error.to_string())?;
            grants.transact(|registry| {
                let credential = registry.issue().map_err(|error| error.to_string())?;
                let device = credential.device_id().to_string();
                let bundle =
                    PairingBundle::issue(address, ca_der, device.clone(), credential.into_token());
                let path = directory.join(format!("zipeek-pairing-{device}.json"));
                let mut options = OpenOptions::new();
                options.create_new(true).write(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut file = options.open(&path).map_err(|error| error.to_string())?;
                file.write_all(&bundle.encode()?)
                    .and_then(|_| file.sync_all())
                    .map_err(|error| error.to_string())?;
                Ok((
                    PairingFile {
                        device,
                        path,
                        endpoint: address,
                    },
                    true,
                ))
            })
        })
        .await
        .map_err(|_| "Gateway pairing stopped")?
    }

    pub async fn shutdown(mut self) -> Result<(), String> {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        match tokio::time::timeout(Duration::from_secs(5), &mut self.task).await {
            Ok(result) => result
                .map_err(|_| "Gateway task stopped".to_owned())?
                .map_err(|error| error.to_string()),
            Err(_) => {
                self.task.abort();
                Ok(())
            }
        }
    }
}

pub fn revoke(root: &Path, device: DeviceId) -> Result<bool, String> {
    GrantStore::new(root)?.transact(|registry| {
        let changed = registry.revoke(device);
        Ok((changed, changed))
    })
}

pub fn devices(root: &Path) -> Result<Vec<DeviceId>, String> {
    GrantStore::new(root)?.transact(|registry| Ok((registry.devices(), false)))
}

async fn proxy(
    State(state): State<Arc<GatewayState>>,
    ConnectInfo(peer): ConnectInfo<Peer>,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if headers.contains_key(header::ORIGIN)
        || headers.get_all(header::HOST).iter().count() != 1
        || headers
            .get(header::HOST)
            .and_then(|value| value.to_str().ok())
            != Some(state.authority.as_str())
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    if !state.admit_peer(peer.0.ip()) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Ok(permit) = state.admission.clone().try_acquire_owned() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    if headers.get_all(header::AUTHORIZATION).iter().count() != 1 {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some(authorization) = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .filter(|value| value.len() <= 80)
        .map(str::to_owned)
    else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(device) = state.authenticate(authorization.clone()).await else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let operation = match uri.path() {
        "/v1/capabilities" => "capabilities",
        "/v1/tts" => "tts",
        "/v1/tts/test" => "tts-test",
        "/v1/tts/regenerate" => "tts-regenerate",
        "/v1/tts/expressive" => "tts-expressive",
        "/v1/tts/expressive/test" => "tts-expressive-test",
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    let operation = match uri.query() {
        None => operation.to_owned(),
        Some(query) if operation != "capabilities" => match query.strip_prefix("speaker=") {
            Some(speaker) => format!("{operation}:{speaker}"),
            None => return StatusCode::BAD_REQUEST.into_response(),
        },
        Some(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    let capabilities = operation == "capabilities";
    let mut task = tokio::spawn(async move {
        let _permit = permit;
        NativeSpeech::new().request(operation, body.to_vec()).await
    });
    let result = loop {
        tokio::select! {
            result = &mut task => break result,
            _ = tokio::time::sleep(Duration::from_millis(500)) => {
                if state.authenticate(authorization.clone()).await != Some(device) {
                    return StatusCode::UNAUTHORIZED.into_response();
                }
            }
        }
    };
    if state.authenticate(authorization).await != Some(device) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match result {
        Ok(Ok(reply)) => {
            let bytes = if capabilities {
                speech_capabilities(&reply.bytes)
            } else {
                reply.bytes
            };
            ([(header::CONTENT_TYPE, reply.content_type)], bytes).into_response()
        }
        _ => (StatusCode::BAD_GATEWAY, "Speech service unavailable").into_response(),
    }
}

fn speech_capabilities(bytes: &[u8]) -> Vec<u8> {
    let allowed = [
        "provider",
        "language",
        "synthesis",
        "service_version",
        "neural_tts_loaded",
        "neural_tts_status",
        "tts_pronunciation_speaker",
        "tts_expressive_speaker",
        "tts_supported_speaker_keys",
        "tts_backend",
    ];
    let mut result = String::new();
    if let Ok(text) = std::str::from_utf8(bytes) {
        for line in text.lines() {
            if line
                .split_once('=')
                .is_some_and(|(key, _)| allowed.contains(&key))
            {
                result.push_str(line);
                result.push('\n');
            }
        }
    }
    result.push_str("recognition=false\nacoustic_analysis=false\npronunciation_assessment=false\n");
    result.into_bytes()
}
