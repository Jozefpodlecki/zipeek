  use serde::{Deserialize, Serialize};

  const MAX_MESSAGE_BYTES: usize = 4096;
  const MAX_NAME_CHARS: usize = 32;

  #[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
  #[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
  pub enum LobbyMessage {
      Join {
          room_id: String,
          display_name: String,
      },
      Welcome {
          room_id: String,
          player_id: String,
      },
      Reject {
          reason: String,
      },
      Leave {
          room_id: String,
          player_id: String,
      },
      Ready {
          room_id: String,
          player_id: String,
          ready: bool,
      },
  }

  fn identifier(value: &str) -> bool {
      !value.is_empty()
          && value.len() <= 64
          && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
  }

  fn printable(value: &str, max_chars: usize) -> bool {
      !value.trim().is_empty()
          && value.chars().count() <= max_chars
          && !value.chars().any(char::is_control)
  }

  impl LobbyMessage {
      fn valid(&self) -> bool {
          match self {
              Self::Join { room_id, display_name } => {
                  identifier(room_id) && printable(display_name, MAX_NAME_CHARS)
              }
              Self::Welcome { room_id, player_id }
              | Self::Leave { room_id, player_id }
              | Self::Ready { room_id, player_id, .. } => {
                  identifier(room_id) && identifier(player_id)
              }
              Self::Reject { reason } => printable(reason, 128),
          }
      }
  }

  pub fn encode(message: &LobbyMessage) -> Result<Vec<u8>, String> {
      if !message.valid() {
          return Err("Invalid multiplayer message".into());
      }
      let bytes = serde_json::to_vec(message).map_err(|error| error.to_string())?;
      if bytes.len() > MAX_MESSAGE_BYTES {
          return Err("Multiplayer message exceeds size limit".into());
      }
      Ok(bytes)
  }

  pub fn decode(bytes: &[u8]) -> Result<LobbyMessage, String> {
      if bytes.len() > MAX_MESSAGE_BYTES {
          return Err("Multiplayer message exceeds size limit".into());
      }
      let message: LobbyMessage =
          serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
      if !message.valid() {
          return Err("Invalid multiplayer message".into());
      }
      Ok(message)
  }

  #[cfg(test)]
  mod tests {
      use super::*;

      #[test]
      fn messages_round_trip() {
          let messages = [
              LobbyMessage::Join {
                  room_id: "room-123".into(),
                  display_name: "Player 一".into(),
              },
              LobbyMessage::Welcome {
                  room_id: "room-123".into(),
                  player_id: "peer-1".into(),
              },
              LobbyMessage::Reject {
                  reason: "Room full".into(),
              },
              LobbyMessage::Leave {
                  room_id: "room-123".into(),
                  player_id: "peer-1".into(),
              },
              LobbyMessage::Ready {
                  room_id: "room-123".into(),
                  player_id: "peer-1".into(),
                  ready: true,
              },
          ];
          for message in messages {
              assert_eq!(decode(&encode(&message).unwrap()).unwrap(), message);
          }
      }

      #[test]
      fn rejects_oversized_and_malformed_messages() {
          assert!(decode(&vec![b'x'; MAX_MESSAGE_BYTES + 1]).is_err());
          assert!(decode(b"{not json}").is_err());
          assert!(decode(br#"{"type":"ready","room_id":"a","player_id":"b","ready":true,"extra":1}"#).is_err());
          assert!(encode(&LobbyMessage::Join {
              room_id: "../invalid".into(),
              display_name: "User".into(),
          }).is_err());
          assert!(encode(&LobbyMessage::Join {
              room_id: "room-1".into(),
              display_name: "
".into(),
          }).is_err());
      }
  }
