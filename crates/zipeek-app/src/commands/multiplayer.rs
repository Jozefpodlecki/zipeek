use tauri::{State, command};

use zipeek_native::multiplayer::{NativeMultiplayer, lobby::RoomStatus, network::DiscoveredRoom};

#[command]
pub async fn multiplayer_prepare_room(
    title: String,
    max_players: u8,
    multiplayer: State<'_, NativeMultiplayer>,
) -> Result<RoomStatus, String> {
    multiplayer.prepare_room(title, max_players).await
}

#[command]
pub async fn multiplayer_close_room(
    multiplayer: State<'_, NativeMultiplayer>,
) -> Result<RoomStatus, String> {
    multiplayer.close_room().await
}

#[command]
pub async fn multiplayer_room_status(
    multiplayer: State<'_, NativeMultiplayer>,
) -> Result<RoomStatus, String> {
    multiplayer.status().await
}

#[command]
pub async fn multiplayer_discover_rooms(
    multiplayer: State<'_, NativeMultiplayer>,
) -> Result<Vec<DiscoveredRoom>, String> {
    multiplayer.discover_rooms().await
}

#[command]
pub async fn multiplayer_join_room(
    room: DiscoveredRoom,
    display_name: String,
    multiplayer: State<'_, NativeMultiplayer>,
) -> Result<RoomStatus, String> {
    multiplayer.join_room(room, display_name).await
}
