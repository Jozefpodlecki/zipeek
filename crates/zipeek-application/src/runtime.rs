#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeKind {
    Browser,
    Desktop,
    Android,
    Unknown,
}

impl RuntimeKind {
    pub fn from_native_platform(platform: &str) -> Self {
        match platform {
            "windows" | "macos" | "linux" => Self::Desktop,
            "android" => Self::Android,
            _ => Self::Unknown,
        }
    }

    pub const fn uses_native_database(self) -> bool {
        matches!(self, Self::Desktop | Self::Android)
    }

    pub const fn supports_managed_services(self) -> bool {
        matches!(self, Self::Desktop)
    }

    pub const fn permits_remote_ai(self) -> bool {
        matches!(self, Self::Desktop | Self::Android)
    }

    pub const fn supports_desktop_controls(self) -> bool {
        matches!(self, Self::Desktop)
    }
}

#[cfg(test)]
mod tests {
    use super::RuntimeKind;

    #[test]
    fn native_database_selection_does_not_imply_desktop_capabilities() {
        assert!(RuntimeKind::Android.uses_native_database());
        assert!(!RuntimeKind::Android.supports_managed_services());
        assert!(!RuntimeKind::Android.supports_desktop_controls());
        assert!(RuntimeKind::Desktop.uses_native_database());
        assert!(RuntimeKind::Desktop.supports_managed_services());
        assert!(RuntimeKind::Desktop.supports_desktop_controls());
        assert!(!RuntimeKind::Browser.uses_native_database());
        assert!(!RuntimeKind::Browser.supports_managed_services());
    }

    #[test]
    fn native_platform_mapping_matches_tauri_os_contract() {
        for platform in ["windows", "macos", "linux"] {
            assert_eq!(
                RuntimeKind::from_native_platform(platform),
                RuntimeKind::Desktop
            );
        }
        assert_eq!(
            RuntimeKind::from_native_platform("android"),
            RuntimeKind::Android
        );
        for platform in ["ios", "freebsd", "desktop", "browser", ""] {
            assert_eq!(
                RuntimeKind::from_native_platform(platform),
                RuntimeKind::Unknown
            );
        }
    }

    #[test]
    fn unknown_runtime_has_no_capabilities() {
        let runtime = RuntimeKind::Unknown;
        assert!(!runtime.uses_native_database());
        assert!(!runtime.supports_managed_services());
        assert!(!runtime.permits_remote_ai());
        assert!(!runtime.supports_desktop_controls());
    }
}
mod windows;
pub use windows::{
    ApplicationWindowStatus, MaintenancePhase, MaintenanceStatus, SessionAdmission, WindowGeometry,
};
