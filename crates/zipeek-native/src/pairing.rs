use serde::{Deserialize, Serialize};
#[cfg(feature = "paired-speech")]
use sha2::{Digest, Sha256};
use std::net::{Ipv4Addr, SocketAddrV4};
use zipeek_local_tls::PairedClientTls;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairingBundle {
    address: Ipv4Addr,
    port: u16,
    ca_der: Vec<u8>,
    device: String,
    token: String,
}

impl PairingBundle {
    #[cfg(feature = "lan-gateway")]
    pub(crate) fn issue(
        address: SocketAddrV4,
        ca_der: Vec<u8>,
        device: String,
        token: String,
    ) -> Self {
        Self {
            address: *address.ip(),
            port: address.port(),
            ca_der,
            device,
            token,
        }
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > 32768 {
            return Err("Pairing document exceeds its limit".into());
        }
        let value: Self = serde_json::from_slice(bytes).map_err(|_| "Invalid pairing document")?;
        if value.device.len() != 32
            || value.token.len() != 64
            || !value
                .device
                .bytes()
                .chain(value.token.bytes())
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || value.ca_der.len() > 8192
        {
            return Err("Invalid pairing credentials".into());
        }
        PairedClientTls::from_trusted_ca(value.endpoint(), value.ca_der.clone())
            .map_err(|_| "Invalid paired server identity")?;
        Ok(value)
    }

    pub fn endpoint(&self) -> SocketAddrV4 {
        SocketAddrV4::new(self.address, self.port)
    }
    pub fn device(&self) -> &str {
        &self.device
    }
    #[cfg(feature = "paired-speech")]
    pub fn certificate_fingerprint(&self) -> String {
        Sha256::digest(&self.ca_der)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|_| "Could not encode pairing document".into())
    }
    #[cfg(feature = "paired-speech")]
    pub(crate) fn client(&self) -> Result<crate::services::remote::RemoteHttpClient, String> {
        crate::services::remote::RemoteHttpClient::from_trusted_ca(
            self.endpoint(),
            self.ca_der.clone(),
        )
        .map_err(|_| "Invalid paired server identity".into())
    }
    #[cfg(feature = "paired-speech")]
    pub(crate) fn authorization(&self) -> String {
        format!("Bearer {}", self.token)
    }
}
