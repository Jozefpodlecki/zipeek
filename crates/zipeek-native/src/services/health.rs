use std::str;
use std::{net::SocketAddr, time::Duration};

use serde::Deserialize;

use super::{native_http::{HttpRequest, HttpResponse, Method, Transport, request}, registry::ServiceKey};
#[cfg(test)]
use zipeek_local_tls::ClientTls;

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
    health_ready_using(kind, address, Transport::ManagedTls)
}

#[cfg(test)]
pub(super) fn health_ready_with_tls(kind: ServiceKey, address: SocketAddr, tls: ClientTls) -> bool {
    health_ready_using(kind, address, Transport::ConfiguredTls(tls))
}

fn health_ready_using(kind: ServiceKey, address: SocketAddr, transport: Transport) -> bool {
    let Ok(HttpResponse { status: 200, body }) = request(
        transport,
        address,
        HttpRequest {
            method: Method::Get,
            path: "/health",
            content_type: "application/json",
            payload: &[],
            extra_headers: &[],
            max_body: MAX_HEALTH_BODY,
            timeout: HEALTH_TIMEOUT,
        },
    ) else {
        return false;
    };
    if kind == ServiceKey::Speech {
        return str::from_utf8(&body).is_ok_and(|text| text.trim() == "ok");
    }
    serde_json::from_slice::<HealthResponse>(&body).is_ok_and(|response| response.status == "ok")
}
