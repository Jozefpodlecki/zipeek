use tauri::{State, command};

use super::error::CommandError;
use crate::readiness::HostReadiness;

#[command]
pub async fn load(state: State<'_, HostReadiness>) -> Result<(), CommandError> {
    state.wait().await.map_err(CommandError::from)
}
