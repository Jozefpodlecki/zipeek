use crate::is_default_dev_origin;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State, rejection::JsonRejection},
    http::{HeaderValue, Method, Request, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    error::ApiError,
    jobs::JobCoordinator,
    protocol::{GenerateRequest, ImageHealth, ImageJob},
};

pub fn router(coordinator: Arc<JobCoordinator>, allowed_origins: Vec<String>) -> Router {
    let allowed_origins = Arc::new(allowed_origins);
    Router::new()
        .route("/health", get(health))
        .route("/v1/images", post(generate))
        .route("/v1/jobs/{id}", get(job))
        .route("/v1/images/{id}", get(image))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(middleware::from_fn(
            move |request: Request<axum::body::Body>, next: Next| {
                let allowed_origins = Arc::clone(&allowed_origins);
                async move { local_browser_cors(request, next, &allowed_origins).await }
            },
        ))
        .with_state(coordinator)
}

async fn health(State(coordinator): State<Arc<JobCoordinator>>) -> Json<ImageHealth> {
    Json(ImageHealth {
        status: "ok".to_owned(),
        backend: coordinator.backend_name().to_owned(),
    })
}

async fn generate(
    State(coordinator): State<Arc<JobCoordinator>>,
    payload: Result<Json<GenerateRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ImageJob>), ApiError> {
    let Json(request) = payload.map_err(|_| ApiError::InvalidRequest)?;
    if !request.validate() {
        return Err(ApiError::InvalidRequest);
    }
    let job = coordinator
        .submit(request.prompt, request.width, request.height)
        .ok_or(ApiError::QueueFull)?;
    Ok((StatusCode::ACCEPTED, Json(job)))
}

async fn job(
    State(coordinator): State<Arc<JobCoordinator>>,
    Path(id): Path<Uuid>,
) -> Result<Json<ImageJob>, ApiError> {
    coordinator
        .get_job(id)
        .map(Json)
        .ok_or(ApiError::JobNotFound)
}

async fn image(
    State(coordinator): State<Arc<JobCoordinator>>,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    let (metadata, bytes) = coordinator
        .get_image(id)
        .await
        .map_err(|_| ApiError::StorageFailure)?
        .ok_or(ApiError::ImageNotFound)?;
    let content_type =
        HeaderValue::from_str(&metadata.media_type).map_err(|_| ApiError::InvalidMetadata)?;
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, max-age=3600"),
            ),
            (
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ),
        ],
        bytes,
    )
        .into_response())
}

async fn local_browser_cors(
    request: Request<axum::body::Body>,
    next: Next,
    allowed_origins: &[String],
) -> Response {
    let origin = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|header| header.to_str().ok())
        .filter(|value| {
            is_default_dev_origin(value)
                || allowed_origins
                    .iter()
                    .any(|allowed| allowed.as_str() == *value)
        })
        .map(str::to_owned);
    if request.method() == Method::OPTIONS && origin.is_some() {
        let mut response = StatusCode::NO_CONTENT.into_response();
        response.headers_mut().insert(
            header::ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static("GET, POST, OPTIONS"),
        );
        response.headers_mut().insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("content-type"),
        );
        response
            .headers_mut()
            .insert(header::VARY, HeaderValue::from_static("Origin"));
        if let Some(value) = origin.and_then(|value| HeaderValue::from_str(&value).ok()) {
            response
                .headers_mut()
                .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, value);
        }
        return response;
    }
    let mut response = next.run(request).await;
    if let Some(value) = origin.and_then(|value| HeaderValue::from_str(&value).ok()) {
        response
            .headers_mut()
            .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, value);
        response
            .headers_mut()
            .insert(header::VARY, HeaderValue::from_static("Origin"));
    }
    response
}
