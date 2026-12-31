use crate::runtime::RuntimeKind;
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt, net::Ipv4Addr, num::NonZeroU16};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairedServiceIdentity {
    pub host: RemoteHost,
    pub device: String,
    pub certificate_fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AiProvider {
    Disabled,
    ManagedLocal,
    Remote { host: RemoteHost },
}

impl AiProvider {
    pub const fn default_for(runtime: RuntimeKind) -> Self {
        if runtime.supports_managed_services() {
            Self::ManagedLocal
        } else {
            Self::Disabled
        }
    }

    pub const fn permitted_on(&self, runtime: RuntimeKind) -> bool {
        match self {
            Self::Disabled => true,
            Self::ManagedLocal => runtime.supports_managed_services(),
            Self::Remote { .. } => runtime.permits_remote_ai(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RemoteHostFields")]
pub struct RemoteHost {
    address: Ipv4Addr,
    port: NonZeroU16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RemoteHostFields {
    address: Ipv4Addr,
    port: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteHostError {
    InvalidAddress,
    InvalidPort,
    NonPrivateAddress,
    ZeroPort,
}

impl fmt::Display for RemoteHostError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAddress => formatter.write_str("Enter a valid IPv4 address"),
            Self::InvalidPort => formatter.write_str("Enter a port between 1 and 65535"),
            Self::NonPrivateAddress => {
                formatter.write_str("Remote AI host must use a private IPv4 address")
            }
            Self::ZeroPort => formatter.write_str("Remote AI host port must be nonzero"),
        }
    }
}

impl Error for RemoteHostError {}

impl RemoteHost {
    pub fn parse(address: &str, port: &str) -> Result<Self, RemoteHostError> {
        let address = address
            .trim()
            .parse::<Ipv4Addr>()
            .map_err(|_| RemoteHostError::InvalidAddress)?;
        let port = port
            .trim()
            .parse::<u16>()
            .map_err(|_| RemoteHostError::InvalidPort)?;
        Self::new(address, port)
    }

    pub fn new(address: Ipv4Addr, port: u16) -> Result<Self, RemoteHostError> {
        if !address.is_private() {
            return Err(RemoteHostError::NonPrivateAddress);
        }
        let port = NonZeroU16::new(port).ok_or(RemoteHostError::ZeroPort)?;
        Ok(Self { address, port })
    }

    pub const fn address(&self) -> Ipv4Addr {
        self.address
    }

    pub const fn port(&self) -> u16 {
        self.port.get()
    }

    pub fn https_origin(&self) -> String {
        format!("https://{}:{}", self.address, self.port)
    }
}

impl TryFrom<RemoteHostFields> for RemoteHost {
    type Error = RemoteHostError;

    fn try_from(fields: RemoteHostFields) -> Result<Self, Self::Error> {
        Self::new(fields.address, fields.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_address_is_private_and_https_only() {
        let host = RemoteHost::new(Ipv4Addr::new(192, 168, 1, 123), 8443).unwrap();
        assert_eq!(host.https_origin(), "https://192.168.1.123:8443");
        assert_eq!(host.address(), Ipv4Addr::new(192, 168, 1, 123));
        assert_eq!(host.port(), 8443);
        for address in [
            Ipv4Addr::LOCALHOST,
            Ipv4Addr::UNSPECIFIED,
            Ipv4Addr::new(196, 168, 1, 123),
        ] {
            assert_eq!(
                RemoteHost::new(address, 8443),
                Err(RemoteHostError::NonPrivateAddress)
            );
        }
        assert_eq!(
            RemoteHost::new(Ipv4Addr::new(10, 0, 0, 1), 0),
            Err(RemoteHostError::ZeroPort)
        );
    }

    #[test]
    fn remote_host_input_is_validated_without_implicit_network_defaults() {
        assert_eq!(
            RemoteHost::parse(" 192.168.1.123 ", "8443").unwrap().https_origin(),
            "https://192.168.1.123:8443"
        );
        for address in ["", "https://192.168.1.123", "192.168.1.999", "localhost"] {
            assert_eq!(RemoteHost::parse(address, "8443"), Err(RemoteHostError::InvalidAddress));
        }
        for port in ["", "65536", "-1", "port"] {
            assert_eq!(RemoteHost::parse("192.168.1.123", port), Err(RemoteHostError::InvalidPort));
        }
        assert_eq!(RemoteHost::parse("192.168.1.123", "0"), Err(RemoteHostError::ZeroPort));
        assert_eq!(RemoteHost::parse("8.8.8.8", "8443"), Err(RemoteHostError::NonPrivateAddress));
    }

    #[test]
    fn android_defaults_to_disabled_and_cannot_own_local_services() {
        assert_eq!(AiProvider::default_for(RuntimeKind::Android), AiProvider::Disabled);
        assert_eq!(AiProvider::default_for(RuntimeKind::Browser), AiProvider::Disabled);
        assert_eq!(AiProvider::default_for(RuntimeKind::Desktop), AiProvider::ManagedLocal);
        assert!(!AiProvider::ManagedLocal.permitted_on(RuntimeKind::Android));
        let remote = AiProvider::Remote {
            host: RemoteHost::new(Ipv4Addr::new(10, 0, 0, 1), 8443).unwrap(),
        };
        assert!(remote.permitted_on(RuntimeKind::Android));
        assert!(remote.permitted_on(RuntimeKind::Desktop));
        assert!(!remote.permitted_on(RuntimeKind::Browser));
        assert!(!remote.permitted_on(RuntimeKind::Unknown));
        assert!(!AiProvider::ManagedLocal.permitted_on(RuntimeKind::Unknown));
        assert_eq!(AiProvider::default_for(RuntimeKind::Unknown), AiProvider::Disabled);
    }

    #[cfg(feature = "preferences")]
    #[test]
    fn deserialization_cannot_bypass_host_validation() {
        let host = RemoteHost::new(Ipv4Addr::new(192, 168, 1, 123), 8443).unwrap();
        let encoded = serde_json::to_string(&host).unwrap();
        assert_eq!(serde_json::from_str::<RemoteHost>(&encoded).unwrap(), host);
        for invalid in [
            r#"{"address":"196.168.1.123","port":8443}"#,
            r#"{"address":"192.168.1.123","port":0}"#,
            r#"{"address":"http://192.168.1.123","port":8443}"#,
        ] {
            assert!(serde_json::from_str::<RemoteHost>(invalid).is_err());
        }
    }
}
