pub const DESKTOP_RELEASES_URL: &str = "https://github.com/Jozefpodlecki/zipeek/releases";

pub fn desktop_download_available(
    is_desktop: bool,
    protocol: &str,
    hostname: &str,
    port: &str,
    pathname: &str,
) -> bool {
    !is_desktop
        && protocol == "https:"
        && hostname == "jozefpodlecki.dev"
        && matches!(port, "" | "443")
        && (pathname == "/zipeek" || pathname.starts_with("/zipeek/"))
}

#[cfg(test)]
mod tests {
    use super::desktop_download_available;

    #[test]
    fn desktop_download_requires_official_pages_location() {
        let cases = [
            (false, "https:", "jozefpodlecki.dev", "", "/zipeek/", true),
            (false, "https:", "jozefpodlecki.dev", "", "/zipeek", true),
            (false, "https:", "jozefpodlecki.dev", "443", "/zipeek/", true),
            (false, "https:", "jozefpodlecki.dev", "", "/zipeek/onboarding", true),
            (false, "https:", "jozefpodlecki.dev", "8443", "/zipeek/", false),
            (false, "http:", "jozefpodlecki.dev", "", "/zipeek/", false),
            (false, "https:", "jozefpodlecki.dev", "", "/", false),
            (false, "https:", "jozefpodlecki.dev", "", "/zipeek-preview/", false),
            (false, "https:", "jozefpodlecki.dev", "", "/other/zipeek/", false),
            (false, "https:", "jozefpodlecki.dev.example.com", "", "/zipeek/", false),
            (false, "https:", "example.com", "", "/zipeek/", false),
            (false, "http:", "localhost", "8080", "/", false),
            (false, "https:", "localhost", "1420", "/zipeek/", false),
            (false, "http:", "127.0.0.1", "8080", "/zipeek/", false),
            (false, "", "", "", "", false),
            (true, "https:", "jozefpodlecki.dev", "", "/zipeek/", false),
        ];
        for (desktop, protocol, hostname, port, path, expected) in cases {
            assert_eq!(
                desktop_download_available(desktop, protocol, hostname, port, path),
                expected,
                "desktop={desktop}, {protocol}//{hostname}:{port}{path}"
            );
        }
    }
}
