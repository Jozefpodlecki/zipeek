use super::assertions::AssertionFailure;
use std::io::Error as IoError;
use std::time::SystemTimeError;
use thirtyfour::cdp::CdpError;
use thirtyfour::error::WebDriverError;
use tokio::task::JoinError;

use std::{error::Error, fmt};

#[derive(Debug)]
pub enum HarnessError {
    Io(IoError),
    Browser(Box<WebDriverError>),
    DevTools(Box<CdpError>),
    Task(JoinError),
    Clock(SystemTimeError),
    Lifecycle(String),
    Assertion(AssertionFailure),
}

impl fmt::Display for HarnessError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "Harness I/O: {error}"),
            Self::Browser(error) => write!(formatter, "WebDriver: {error}"),
            Self::DevTools(error) => write!(formatter, "Chrome DevTools: {error}"),
            Self::Task(error) => write!(formatter, "Harness task: {error}"),
            Self::Clock(error) => write!(formatter, "Artifact clock: {error}"),
            Self::Lifecycle(message) => formatter.write_str(message),
            Self::Assertion(failure) => write!(formatter, "{failure}"),
        }
    }
}

impl Error for HarnessError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Browser(error) => Some(error),
            Self::DevTools(error) => Some(error),
            Self::Task(error) => Some(error),
            Self::Clock(error) => Some(error),
            Self::Lifecycle(_) => None,
            Self::Assertion(_) => None,
        }
    }
}

impl From<IoError> for HarnessError {
    fn from(error: IoError) -> Self {
        Self::Io(error)
    }
}

impl From<WebDriverError> for HarnessError {
    fn from(error: WebDriverError) -> Self {
        Self::Browser(Box::new(error))
    }
}

impl From<CdpError> for HarnessError {
    fn from(error: CdpError) -> Self {
        Self::DevTools(Box::new(error))
    }
}

impl From<JoinError> for HarnessError {
    fn from(error: JoinError) -> Self {
        Self::Task(error)
    }
}

impl From<SystemTimeError> for HarnessError {
    fn from(error: SystemTimeError) -> Self {
        Self::Clock(error)
    }
}

impl From<String> for HarnessError {
    fn from(message: String) -> Self {
        Self::Lifecycle(message)
    }
}

impl From<&str> for HarnessError {
    fn from(message: &str) -> Self {
        Self::Lifecycle(message.to_owned())
    }
}

impl From<AssertionFailure> for HarnessError {
    fn from(failure: AssertionFailure) -> Self {
        Self::Assertion(failure)
    }
}

#[cfg(test)]
mod tests {
    use super::super::assertions::AssertionKind;

    use super::*;

    #[test]
    fn lifecycle_errors_keep_context_without_fake_cause() {
        let error = HarnessError::from("Route /browse failed: query never settled");
        assert!(error.to_string().contains("/browse"));
        assert!(error.source().is_none());
    }

    #[test]
    fn assertion_errors_preserve_expected_and_actual_values() {
        let failure = super::AssertionFailure {
            kind: AssertionKind::Equal,
            expression: "page == 2",
            actual: "1".to_owned(),
            expected: "2".to_owned(),
            context: Some("Browse Next after database reload".to_owned()),
        };
        let error = HarnessError::from(failure).to_string();
        assert!(error.contains("page == 2"));
        assert!(error.contains("Browse Next after database reload"));
    }
}
