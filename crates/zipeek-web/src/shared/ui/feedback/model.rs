#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorRecovery {
    Retry,
    Diagnostics,
    RetryAndDiagnostics,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorPresentation {
    pub title: String,
    pub message: String,
    pub code: &'static str,
    pub details: Option<String>,
    pub recovery: ErrorRecovery,
}
