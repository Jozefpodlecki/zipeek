use zipeek_services::maintenance::{UpdateFailureKind, UpdateFailureStage};

pub fn failure_summary(
    stage: Option<UpdateFailureStage>,
    kind: Option<UpdateFailureKind>,
    http_status: Option<u16>,
) -> (&'static str, &'static str) {
    match kind {
        Some(UpdateFailureKind::Configuration) => {
            return (
                "Update configuration invalid",
                "The configured release endpoint is not usable.",
            );
        }
        Some(UpdateFailureKind::Connection) => {
            return (
                "Update server unreachable",
                "The connection could not be established. Check connectivity and retry.",
            );
        }
        Some(UpdateFailureKind::Timeout) => {
            return (
                "Update server timed out",
                "The server did not respond before the deadline.",
            );
        }
        Some(UpdateFailureKind::HttpResponse) if http_status == Some(404) => {
            return (
                "Release information not found",
                "The server returned HTTP 404.",
            );
        }
        Some(UpdateFailureKind::HttpResponse) => {
            return (
                "Update server returned an error",
                "The request failed with an HTTP error. See the status in diagnostics.",
            );
        }
        Some(UpdateFailureKind::Authentication) => {
            return (
                "Update access denied",
                "The server rejected authentication or access.",
            );
        }
        Some(UpdateFailureKind::InvalidMetadata) => {
            return (
                "Invalid release metadata",
                "The release information is malformed or unsupported.",
            );
        }
        Some(UpdateFailureKind::UnsupportedPlatform) => {
            return (
                "No compatible update",
                "The release does not support this platform or architecture.",
            );
        }
        Some(UpdateFailureKind::Signature) => {
            return (
                "Update verification failed",
                "The installer signature or signed version could not be verified. Installation is blocked.",
            );
        }
        _ => {}
    }
    match stage {
        Some(UpdateFailureStage::Manifest) => (
            "Unable to check for updates",
            "The update server did not provide usable release information. The connection, HTTP response or release manifest may be at fault.",
        ),
        Some(UpdateFailureStage::Download) => (
            "Update download interrupted",
            "Retry the download. The installed application has not changed.",
        ),
        Some(UpdateFailureStage::Verification) => (
            "Update verification failed",
            "The downloaded installer could not be verified. Installation is blocked.",
        ),
        Some(UpdateFailureStage::Preparation) => (
            "Unable to prepare installation",
            "The application could not complete the required shutdown or data-saving steps.",
        ),
        Some(UpdateFailureStage::Installation) => (
            "Unable to install update",
            "The installer did not complete successfully.",
        ),
        _ => (
            "Update operation failed",
            "Review the diagnostic details and retry the operation.",
        ),
    }
}
