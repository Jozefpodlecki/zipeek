use crate::harness::HarnessResult;
use std::{
    env,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
};

#[derive(Clone, Debug)]
pub struct AndroidConfig {
    pub serial: Option<String>,
    pub server: SocketAddr,
    pub external_server: bool,
    pub appium_script: PathBuf,
    pub appium_home: PathBuf,
    pub node: PathBuf,
    pub java_home: Option<PathBuf>,
    pub chromedriver: Option<PathBuf>,
}

impl AndroidConfig {
    pub fn from_environment() -> HarnessResult<Self> {
        let server =
            env::var("ZIPEEK_APPIUM_ADDRESS").unwrap_or_else(|_| "127.0.0.1:4723".to_owned());
        let server = server
            .parse::<SocketAddr>()
            .map_err(|error| format!("Invalid ZIPEEK_APPIUM_ADDRESS: {error}"))?;
        Self::validate_address(server)?;
        Ok(Self {
            serial: env::var("ZIPEEK_ANDROID_SERIAL").ok(),
            server,
            external_server: env::var("ZIPEEK_APPIUM_EXTERNAL").as_deref() == Ok("1"),
            appium_script: env::var_os("ZIPEEK_APPIUM_SCRIPT")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                        .join("../../target/android-tools/node_modules/appium/build/lib/main.js")
                }),
            appium_home: env::var_os("APPIUM_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                        .join("../../target/android-tools/appium-home")
                }),
            node: env::var_os("ZIPEEK_NODE")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("node")),
            java_home: env::var_os("ZIPEEK_ANDROID_JAVA_HOME").map(PathBuf::from),
            chromedriver: env::var_os("ZIPEEK_ANDROID_CHROMEDRIVER").map(PathBuf::from),
        })
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.server)
    }

    pub fn validate_address(address: SocketAddr) -> HarnessResult<()> {
        if address.ip() != IpAddr::V4(Ipv4Addr::LOCALHOST) || address.port() == 0 {
            return Err("Appium must use 127.0.0.1 and a nonzero port".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn server_is_loopback_only() {
        for address in ["0.0.0.0:4723", "192.168.1.1:4723", "127.0.0.1:0"] {
            assert!(AndroidConfig::validate_address(address.parse().unwrap()).is_err());
        }
        assert!(AndroidConfig::validate_address("127.0.0.1:4723".parse().unwrap()).is_ok());
    }
}
