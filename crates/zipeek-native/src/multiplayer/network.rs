use iroh::endpoint::Connection;
use std::{
    collections::BTreeMap,
    net::{IpAddr, SocketAddr},
    str::FromStr,
    sync::Arc,
    time::{Duration, Instant},
};

use iroh::{Endpoint, EndpointAddr, PublicKey, endpoint::presets};
use mdns_sd::{ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use super::{
    lobby::{RoomNetwork, RoomState},
    protocol::{self, LobbyMessage},
};

const SERVICE_TYPE: &str = "_zipeek-game._udp.local.";
const ALPN: &[u8] = b"zipeek-lobby/1";
const MAX_PEERS: usize = 8;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscoveredRoom {
    pub room_id: String,
    pub title: String,
    pub max_players: u8,
    pub endpoint_id: String,
    pub addresses: Vec<String>,
}

fn service_addresses(info: &ResolvedService) -> Vec<String> {
    info.get_addresses_v4()
        .into_iter()
        .map(|ip| SocketAddr::new(IpAddr::V4(ip), info.get_port()).to_string())
        .collect()
}

fn room_from_service(info: &ResolvedService) -> Option<DiscoveredRoom> {
    let room_id = info.get_property_val_str("room")?.to_owned();
    let endpoint_id = info.get_property_val_str("endpoint")?.to_owned();
    let title = info.get_property_val_str("title")?.to_owned();
    let max_players = info.get_property_val_str("max")?.parse().ok()?;
    let addresses = service_addresses(info);
    if !valid_room_id(&room_id)
        || endpoint_id.parse::<PublicKey>().is_err()
        || title.is_empty()
        || title.chars().count() > 64
        || !(2..=8).contains(&max_players)
        || addresses.is_empty()
    {
        return None;
    }
    Some(DiscoveredRoom {
        room_id,
        title,
        max_players,
        endpoint_id,
        addresses,
    })
}

fn permitted_lan_address(socket: SocketAddr) -> bool {
    if socket.port() == 0 {
        return false;
    }
    match socket.ip() {
        IpAddr::V4(ip) => ip.is_private() || ip.is_link_local() || ip.is_loopback(),
        IpAddr::V6(ip) => ip.is_unique_local() || ip.is_unicast_link_local() || ip.is_loopback(),
    }
}

fn valid_room_id(room: &str) -> bool {
    room.starts_with("room-")
        && room.len() == 37
        && room.as_bytes()[5..]
            .iter()
            .copied()
            .all(|byte| byte.is_ascii_hexdigit())
}

pub async fn discover() -> Result<Vec<DiscoveredRoom>, String> {
    tokio::task::spawn_blocking(|| {
        let daemon = ServiceDaemon::new().map_err(|error| error.to_string())?;
        let events = daemon
            .browse(SERVICE_TYPE)
            .map_err(|error| error.to_string())?;
        let mut rooms = BTreeMap::new();
        let deadline = Instant::now() + Duration::from_millis(1500);
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            match events.recv_timeout(remaining) {
                Ok(ServiceEvent::ServiceResolved(service)) => {
                    if let Some(room) = room_from_service(&service) {
                        rooms.insert(room.room_id.clone(), room);
                    }
                }
                Ok(ServiceEvent::ServiceRemoved(_, fullname)) => {
                    rooms.retain(|_, room: &mut DiscoveredRoom| {
                        !fullname.starts_with(&room.room_id)
                    });
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        let _ = daemon.shutdown();
        Ok::<_, String>(rooms.into_values().collect())
    })
    .await
    .map_err(|error| error.to_string())?
}

pub(super) async fn host(
    state: Arc<Mutex<RoomState>>,
    room_id: &str,
    title: &str,
    max_players: u8,
) -> Result<RoomNetwork, String> {
    let endpoint = Endpoint::builder(presets::Minimal)
        .relay_mode(iroh::RelayMode::Disabled)
        .alpns(vec![ALPN.to_vec()])
        .bind()
        .await
        .map_err(|error| error.to_string())?;
    let port = endpoint
        .bound_sockets()
        .iter()
        .find(|address| address.is_ipv4())
        .map(SocketAddr::port)
        .ok_or("No IPv4 listener available")?;
    let mdns = ServiceDaemon::new().map_err(|error| error.to_string())?;
    let endpoint_id = endpoint.id().to_string();
    let capacity = max_players.to_string();
    let properties = [
        ("room", room_id),
        ("title", title),
        ("endpoint", endpoint_id.as_str()),
        ("max", capacity.as_str()),
    ];
    let info = ServiceInfo::new(
        SERVICE_TYPE,
        room_id,
        &format!("{}.local.", room_id),
        "",
        port,
        &properties[..],
    )
    .map_err(|error| error.to_string())?
    .enable_addr_auto();
    let fullname = info.get_fullname().to_owned();
    mdns.register(info).map_err(|error| error.to_string())?;
    let listener_endpoint = endpoint.clone();
    let listener = tokio::spawn(async move {
        while let Some(incoming) = listener_endpoint.accept().await {
            let state = state.clone();
            tokio::spawn(async move {
                if let Ok(Ok(connection)) =
                    tokio::time::timeout(Duration::from_secs(10), incoming).await
                {
                    let _ = tokio::time::timeout(
                        Duration::from_secs(10),
                        handle_guest(state, connection),
                    )
                    .await;
                }
            });
        }
    });
    Ok(RoomNetwork {
        endpoint,
        daemon: mdns,
        fullname,
        listener,
    })
}

async fn handle_guest(state: Arc<Mutex<RoomState>>, connection: Connection) -> Result<(), String> {
    let peer_id = connection.remote_id().to_string();
    let (mut tx, mut rx) = connection
        .accept_bi()
        .await
        .map_err(|error| error.to_string())?;
    let raw = rx
        .read_to_end(4096)
        .await
        .map_err(|error| error.to_string())?;
    let response = match protocol::decode(&raw)? {
        LobbyMessage::Join {
            room_id,
            display_name: _,
        } => {
            let mut lobby = state.lock().await;
            if lobby.status.room_id.as_deref() != Some(&room_id) {
                LobbyMessage::Reject {
                    reason: "Unknown room".into(),
                }
            } else if lobby.players.len() + 1
                >= usize::from(lobby.status.max_players.unwrap_or(2)).min(MAX_PEERS)
            {
                LobbyMessage::Reject {
                    reason: "Room full".into(),
                }
            } else if lobby.players.contains(&peer_id) {
                LobbyMessage::Reject {
                    reason: "Already joined".into(),
                }
            } else {
                lobby.players.push(peer_id.clone());
                lobby.status.connected_players = lobby.players.len() + 1;
                LobbyMessage::Welcome {
                    room_id,
                    player_id: peer_id.clone(),
                }
            }
        }
        _ => LobbyMessage::Reject {
            reason: "Expected join message".into(),
        },
    };
    let accepted = matches!(response, LobbyMessage::Welcome { .. });
    tx.write_all(&protocol::encode(&response)?)
        .await
        .map_err(|error| error.to_string())?;
    tx.finish().map_err(|error| error.to_string())?;
    if accepted {
        let joined_room_id = match &response {
            LobbyMessage::Welcome { room_id, .. } => room_id.clone(),
            _ => unreachable!(),
        };
        connection.closed().await;
        let mut lobby = state.lock().await;
        if lobby.status.room_id.as_deref() == Some(joined_room_id.as_str()) {
            lobby.players.retain(|id| id != &peer_id);
            lobby.status.connected_players = lobby.players.len() + 1;
        }
    } else {
        connection.close(0u8.into(), b"rejected");
    }
    Ok(())
}

pub(super) async fn join(
    state: Arc<Mutex<RoomState>>,
    room: &DiscoveredRoom,
    name: &str,
) -> Result<(Endpoint, String), String> {
    if !valid_room_id(&room.room_id) || !(2..=8).contains(&room.max_players) {
        return Err("Invalid room descriptor".into());
    }
    let id = PublicKey::from_str(&room.endpoint_id).map_err(|error| error.to_string())?;
    let mut address = EndpointAddr::new(id);
    if room.addresses.len() > 16 {
        return Err("Too many room addresses".into());
    }
    for raw in &room.addresses {
        let socket: SocketAddr = raw.parse().map_err(|_| "Invalid LAN room address")?;
        if !permitted_lan_address(socket) {
            return Err("Invalid LAN room address".into());
        }
        address = address.with_ip_addr(socket);
    }
    if address.is_empty() {
        return Err("Room has no LAN addresses".into());
    }
    let endpoint = Endpoint::builder(presets::Minimal)
        .relay_mode(iroh::RelayMode::Disabled)
        .bind()
        .await
        .map_err(|error| error.to_string())?;
    let result = tokio::time::timeout(Duration::from_secs(10), async {
        let connection = endpoint
            .connect(address, ALPN)
            .await
            .map_err(|error| error.to_string())?;
        let (mut tx, mut rx) = connection
            .open_bi()
            .await
            .map_err(|error| error.to_string())?;
        tx.write_all(&protocol::encode(&LobbyMessage::Join {
            room_id: room.room_id.clone(),
            display_name: name.to_owned(),
        })?)
        .await
        .map_err(|error| error.to_string())?;
        tx.finish().map_err(|error| error.to_string())?;
        let response = protocol::decode(
            &rx.read_to_end(4096)
                .await
                .map_err(|error| error.to_string())?,
        )?;
        match response {
            LobbyMessage::Welcome { room_id, player_id } if room_id == room.room_id => {
                Ok((connection, player_id))
            }
            LobbyMessage::Reject { reason } => Err(reason),
            _ => Err("Unexpected lobby response".into()),
        }
    })
    .await
    .map_err(|_| "LAN connection timed out")?;
    match result {
        Ok((connection, player_id)) => {
            let room_id = room.room_id.clone();
            tokio::spawn(async move {
                connection.closed().await;
                let mut lobby = state.lock().await;
                if lobby.network.is_none() && lobby.status.room_id.as_deref() == Some(&room_id) {
                    lobby.status = Default::default();
                    let endpoint = lobby.client.take().map(|(endpoint, _)| endpoint);
                    drop(lobby);
                    if let Some(endpoint) = endpoint {
                        endpoint.close().await;
                    }
                }
            });
            Ok((endpoint, player_id))
        }
        Err(error) => {
            endpoint.close().await;
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_room_descriptor() {
        assert!(!valid_room_id("room-1"));
        assert!(valid_room_id("room-0123456789abcdef0123456789abcdef"));
        assert!(permitted_lan_address("192.168.1.20:40000".parse().unwrap()));
        assert!(!permitted_lan_address("8.8.8.8:40000".parse().unwrap()));
        assert!(!permitted_lan_address("0.0.0.0:40000".parse().unwrap()));
    }
}
