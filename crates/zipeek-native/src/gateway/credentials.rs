use std::collections::HashMap;
use std::fmt::{self, Display, Formatter};

use rand::{TryRng, rngs::SysRng};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

const MAX_DEVICES: usize = 64;
const TOKEN_BYTES: usize = 32;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DeviceId(u128);

impl DeviceId {
    pub fn parse(value: &str) -> Option<Self> {
        (value.len() == 32)
            .then(|| u128::from_str_radix(value, 16).ok())
            .flatten()
            .map(Self)
    }
}

impl Display for DeviceId {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:032x}", self.0)
    }
}

#[derive(Serialize, Deserialize)]
struct GrantRecord {
    device: String,
    digest: Vec<u8>,
}

struct PairingToken([u8; TOKEN_BYTES]);

impl PairingToken {
    fn generate() -> Result<Self, GatewayCredentialError> {
        let mut bytes = [0; TOKEN_BYTES];
        SysRng
            .try_fill_bytes(&mut bytes)
            .map_err(|_| GatewayCredentialError::Entropy)?;
        Ok(Self(bytes))
    }

    fn parse_authorization(header: &str) -> Option<Self> {
        let (scheme, token) = header.split_once(' ')?;
        if !scheme.eq_ignore_ascii_case("Bearer") || token.len() != TOKEN_BYTES * 2 {
            return None;
        }
        let mut bytes = [0; TOKEN_BYTES];
        for (byte, digits) in bytes.iter_mut().zip(token.as_bytes().chunks_exact(2)) {
            *byte = hex_digit(digits[0])? << 4 | hex_digit(digits[1])?;
        }
        Some(Self(bytes))
    }

