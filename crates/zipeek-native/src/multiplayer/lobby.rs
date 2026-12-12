use std::sync::Arc;
use tokio::task::JoinHandle;

use iroh::Endpoint;
use mdns_sd::ServiceDaemon;
use serde::Serialize;
use tokio::sync::Mutex;

use super::network;

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomStatus {
    pub room_id: Option<String>,
    pub title: Option<String>,
    pub max_players: Option<u8>,
    pub discoverable: bool,
    pub connected_players: usize,
}

pub(super) struct RoomNetwork {
    pub endpoint: Endpoint,
    pub daemon: ServiceDaemon,
    pub fullname: String,
    pub listener: JoinHandle<()>,
}

#[derive(Default)]
pub(super) struct RoomState {
    pub status: RoomStatus,
    pub network: Option<RoomNetwork>,
    pub players: Vec<String>,
    pub client: Option<(Endpoint, String)>,
}

#[derive(Clone, Default)]
pub struct NativeMultiplayer {
    pub(super) state: Arc<Mutex<RoomState>>,
    operations: Arc<Mutex<()>>,
}

impl NativeMultiplayer {
    pub async fn prepare_room(&self, title: String, max_players: u8) -> Result<RoomStatus, String> {
        let title = title.trim().to_string();
        if title.is_empty() || title.chars().count() > 64 || title.chars().any(char::is_control) {
            return Err("Room title must contain 1 to 64 printable characters".into());
        }
        if !(2..=8).contains(&max_players) {
            return Err("Room capacity must be between 2 and 8 players".into());
        }
        let _operation = self.operations.lock().await;
        if self.state.lock().await.status.room_id.is_some() {
            return Err("Close the existing room before creating another".into());
        }
        let room_id = format!("room-{:032x}", rand::random::<u128>());
        let status = RoomStatus {
            room_id: Some(room_id.clone()),
            title: Some(title.clone()),
            max_players: Some(max_players),
            discoverable: false,
            connected_players: 1,
        };
        let network = network::host(self.state.clone(), &room_id, &title, max_players).await?;
        let mut state = self.state.lock().await;
        state.status = RoomStatus {
            discoverable: true,
            ..status
        };
        state.network = Some(network);
        Ok(state.status.clone())
    }

    pub async fn close_room(&self) -> Result<RoomStatus, String> {
        let _operation = self.operations.lock().await;
        let mut state = self.state.lock().await;
        let old_network = state.network.take();
        let old_client = state.client.take();
        state.players.clear();
        state.status = RoomStatus::default();
        let status = state.status.clone();
        drop(state);
        if let Some(network) = old_network {
            network.listener.abort();
            let _ = network.daemon.unregister(&network.fullname);
            let _ = network.daemon.shutdown();
            network.endpoint.close().await;
        }
        if let Some((client, _)) = old_client {
            client.close().await;
        }
        Ok(status)
    }

    pub async fn status(&self) -> Result<RoomStatus, String> {
        Ok(self.state.lock().await.status.clone())
    }

    pub async fn discover_rooms(&self) -> Result<Vec<network::DiscoveredRoom>, String> {
        network::discover().await
    }

    pub async fn join_room(
        &self,
        room: network::DiscoveredRoom,
        name: String,
    ) -> Result<RoomStatus, String> {
        if name.trim().is_empty() || name.chars().count() > 32 || name.chars().any(char::is_control)
        {
            return Err("Invalid player name".into());
        }
        let _operation = self.operations.lock().await;
        if self.state.lock().await.status.room_id.is_some() {
            return Err("Leave the current room before joining another".into());
        }
        let (endpoint, player_id) = network::join(self.state.clone(), &room, &name).await?;
        let mut state = self.state.lock().await;
        state.status = RoomStatus {
            room_id: Some(room.room_id),
            title: Some(room.title),
            max_players: Some(room.max_players),
            discoverable: false,
            connected_players: 1,
        };
        state.client = Some((endpoint, player_id));
        Ok(state.status.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn invalid_room_settings_are_rejected_without_binding_a_socket() {
        let lobby = NativeMultiplayer::default();
        assert!(lobby.prepare_room(String::new(), 2).await.is_err());
        assert!(lobby.prepare_room("Room".into(), 1).await.is_err());
        assert!(lobby.prepare_room("Room".into(), 9).await.is_err());
        assert!(lobby.status().await.unwrap().room_id.is_none());
    }
}
