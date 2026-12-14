use crate::realtime::upgrade;
use std::io::Error as IoError;
use std::io::Result as IoResult;
use tokio::net::TcpListener;
use tokio::sync::oneshot::Sender;
use tokio::task::JoinHandle;
use zipeek_ai_core::ToolSupport;
use zipeek_local_tls::service::{ServiceControl, ServiceKind};

use std::{net::SocketAddr, sync::Arc};

use crate::completion::completions;
use crate::cors::{cors, valid_origin};
use axum::{
    Json, Router,
    extract::State,
    middleware,
    routing::{get, post},
};
use serde_json::{Value, json};
use tokio::sync::Semaphore;
use zipeek_ai_core::GenerationBackend;

#[derive(Clone)]
pub struct AiServer {
    control: ServiceControl,
    pub(crate) backend: Arc<dyn GenerationBackend>,
    pub(crate) model: String,
    pub(crate) slots: Arc<Semaphore>,
    pub(crate) allowed_origins: Arc<Vec<String>>,
}

impl AiServer {
    pub fn new(
        backend: Arc<dyn GenerationBackend>,
        model: impl Into<String>,
        max_requests: usize,
    ) -> Result<Self, String> {
        let model = model.into();
        if model.trim().is_empty() || max_requests == 0 {
            return Err("server needs a model identifier and a positive concurrency limit".into());
        }
        let control = ServiceControl::new(ServiceKind::Ai, if model == "local-gguf" { "mistral.rs" } else { "custom" })
            .map_err(|error| error.to_string())?;
        Ok(Self {
            control,
            backend,
            model,
            slots: Arc::new(Semaphore::new(max_requests)),
            allowed_origins: Arc::new(vec![
                "http://localhost:1420".into(),
                "http://127.0.0.1:1420".into(),
                "http://localhost:1421".into(),
                "http://127.0.0.1:1421".into(),
                "https://localhost:1420".into(),
                "https://127.0.0.1:1420".into(),
                "https://localhost:1421".into(),
                "https://127.0.0.1:1421".into(),
                "http://tauri.localhost".into(),
                "https://tauri.localhost".into(),
                "tauri://localhost".into(),
            ]),
        })
    }

    pub fn with_allowed_origins(mut self, origins: Vec<String>) -> Result<Self, String> {
        if origins.iter().any(|origin| !valid_origin(origin)) {
            return Err(
                "allowed origins must be exact HTTP(S) origins or tauri://localhost".into(),
            );
        }
        self.allowed_origins = Arc::new(origins);
        Ok(self)
    }

    pub async fn run(self, address: SocketAddr) -> IoResult<RunningAiServer> {
        let listener = TcpListener::bind(address).await?;
        let address = listener.local_addr()?;
        let (shutdown, receiver) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(async move {
            axum::serve(listener, self.router())
                .with_graceful_shutdown(async {
                    let _ = receiver.await;
                })
                .await
        });
        Ok(RunningAiServer {
            address,
            shutdown: Some(shutdown),
            task: Some(task),
        })
    }

    pub fn control(&self) -> ServiceControl {
        self.control.clone()
    }

    pub fn router(self) -> Router {
        self.router_with_control(false)
    }

    pub fn router_with_control(self, allow_control: bool) -> Router {
        let control = self.control.router(allow_control);
        let cors_state = self.clone();
        Router::new()
            .route("/v1/models", get(models))
            .route("/v1/chat/completions", post(completions))
            .route("/v1/realtime", get(upgrade))
            .with_state(self)
            .merge(control)
            .layer(middleware::from_fn_with_state(cors_state, cors))
    }
}

pub struct RunningAiServer {
    address: SocketAddr,
    shutdown: Option<Sender<()>>,
    task: Option<JoinHandle<IoResult<()>>>,
}

impl RunningAiServer {
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    pub async fn stop(mut self) -> IoResult<()> {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(task) = self.task.take() {
            task.await.map_err(IoError::other)??;
        }
        Ok(())
    }
}

impl Drop for RunningAiServer {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
    }
}

async fn models(State(state): State<AiServer>) -> Json<Value> {
    let support = match state.backend.tool_support() {
        ToolSupport::Unsupported => "unsupported",
        ToolSupport::Unverified => "unverified",
        ToolSupport::Supported => "supported",
    };
    Json(
        json!({"object":"list","data":[{"id":state.model,"object":"model","owned_by":"zipeek","capabilities":{"tool_calling":support,"tools_with_structured_output":false}}]}),
    )
}