    fn encode(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    fn digest(&self) -> TokenDigest {
        let hash = Sha256::digest(self.0);
        let mut bytes = [0; TOKEN_BYTES];
        bytes.copy_from_slice(&hash);
        TokenDigest(bytes)
    }
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

#[derive(Eq, Hash, PartialEq)]
struct TokenDigest([u8; TOKEN_BYTES]);

pub struct IssuedCredential {
    id: DeviceId,
    token: PairingToken,
}

impl IssuedCredential {
    pub const fn device_id(&self) -> DeviceId {
        self.id
    }

    pub fn into_token(self) -> String {
        self.token.encode()
    }
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum GatewayCredentialError {
    #[error("Gateway device capacity reached")]
    Capacity,
    #[error("Secure randomness unavailable for gateway credentials")]
    Entropy,
    #[error("Gateway credential collision; retry issuance")]
    Collision,
}

#[derive(Default)]
pub struct GatewayCredentials(HashMap<TokenDigest, DeviceId>);

impl GatewayCredentials {
    pub(super) fn decode(bytes: &[u8]) -> Result<Self, String> {
        let records: Vec<GrantRecord> =
            serde_json::from_slice(bytes).map_err(|_| "Invalid gateway grants")?;
        if records.len() > MAX_DEVICES {
            return Err("Too many gateway grants".into());
        }
        let mut result = Self::default();
        for record in records {
            let device = DeviceId::parse(&record.device).ok_or("Invalid gateway device")?;
            let digest = TokenDigest(
                record
                    .digest
                    .try_into()
                    .map_err(|_| "Invalid gateway digest")?,
            );
            if result.0.values().any(|existing| *existing == device)
                || result.0.insert(digest, device).is_some()
            {
                return Err("Duplicate gateway grant".into());
            }
        }
        Ok(result)
    }

    pub(super) fn encode(&self) -> Result<Vec<u8>, String> {
        let mut records = self
            .0
            .iter()
            .map(|(digest, device)| GrantRecord {
                device: device.to_string(),
                digest: digest.0.to_vec(),
            })
            .collect::<Vec<_>>();
        records.sort_by(|left, right| left.device.cmp(&right.device));
        serde_json::to_vec(&records).map_err(|_| "Could not encode gateway grants".into())
    }

    pub fn devices(&self) -> Vec<DeviceId> {
        let mut devices = self.0.values().copied().collect::<Vec<_>>();
        devices.sort_by_key(|device| device.0);
        devices
    }
    pub fn issue(&mut self) -> Result<IssuedCredential, GatewayCredentialError> {
        if self.0.len() >= MAX_DEVICES {
            return Err(GatewayCredentialError::Capacity);
        }
        let mut bytes = [0; 16];
        SysRng
            .try_fill_bytes(&mut bytes)
            .map_err(|_| GatewayCredentialError::Entropy)?;
        let id = DeviceId(u128::from_be_bytes(bytes));
        let token = PairingToken::generate()?;
        let digest = token.digest();
        if self.0.contains_key(&digest) || self.0.values().any(|existing| *existing == id) {
            return Err(GatewayCredentialError::Collision);
        }
        self.0.insert(digest, id);
        Ok(IssuedCredential { id, token })
    }

    pub fn authenticate(&self, authorization: &str) -> Option<DeviceId> {
        let digest = PairingToken::parse_authorization(authorization)?.digest();
        self.0.get(&digest).copied()
    }

    pub fn revoke(&mut self, device: DeviceId) -> bool {
        let before = self.device_count();
        self.0.retain(|_, existing| *existing != device);
        self.device_count() != before
    }

    pub fn revoke_all(&mut self) {
        self.0.clear();
    }

    pub fn device_count(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_are_independent_and_revocable() {
        let mut registry = GatewayCredentials::default();
        let first = registry.issue().unwrap();
        let first_id = first.device_id();
        let first_header = format!("Bearer {}", first.into_token());
        let second = registry.issue().unwrap();
        let second_id = second.device_id();
        let second_header = format!("Bearer {}", second.into_token());
        assert_ne!(first_id, second_id);
        assert!(first_header != second_header);
        assert_eq!(registry.authenticate(&first_header), Some(first_id));
        assert_eq!(registry.authenticate(&second_header), Some(second_id));
        assert!(registry.revoke(first_id));
        assert!(!registry.revoke(first_id));
        assert_eq!(registry.authenticate(&first_header), None);
        assert_eq!(registry.authenticate(&second_header), Some(second_id));
        registry.revoke_all();
        assert_eq!(registry.authenticate(&second_header), None);
        assert_eq!(registry.device_count(), 0);
    }

    #[test]
    fn rejects_missing_malformed_and_unknown_credentials() {
        let mut registry = GatewayCredentials::default();
        let credential = registry.issue().unwrap();
        let id = credential.device_id();
        let token = credential.into_token();
        for invalid in [
            String::new(),
            token.clone(),
            format!("Basic {token}"),
            format!("Bearer  {token}"),
            format!("Bearer {token}\n"),
            format!("Bearer {token}, {token}"),
            format!("Bearer {}", "z".repeat(64)),
            format!("Bearer {}", "0".repeat(65)),
        ] {
            assert_eq!(registry.authenticate(&invalid), None);
        }
        let mut different = token.clone();
        different.replace_range(..1, if token.starts_with('0') { "1" } else { "0" });
        assert_eq!(registry.authenticate(&format!("Bearer {different}")), None);
        assert_eq!(registry.authenticate(&format!("bearer {token}")), Some(id));
        assert_eq!(
            GatewayCredentials::default().authenticate(&format!("Bearer {token}")),
            None
        );
    }

    #[test]
    fn capacity_is_bounded_and_revocation_frees_a_slot() {
        let mut registry = GatewayCredentials::default();
        let first = registry.issue().unwrap().device_id();
        for _ in 1..MAX_DEVICES {
            registry.issue().unwrap();
        }
        assert_eq!(registry.device_count(), MAX_DEVICES);
        assert!(matches!(
            registry.issue(),
            Err(GatewayCredentialError::Capacity)
        ));
        assert!(registry.revoke(first));
        assert!(registry.issue().is_ok());
    }
}
