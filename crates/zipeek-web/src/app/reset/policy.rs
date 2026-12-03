pub const RESET_HASH: &str = "#/reset-app";
pub const CONFIRMATION_KEY: &str = "zipeek.reset.confirmed";

pub fn owns_storage_key(key: &str) -> bool {
    key.starts_with("zipeek.") || key == "RUST_LOG"
}

pub fn owns_private_entry(name: &str) -> bool {
    name.starts_with("zipeek-") || name.starts_with("zipeek.")
}

