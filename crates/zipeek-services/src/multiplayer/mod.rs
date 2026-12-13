use crate::{AppServices, ServiceError, tauri::commands};

pub use crate::tauri::commands::{DiscoveredRoom, RoomStatus};

#[derive(Clone, PartialEq)]
pub struct MultiplayerService(pub(crate) AppServices);

impl MultiplayerService {
    pub async fn prepare_room(
        &self,
        title: &str,
        max_players: u8,
    ) -> Result<RoomStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::MultiplayerPrepareRoom>(&commands::PrepareRoom {
                title: title.to_owned(),
                max_players,
            })
            .await?)
    }

    pub async fn discover_rooms(&self) -> Result<Vec<DiscoveredRoom>, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::MultiplayerDiscoverRooms>(&())
            .await?)
    }

    pub async fn join_room(
        &self,
        room: DiscoveredRoom,
        display_name: &str,
    ) -> Result<RoomStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::MultiplayerJoinRoom>(&commands::JoinRoom {
                room,
                display_name: display_name.to_owned(),
            })
            .await?)
    }

    pub async fn close_room(&self) -> Result<RoomStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::MultiplayerCloseRoom>(&())
            .await?)
    }

    pub async fn room_status(&self) -> Result<RoomStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::MultiplayerRoomStatus>(&())
            .await?)
    }
}
