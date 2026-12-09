use js_sys::{Array, Function, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Navigator;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OperatingSystem {
    Windows,
    MacOs,
    Ios,
    Android,
    ChromeOs,
    Linux,
    Unknown,
}

impl OperatingSystem {
    fn parse(platform: &str, ua: &str) -> Self {
        match platform {
            "Windows" => Self::Windows,
            "macOS" => Self::MacOs,
            "iOS" => Self::Ios,
            "Android" => Self::Android,
            "Chrome OS" => Self::ChromeOs,
            "Linux" => Self::Linux,
            _ if ua.contains("Android") => Self::Android,
            _ if ua.contains("iPhone") || ua.contains("iPad") || ua.contains("iPod") => Self::Ios,
            _ if ua.contains("Windows NT") => Self::Windows,
            _ if ua.contains("CrOS") => Self::ChromeOs,
            _ if ua.contains("Macintosh") || ua.contains("Mac OS X") => Self::MacOs,
            _ if ua.contains("Linux") => Self::Linux,
            _ => Self::Unknown,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
            Self::Ios => "iOS / iPadOS",
            Self::Android => "Android",
            Self::ChromeOs => "ChromeOS",
            Self::Linux => "Linux",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Architecture {
    X86,
    X86_64,
    Arm,
    Arm64,
    Unknown,
}

impl Architecture {
    fn parse(architecture: &str, bitness: &str, ua: &str) -> Self {
        match (architecture, bitness) {
            ("x86", "64") | ("x86_64", _) => Self::X86_64,
            ("x86", "32") => Self::X86,
            ("arm", "64") | ("arm64" | "aarch64", _) => Self::Arm64,
            ("arm", "32") => Self::Arm,
            _ if ua.contains("aarch64") || ua.contains("arm64") => Self::Arm64,
            _ if ua.contains("x86_64") || ua.contains("Win64; x64") || ua.contains("WOW64") => {
                Self::X86_64
            }
            _ if ua.contains("i686") || ua.contains("i386") => Self::X86,
            _ if ua.contains("armv7") => Self::Arm,
            _ => Self::Unknown,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::X86 => "x86",
            Self::X86_64 => "x86-64",
            Self::Arm => "ARM",
            Self::Arm64 => "ARM64",
            Self::Unknown => "Not reported",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BrowserFamily {
    Edge,
    Opera,
    Firefox,
    Safari,
    Chrome,
    Chromium,
    AndroidWebView,
    SamsungInternet,
    Unknown,
}

impl BrowserFamily {
    fn label(self) -> &'static str {
        match self {
            Self::Edge => "Microsoft Edge",
            Self::Opera => "Opera",
            Self::Firefox => "Firefox",
            Self::Safari => "Safari",
            Self::Chrome => "Google Chrome",
            Self::Chromium => "Chromium",
            Self::AndroidWebView => "Android WebView",
            Self::SamsungInternet => "Samsung Internet",
            Self::Unknown => "Unknown browser",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IdentitySource {
    ClientHints,
    UserAgent,
    Unknown,
}

impl IdentitySource {
    fn label(self) -> &'static str {
        match self {
            Self::ClientHints => "client hints",
            Self::UserAgent => "user agent",
            Self::Unknown => "unavailable",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BrowserIdentity {
    family: BrowserFamily,
    version: Option<String>,
    source: IdentitySource,
}

impl BrowserIdentity {
    fn from_user_agent(ua: &str) -> Self {
        for (family, token) in [
            (BrowserFamily::Edge, "EdgiOS/"),
            (BrowserFamily::Edge, "EdgA/"),
            (BrowserFamily::Edge, "Edg/"),
            (BrowserFamily::Edge, "Edge/"),
            (BrowserFamily::Opera, "OPR/"),
            (BrowserFamily::Opera, "OPT/"),
            (BrowserFamily::SamsungInternet, "SamsungBrowser/"),
            (BrowserFamily::Firefox, "FxiOS/"),
            (BrowserFamily::Firefox, "Firefox/"),
            (BrowserFamily::Chrome, "CriOS/"),
            (
                if ua.contains("; wv)") || ua.contains("; wv;") {
                    BrowserFamily::AndroidWebView
                } else {
                    BrowserFamily::Chromium
                },
                "Chrome/",
            ),
            (BrowserFamily::Chromium, "Chromium/"),
        ] {
            if let Some(version) = token_version(ua, token) {
                return Self {
                    family,
                    version: Some(version),
                    source: IdentitySource::UserAgent,
                };
            }
        }
        if ua.contains("Safari/")
            && let Some(version) = token_version(ua, "Version/")
        {
            return Self {
                family: BrowserFamily::Safari,
                version: Some(version),
                source: IdentitySource::UserAgent,
            };
        }
        Self {
            family: BrowserFamily::Unknown,
            version: None,
            source: IdentitySource::Unknown,
        }
    }

    fn from_brands(brands: &[Brand], ua: &str) -> Self {
        let fallback = Self::from_user_agent(ua);
        for (name, family) in [
            ("Microsoft Edge", BrowserFamily::Edge),
            ("Opera", BrowserFamily::Opera),
            ("Samsung Internet", BrowserFamily::SamsungInternet),
            ("Android WebView", BrowserFamily::AndroidWebView),
            ("Google Chrome", BrowserFamily::Chrome),
        ] {
            if let Some(brand) = brands.iter().find(|brand| brand.name == name) {
                return Self {
                    family,
                    version: Some(brand.version.clone()),
                    source: IdentitySource::ClientHints,
                };
            }
        }
        if fallback.family == BrowserFamily::Unknown || fallback.family == BrowserFamily::Chromium {
            if let Some(brand) = brands.iter().find(|brand| brand.name == "Chromium") {
                return Self {
                    family: BrowserFamily::Chromium,
                    version: Some(brand.version.clone()),
                    source: IdentitySource::ClientHints,
                };
            }
        }
        fallback
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Brand {
    name: String,
    version: String,
}

fn token_version(ua: &str, token: &str) -> Option<String> {
    let (_, tail) = ua.split_once(token)?;
    let version: String = tail
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    (!version.is_empty()).then_some(version)
}

fn property(object: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(object, &JsValue::from_str(name)).ok()
}

fn string_property(object: &JsValue, name: &str) -> String {
    property(object, name)
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

fn brands(object: &JsValue, name: &str) -> Vec<Brand> {
    let Some(values) = property(object, name).filter(Array::is_array) else {
        return Vec::new();
    };
    Array::from(&values)
        .iter()
        .filter_map(|value| {
            let name = string_property(&value, "brand");
            let version = string_property(&value, "version");
            if name.is_empty() || version.is_empty() {
                return None;
            }
            Some(Brand { name, version })
        })
        .collect()
}

async fn high_entropy(data: &JsValue) -> Option<JsValue> {
    let method: Function = property(data, "getHighEntropyValues")?.dyn_into().ok()?;
    let keys = Array::new();
    for key in [
        "architecture",
        "bitness",
        "fullVersionList",
        "platformVersion",
    ] {
        keys.push(&JsValue::from_str(key));
    }
    let result = method.call1(data, keys.as_ref()).ok()?;
    JsFuture::from(Promise::resolve(&result)).await.ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeIdentity {
    os: OperatingSystem,
    architecture: Architecture,
    browser: BrowserIdentity,
    desktop: bool,
    os_source: IdentitySource,
    architecture_source: IdentitySource,
    platform_version: String,
    brands: Vec<Brand>,
}

impl RuntimeIdentity {
    pub async fn collect(navigator: &Navigator, ua: &str, desktop: bool) -> Self {
        let data = property(navigator.as_ref(), "userAgentData")
            .filter(|value| !value.is_null() && !value.is_undefined());
        let platform = data
            .as_ref()
            .map(|value| string_property(value, "platform"))
            .unwrap_or_default();
        let mut brands = data
            .as_ref()
            .map(|value| brands(value, "brands"))
            .unwrap_or_default();
        let high = if let Some(data) = data.as_ref() {
            high_entropy(data).await
        } else {
            None
        };
        let mut architecture = String::new();
        let mut bitness = String::new();
        let mut platform_version = String::new();
        if let Some(high) = high.as_ref() {
            let full = self::brands(high, "fullVersionList");
            if !full.is_empty() {
                brands = full;
            }
            architecture = string_property(high, "architecture");
            bitness = string_property(high, "bitness");
            platform_version = string_property(high, "platformVersion");
        }
        let os = OperatingSystem::parse(&platform, "");
        let (os, os_source) = if os == OperatingSystem::Unknown {
            let os = OperatingSystem::parse("", ua);
            (
                os,
                if os == OperatingSystem::Unknown {
                    IdentitySource::Unknown
                } else {
                    IdentitySource::UserAgent
                },
            )
        } else {
            (os, IdentitySource::ClientHints)
        };
        let arch = Architecture::parse(&architecture, &bitness, "");
        let (architecture, architecture_source) = if arch == Architecture::Unknown {
            let arch = Architecture::parse("", "", ua);
            (
                arch,
                if arch == Architecture::Unknown {
                    IdentitySource::Unknown
                } else {
                    IdentitySource::UserAgent
                },
            )
        } else {
            (arch, IdentitySource::ClientHints)
        };
        Self {
            os,
            architecture,
            browser: BrowserIdentity::from_brands(&brands, ua),
            desktop,
            os_source,
            architecture_source,
            platform_version,
            brands,
        }
    }

    pub fn operating_system(&self) -> &'static str {
        self.os.label()
    }

    pub fn architecture(&self) -> &'static str {
        self.architecture.label()
    }

    pub fn browser(&self) -> String {
        let family = self.browser.family.label();
        match &self.browser.version {
            Some(version) => format!("{family} {version}"),
            None => family.to_owned(),
        }
    }

    pub fn host(&self) -> &'static str {
        if self.desktop {
            "Desktop WebView"
        } else {
            "Web application"
        }
    }

    pub fn raw_details(&self) -> String {
        let brands = self
            .brands
            .iter()
            .map(|brand| format!("{} {}", brand.name, brand.version))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "OS source: {}\nArchitecture source: {}\nBrowser source: {}\nReported platform version: {}\nClient hint brands: {}",
            self.os_source.label(),
            self.architecture_source.label(),
            self.browser.source.label(),
            if self.platform_version.is_empty() {
                "Unavailable"
            } else {
                &self.platform_version
            },
            if brands.is_empty() {
                "Unavailable"
            } else {
                &brands
            }
        )
    }
}
