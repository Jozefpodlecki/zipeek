use crate::TauriError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LookupFailureKind {
    InvalidQuery,
    Disabled,
    MissingSource,
    IndexUnavailable,
    Busy,
    CacheMiss,
    Limit,
    InvalidResponse,
    AccessDenied,
    RateLimited,
    ProviderError,
    NetworkTimeout,
    NetworkError,
    LocalError,
    Unavailable,
    Unknown,
}

impl LookupFailureKind {
    fn from_code(code: &str) -> Self {
        match code {
            "invalid_query" => Self::InvalidQuery,
            "disabled" => Self::Disabled,
            "missing_source" => Self::MissingSource,
            "index_unavailable" => Self::IndexUnavailable,
            "busy" => Self::Busy,
            "cache_miss" => Self::CacheMiss,
            "limit" => Self::Limit,
            "invalid_response" => Self::InvalidResponse,
            "access_denied" => Self::AccessDenied,
            "rate_limited" => Self::RateLimited,
            "provider_error" => Self::ProviderError,
            "network_timeout" => Self::NetworkTimeout,
            "network_error" => Self::NetworkError,
            "local_error" => Self::LocalError,
            "source_unavailable" => Self::Unavailable,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookupFailure {
    pub kind: LookupFailureKind,
    pub detail: String,
}

impl From<TauriError> for LookupFailure {
    fn from(error: TauriError) -> Self {
        match error {
            TauriError::Rejected { kind, details, .. } => Self {
                kind: LookupFailureKind::from_code(&kind),
                detail: details,
            },
            error @ (TauriError::BridgeUnavailable | TauriError::ApiUnavailable(_)) => Self {
                kind: LookupFailureKind::Unavailable,
                detail: error.to_string(),
            },
            error => Self {
                kind: LookupFailureKind::Unknown,
                detail: error.to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LookupFailure, LookupFailureKind};
    use crate::TauriError;

    #[test]
    fn preserves_provider_error_details() {
        for (code, expected) in [
            ("access_denied", LookupFailureKind::AccessDenied),
            ("rate_limited", LookupFailureKind::RateLimited),
            ("unknown_future_code", LookupFailureKind::Unknown),
        ] {
            let failure = LookupFailure::from(TauriError::Rejected {
                command: "lexical_source_lookup",
                kind: code.to_owned(),
                details: "Provider diagnostic".to_owned(),
            });
            assert_eq!(failure.kind, expected);
            assert_eq!(failure.detail, "Provider diagnostic");
        }
    }
}
