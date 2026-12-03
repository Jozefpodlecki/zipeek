use std::collections::BTreeMap;

use super::{identity::TabId, protocol::TabMessage};

const PEER_TIMEOUT_MS: i64 = 7_000;
const MAX_PEERS: usize = 32;

#[derive(Default)]
pub(super) struct PeerRegistry {
    peers: BTreeMap<TabId, i64>,
}

impl PeerRegistry {
    pub(super) fn observe(&mut self, message: TabMessage, now_ms: i64) {
        match message {
            TabMessage::Hello(id) | TabMessage::Alive(id) => {
                if self.peers.contains_key(&id) || self.peers.len() < MAX_PEERS {
                    self.peers.insert(id, now_ms);
                }
            }
            TabMessage::Goodbye(id) => {
                self.peers.remove(&id);
            }
        }
    }

    pub(super) fn expire(&mut self, now_ms: i64) {
        self.peers.retain(|_, last_seen| {
            now_ms.saturating_sub(*last_seen) < PEER_TIMEOUT_MS && *last_seen <= now_ms
        });
    }

    pub(super) fn has_peers(&self) -> bool {
        !self.peers.is_empty()
    }
}

