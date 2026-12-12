use std::str;
use std::{net::SocketAddr, time::Duration};

use serde::Deserialize;

use super::{native_http, registry::ServiceKey};

pub const HEALTH_TIMEOUT: Duration = Duration::from_millis(500);
const MAX_HEALTH_BODY: usize = 16 * 1024;

#[derive(Deserialize)]
struct HealthResponse {
    status: String,
}

pub fn health_ready(kind: ServiceKey) -> bool {
    health_ready_at(kind, kind.address())
}

pub fn health_ready_at(kind: ServiceKey, address: SocketAddr) -> bool {
    let Ok((200, body)) = native_http::request(
        address,
        "/health",
        "GET",
        "application/json",
        &[],
        &[],
        MAX_HEALTH_BODY,
        HEALTH_TIMEOUT,
    ) else {
        return false;
    };
    if kind == ServiceKey::Speech {
        return str::from_utf8(&body).is_ok_and(|text| text.trim() == "ok");
    }
    serde_json::from_slice::<HealthResponse>(&body).is_ok_and(|response| response.status == "ok")
}
