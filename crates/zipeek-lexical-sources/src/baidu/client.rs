use reqwest::redirect::Policy;
use std::{
    path::PathBuf,
    sync::{PoisonError, RwLock},
    time::{Duration, SystemTime},
};

use reqwest::{
    Client, Url,
    header::{ACCEPT, ACCEPT_LANGUAGE, CONTENT_TYPE, RETRY_AFTER},
};
use tokio::{
    sync::Mutex,
    time::{Instant, sleep_until},
};

use super::{
    BaiduMode,
    cache::{CacheEnvelope, cache_path, load_cached, store_cache, unix_seconds},
    dto::RawResponse,
    projection::project_response,
};
use crate::{Evidence, LookupOrigin, SourceError};

const ENDPOINT: &str = "https://hanyuapp.baidu.com/dictapp/swan/termdetail";
const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const MIN_REQUEST_SPACING: Duration = Duration::from_secs(5);
const MAX_REQUEST_SPACING: Duration = Duration::from_secs(10);

pub fn request_spacing() -> Duration {
    Duration::from_millis(fastrand::u64(5000..=10000))
}

pub fn retry_after_seconds(value: Option<&str>, now: SystemTime) -> u64 {
    value
        .and_then(|value| {
            value.parse::<u64>().ok().or_else(|| {
                httpdate::parse_http_date(value).ok().map(|date| {
                    date.duration_since(now)
                        .unwrap_or_default()
                        .as_secs()
                        .saturating_add(1)
                })
            })
        })
        .unwrap_or(60)
        .max(MIN_REQUEST_SPACING.as_secs())
}

#[derive(Default)]
struct RequestGate {
    next_request: Option<Instant>,
    blocked_status: Option<u16>,
}

impl BaiduMode {
    fn reads_cache(self) -> bool {
        matches!(self, Self::CacheOnly | Self::RemoteCached)
    }

    fn requests_remote(self) -> bool {
        matches!(self, Self::RemoteEphemeral | Self::RemoteCached)
    }
}

pub struct BaiduSource {
    cache_dir: PathBuf,
    mode: RwLock<BaiduMode>,
    client: Client,
    gate: Mutex<RequestGate>,
}

impl BaiduSource {
    pub fn new(cache_dir: PathBuf, mode: BaiduMode) -> Result<Self, SourceError> {
        let client = Client::builder()
            .user_agent(concat!("Zipeek/", env!("CARGO_PKG_VERSION")))
            .redirect(Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(20))
            .build()?;
        Ok(Self {
            cache_dir,
            mode: RwLock::new(mode),
            client,
            gate: Mutex::new(RequestGate::default()),
        })
    }

    pub fn mode(&self) -> BaiduMode {
        *self.mode.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub async fn set_mode(
        &self,
        mode: BaiduMode,
        settings_path: PathBuf,
    ) -> Result<(), SourceError> {
        let _gate = self.gate.lock().await;
        tokio::task::spawn_blocking(move || mode.save(&settings_path))
            .await
            .map_err(|error| SourceError::Worker(error.to_string()))??;
        *self.mode.write().unwrap_or_else(PoisonError::into_inner) = mode;
        Ok(())
    }

    pub async fn lookup(&self, query: &str) -> Result<Evidence, SourceError> {
        let mut gate = self.gate.lock().await;
        let mode = self.mode();
        if mode == BaiduMode::Disabled {
            return Err(SourceError::Disabled);
        }
        let path = cache_path(&self.cache_dir, query);
        if mode.reads_cache() {
            if let Some(evidence) = load_cached(path.clone(), query.to_owned()).await? {
                return Ok(evidence);
            }
        }
        if !mode.requests_remote() {
            return Err(SourceError::CacheMiss);
        }
        let client = &self.client;
        if let Some(status) = gate.blocked_status {
            return Err(SourceError::Http(status));
        }
        if let Some(next) = gate.next_request {
            let delay = next.saturating_duration_since(Instant::now());
            if delay > MAX_REQUEST_SPACING {
                return Err(SourceError::RateLimited(delay.as_secs().saturating_add(1)));
            }
            sleep_until(next).await;
        }
        gate.next_request = Some(Instant::now() + request_spacing());
        let mut url =
            Url::parse(ENDPOINT).map_err(|error| SourceError::InvalidData(error.to_string()))?;
        url.query_pairs_mut()
            .append_pair("wd", query)
            .append_pair("client", "pc")
            .append_pair("source_tag", "2")
            .append_pair("lesson_from", "xiaodu");
        let mut response = client
            .get(url)
            .header(ACCEPT, "application/json")
            .header(ACCEPT_LANGUAGE, "zh-CN,zh;q=0.9,en;q=0.8")
            .send()
            .await?;
        let status = response.status();
        if status.as_u16() == 429 {
            let seconds = retry_after_seconds(
                response
                    .headers()
                    .get(RETRY_AFTER)
                    .and_then(|value| value.to_str().ok()),
                SystemTime::now(),
            );
            gate.next_request = Instant::now().checked_add(Duration::from_secs(seconds));
            if gate.next_request.is_none() {
                gate.blocked_status = Some(429);
            }
            return Err(SourceError::RateLimited(seconds));
        }
        if matches!(status.as_u16(), 401 | 403) {
            gate.blocked_status = Some(status.as_u16());
        }
        if !status.is_success() {
            return Err(SourceError::Http(status.as_u16()));
        }
        if response
            .content_length()
            .is_some_and(|n| n > MAX_RESPONSE_BYTES as u64)
        {
            return Err(SourceError::Limit("Baidu response"));
        }
        let json_content_type = response.headers().get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json") || value.trim().ends_with("+json"));
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
                return Err(SourceError::Limit("Baidu response"));
            }
            bytes.extend_from_slice(&chunk);
        }
        let fetched = unix_seconds()?;
        let raw = RawResponse::parse(&bytes).map_err(|error| SourceError::InvalidData(format!(
            "Baidu HTTP {}, JSON content type={}, response bytes={}: {error}", status.as_u16(), json_content_type, bytes.len()
        )))?;
        let evidence = project_response(&raw, query, fetched, LookupOrigin::Remote).map_err(|error| match error {
            SourceError::InvalidData(detail) => SourceError::InvalidData(format!(
                "Baidu HTTP {}, JSON content type={}, response bytes={}: {detail}", status.as_u16(), json_content_type, bytes.len()
            )),
            other => other,
        })?;
        if mode == BaiduMode::RemoteCached {
            let envelope = CacheEnvelope::new(query, fetched, raw);
            tokio::task::spawn_blocking(move || store_cache(&path, &envelope))
                .await
                .map_err(|error| SourceError::Worker(error.to_string()))??;
        }
        Ok(evidence)
    }
}
