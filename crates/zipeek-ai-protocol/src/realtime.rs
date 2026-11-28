use serde::{Deserialize, Serialize};

pub const MAX_REALTIME_FRAME_BYTES: usize = 16 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ClientFrame {
    Start { request_id: String, prompt: String },
    Cancel { request_id: String },
    Ping { request_id: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ServerFrame {
    Started { request_id: String },
    Delta { request_id: String, text: String },
    Completed { request_id: String },
    Cancelled { request_id: String },
    Failed { request_id: String, message: String },
    Pong { request_id: String },
}

impl ClientFrame {
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        if raw.len() > MAX_REALTIME_FRAME_BYTES {
            return Err("Realtime request frame exceeds size limit");
        }
        let frame: Self =
            serde_json::from_str(raw).map_err(|_| "Invalid realtime request frame")?;
        let id = match &frame {
            Self::Start { request_id, .. }
            | Self::Cancel { request_id }
            | Self::Ping { request_id } => request_id,
        };
        if id.is_empty()
            || id.len() > 64
            || !id.is_ascii()
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err("Invalid realtime request identifier");
        }
        if let Self::Start { prompt, .. } = &frame {
            if prompt.trim().is_empty()
                || prompt.len() > 8192
                || prompt.chars().any(char::is_control)
            {
                return Err("Invalid realtime prompt");
            }
        }
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_client_frames_reject_extra_fields_and_bad_ids() {
        assert_eq!(
            ClientFrame::parse(r#"{"type":"ping","request_id":"req_1"}"#),
            Ok(ClientFrame::Ping {
                request_id: "req_1".into()
            })
        );
        assert!(ClientFrame::parse(r#"{"type":"ping","request_id":"../x"}"#).is_err());
        assert!(ClientFrame::parse(r#"{"type":"ping","request_id":"ok","extra":1}"#).is_err());
        assert!(ClientFrame::parse(r#"{"type":"start","request_id":"r","prompt":""}"#).is_err());
    }

    #[test]
    fn server_frames_round_trip_with_request_ids() {
        let response = ServerFrame::Delta {
            request_id: "r1".into(),
            text: "你好".into(),
        };
        let encoded = serde_json::to_string(&response).unwrap();
        assert_eq!(
            serde_json::from_str::<ServerFrame>(&encoded).unwrap(),
            response
        );
    }
}
