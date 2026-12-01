use crate::{AiServer, request::rejection};
use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub(super) fn valid_origin(origin: &str) -> bool {
    if origin == "tauri://localhost" {
        return true;
    }
    let Some((scheme, authority)) = origin.split_once("://") else {
        return false;
    };
    (scheme == "http" || scheme == "https")
        && !authority.is_empty()
        && !authority.chars().any(|character| {
            matches!(character, '/' | '?' | '#' | '@' | '*' | '\n' | '\r')
                || character.is_whitespace()
        })
}

pub(super) async fn cors(State(server): State<AiServer>, request: Request, next: Next) -> Response {
    let origin = request.headers().get(header::ORIGIN).cloned();
    let Some(origin_text) = origin.as_ref().map(|origin| origin.to_str().unwrap_or("")) else {
        return if request.method() == Method::OPTIONS {
            StatusCode::NO_CONTENT.into_response()
        } else {
            next.run(request).await
        };
    };
    if !server
        .allowed_origins
        .iter()
        .any(|allowed| allowed == origin_text)
    {
        return rejection(StatusCode::FORBIDDEN, "request origin is not allowed");
    }
    let mut response = if request.method() == Method::OPTIONS {
        StatusCode::NO_CONTENT.into_response()
    } else {
        next.run(request).await
    };
    let headers = response.headers_mut();
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin.unwrap());
    headers.insert(header::VARY, HeaderValue::from_static("Origin"));
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, OPTIONS"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("authorization, content-type"),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_accepts_explicit_origins() {
        for origin in [
            "*",
            "http://localhost:1420/",
            "file://",
            "https://site.example/path",
            "https://user@site.example",
        ] {
            assert!(!valid_origin(origin), "accepted {origin}");
        }
        assert!(valid_origin("https://example.org"));
        assert!(valid_origin("http://127.0.0.1:1420"));
        assert!(valid_origin("http://localhost:1421"));
        assert!(valid_origin("http://tauri.localhost"));
        assert!(valid_origin("tauri://localhost"));
        assert!(!valid_origin("tauri://untrusted"));
        assert!(!valid_origin("tauri://localhost/path"));
    }
}
