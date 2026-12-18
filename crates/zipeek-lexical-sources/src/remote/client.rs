use std::{
    path::PathBuf,
    sync::{PoisonError, RwLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use reqwest::{
    Client, Response, Url,
    header::{ACCEPT, CONTENT_TYPE, RETRY_AFTER},
    redirect::Policy,
};
use sha2::{Digest, Sha256};
use tokio::{
    sync::{Mutex, OnceCell},
    time::{Instant, sleep_until},
};

use super::{RemoteEnabled, shufa, taiwan_mandarin};
use crate::*;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const MIN_REQUEST_SPACING: Duration = Duration::from_secs(5);
const MAX_REQUEST_SPACING: Duration = Duration::from_secs(10);

fn request_spacing() -> Duration {
    Duration::from_millis(fastrand::u64(5000..=10000))
}

fn retry_after_seconds(value: Option<&str>, now: SystemTime) -> u64 {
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

impl RequestGate {
    async fn wait(&self) -> Result<(), SourceError> {
        if let Some(status) = self.blocked_status {
            return Err(SourceError::Http(status));
        }
        if let Some(next) = self.next_request {
            let delay = next.saturating_duration_since(Instant::now());
            if delay > MAX_REQUEST_SPACING {
                return Err(SourceError::RateLimited(delay.as_secs().saturating_add(1)));
            }
            sleep_until(next).await;
        }
        Ok(())
    }

    fn start(&mut self) {
        self.next_request = Some(Instant::now() + request_spacing());
    }

    fn observe(&mut self, status: u16, retry_after: Option<&str>) -> Result<(), SourceError> {
        if status == 429 {
            let seconds = retry_after_seconds(retry_after, SystemTime::now());
            self.next_request = Instant::now().checked_add(Duration::from_secs(seconds));
            if self.next_request.is_none() {
                self.blocked_status = Some(status);
            }
            return Err(SourceError::RateLimited(seconds));
        }
        if matches!(status, 401 | 403) {
            self.blocked_status = Some(status);
        }
        if status != 200 {
            return Err(SourceError::Http(status));
        }
        Ok(())
    }
}

pub struct RemoteSource {
    provider: Provider,
    enabled: RwLock<RemoteEnabled>,
    client: OnceCell<Client>,
    gate: Mutex<RequestGate>,
    request_count: AtomicU64,
}

impl RemoteSource {
    pub fn new(provider: Provider, enabled: bool) -> Self {
        Self {
            provider,
            enabled: RwLock::new(RemoteEnabled::new(enabled)),
            client: OnceCell::new(),
            gate: Mutex::new(RequestGate::default()),
            request_count: AtomicU64::new(0),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .enabled()
    }

    pub fn request_count(&self) -> u64 { self.request_count.load(Ordering::Relaxed) }

    pub async fn set_enabled(&self, enabled: bool, path: PathBuf) -> Result<(), SourceError> {
        let _gate = self.gate.lock().await;
        let setting = RemoteEnabled::new(enabled);
        tokio::task::spawn_blocking(move || setting.save(&path))
            .await
            .map_err(|error| SourceError::Worker(error.to_string()))??;
        *self.enabled.write().unwrap_or_else(PoisonError::into_inner) = setting;
        Ok(())
    }

    async fn client(&self) -> Result<&Client, SourceError> {
        self.client
            .get_or_try_init(|| async {
                Client::builder()
                    .user_agent(concat!("Zipeek/", env!("CARGO_PKG_VERSION")))
                    .redirect(Policy::none())
                    .connect_timeout(Duration::from_secs(10))
                    .timeout(Duration::from_secs(20))
                    .build()
                    .map_err(SourceError::from)
            })
            .await
    }

    fn request_url(&self, query: &str) -> Result<Url, SourceError> {
        let endpoint = match self.provider {
            Provider::TaiwanMandarin => "https://api.taiwanmandarin.com/search",
            Provider::Shufa => "https://api.shufa.study/api/dictionary",
            Provider::Kaikki => return Err(SourceError::InvalidQuery),
        };
        let mut url = Url::parse(endpoint)
            .map_err(|error| SourceError::InvalidData(error.to_string()))?;
        url.query_pairs_mut().append_pair("q", query);
        if self.provider == Provider::TaiwanMandarin {
            let kind = taiwan_mandarin::SearchKind::for_query(query);
            url.query_pairs_mut().append_pair("kind", kind.as_str());
        }
        Ok(url)
    }

    pub async fn lookup(&self, query: &str) -> Result<Evidence, SourceError> {
        let mut gate = self.gate.lock().await;
        if !self.enabled() {
            return Err(SourceError::Disabled);
        }
        gate.wait().await?;
        let url = self.request_url(query)?;
        let client = self.client().await?;
        gate.start();
        self.request_count.fetch_add(1, Ordering::Relaxed);
        let response = client
            .get(url)
            .header(ACCEPT, "application/json")
            .send()
            .await?;
        let status = response.status().as_u16();
        gate.observe(
            status,
            response.headers().get(RETRY_AFTER).and_then(|value| value.to_str().ok()),
        )?;
        let bytes = read_body(response).await?;
        let mut evidence = Evidence::new(self.provider, query, LookupOrigin::Remote);
        evidence.source_sha256 = Some(hex(&Sha256::digest(&bytes)));
        evidence.fetched_at_unix_seconds = Some(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|error| SourceError::InvalidData(error.to_string()))?
                .as_secs(),
        );
        match self.provider {
            Provider::TaiwanMandarin => taiwan_mandarin::project(&mut evidence, &bytes)?,
            Provider::Shufa => shufa::project(&mut evidence, &bytes)?,
            Provider::Kaikki => return Err(SourceError::InvalidQuery),
        }
        Ok(evidence)
    }
}

async fn read_body(mut response: Response) -> Result<Vec<u8>, SourceError> {
    let json_content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|value| {
            value.trim().eq_ignore_ascii_case("application/json") || value.trim().ends_with("+json")
        });
    if !json_content_type {
        return Err(SourceError::InvalidData("Expected JSON response".into()));
    }
    if response.content_length().is_some_and(|length| length > MAX_RESPONSE_BYTES as u64) {
        return Err(SourceError::Limit("remote response"));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if bytes.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
            return Err(SourceError::Limit("remote response"));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_never_shortens_provider_cooldown() {
        let now = UNIX_EPOCH + Duration::from_secs(100);
        let date = httpdate::fmt_http_date(now + Duration::from_secs(180));
        assert_eq!(retry_after_seconds(Some("180"), now), 180);
        assert_eq!(retry_after_seconds(Some(&date), now), 181);
        assert_eq!(retry_after_seconds(Some("1"), now), 5);
        assert_eq!(retry_after_seconds(None, now), 60);
        assert!((MIN_REQUEST_SPACING..=MAX_REQUEST_SPACING).contains(&request_spacing()));
    }

    #[tokio::test]
    async fn access_denial_and_rate_limit_are_independent_gate_states() {
        let mut first = RequestGate::default();
        let mut second = RequestGate::default();
        assert!(matches!(first.observe(403, None), Err(SourceError::Http(403))));
        assert!(matches!(first.wait().await, Err(SourceError::Http(403))));
        assert!(second.wait().await.is_ok());
        assert!(matches!(second.observe(429, Some("120")), Err(SourceError::RateLimited(120))));
        assert!(matches!(second.wait().await, Err(SourceError::RateLimited(_))));
        assert!(matches!(RequestGate::default().observe(206, None), Err(SourceError::Http(206))));
    }

    #[test]
    fn request_urls_preserve_exact_queries_and_select_character_kind() {
        let taiwan = RemoteSource::new(Provider::TaiwanMandarin, false);
        let word = taiwan.request_url("學習").unwrap();
        assert_eq!(word.host_str(), Some("api.taiwanmandarin.com"));
        assert!(word.query_pairs().any(|(key, value)| key == "q" && value == "學習"));
        assert!(word.query_pairs().any(|(key, value)| key == "kind" && value == "word"));
        let character = taiwan.request_url("行").unwrap();
        assert!(character.query_pairs().any(|(key, value)| key == "kind" && value == "char"));
        let shufa = RemoteSource::new(Provider::Shufa, false);
        let url = shufa.request_url("学习").unwrap();
        assert_eq!(url.host_str(), Some("api.shufa.study"));
        assert!(url.query_pairs().any(|(key, value)| key == "q" && value == "学习"));
    }
}
