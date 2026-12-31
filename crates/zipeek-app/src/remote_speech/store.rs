use serde::{Deserialize, Serialize};
use tauri::{Wry, plugin::PluginHandle};

#[derive(Clone)]
pub(super) struct CredentialStore(PluginHandle<Wry>);

#[derive(Deserialize)]
struct BundleResponse {
    bundle: Option<String>,
}

#[derive(Serialize)]
struct StoreRequest<'a> {
    bundle: Option<&'a str>,
}

impl CredentialStore {
    pub fn new(handle: PluginHandle<Wry>) -> Self {
        Self(handle)
    }

    fn read_command(&self, command: &str) -> Result<Option<String>, String> {
        self.0
            .run_mobile_plugin::<BundleResponse>(command, serde_json::json!({}))
            .map(|response| response.bundle)
            .map_err(|_| "Could not read paired speech credentials".into())
    }

    pub fn read(&self) -> Result<Option<String>, String> {
        self.read_command("read")
    }

    pub fn import(&self, provisioned: bool) -> Result<String, String> {
        self.read_command(if provisioned {
            "readProvisioned"
        } else {
            "importDocument"
        })?
        .ok_or_else(|| "No pairing document selected".into())
    }

    pub fn write(&self, bundle: Option<&str>) -> Result<(), String> {
        self.0
            .run_mobile_plugin::<serde_json::Value>("write", StoreRequest { bundle })
            .map(|_| ())
            .map_err(|_| "Could not store paired speech credentials".into())
    }

    pub fn consume_provisioned(&self) -> Result<(), String> {
        self.0
            .run_mobile_plugin::<serde_json::Value>("consumeProvisioned", serde_json::json!({}))
            .map(|_| ())
            .map_err(|_| "Could not remove the temporary pairing document".into())
    }
}
