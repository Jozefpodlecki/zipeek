#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

use std::{net::SocketAddr, sync::Arc};

pub mod llama_cpp;

#[cfg(any(test, feature = "fixture-backend"))]
pub mod fixture_backend;

mod completion;
mod contract_schema;
mod cors;
mod realtime;
mod request;

use axum::{
    Json, Router,
    extract::State,
    middleware,
    routing::{get, post},
};
use completion::completions;
use cors::{cors, valid_origin};
use serde_json::{Value, json};
use tokio::sync::Semaphore;
use zipeek_ai_core::GenerationBackend;

#[derive(Clone)]
pub struct AiServer {
    backend: Arc<dyn GenerationBackend>,
    model: String,
    slots: Arc<Semaphore>,
    allowed_origins: Arc<Vec<String>>,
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
        Ok(Self {
            backend,
            model,
            slots: Arc::new(Semaphore::new(max_requests)),
            allowed_origins: Arc::new(vec![
                "http://localhost:1420".into(),
                "http://127.0.0.1:1420".into(),
            ]),
        })
    }

    pub fn with_allowed_origins(mut self, origins: Vec<String>) -> Result<Self, String> {
        if origins.iter().any(|origin| !valid_origin(origin)) {
            return Err("allowed origins must be exact http(s) scheme://host[:port] values".into());
        }
        self.allowed_origins = Arc::new(origins);
        Ok(self)
    }

    pub async fn run(self, address: SocketAddr) -> std::io::Result<RunningAiServer> {
        let listener = tokio::net::TcpListener::bind(address).await?;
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

    pub fn router(self) -> Router {
        Router::new()
            .route("/health", get(health))
            .route("/v1/models", get(models))
            .route("/v1/chat/completions", post(completions))
            .route("/v1/realtime", get(realtime::upgrade))
            .layer(middleware::from_fn_with_state(self.clone(), cors))
            .with_state(self)
    }
}

pub struct RunningAiServer {
    address: SocketAddr,
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    task: Option<tokio::task::JoinHandle<std::io::Result<()>>>,
}

impl RunningAiServer {
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    pub async fn stop(mut self) -> std::io::Result<()> {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(task) = self.task.take() {
            task.await.map_err(std::io::Error::other)??;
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

async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

async fn models(State(state): State<AiServer>) -> Json<Value> {
    Json(json!({"object":"list","data":[{"id":state.model,"object":"model","owned_by":"zipeek"}]}))
}

#[cfg(test)]
mod http_tests;
