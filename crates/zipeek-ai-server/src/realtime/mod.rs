mod connection;
mod generation;
mod session;

use axum::{
    extract::{State, ws::WebSocketUpgrade},
    response::Response,
};
use zipeek_ai_protocol::realtime::MAX_REALTIME_FRAME_BYTES;

use crate::AiServer;

use session::session;

pub(super) async fn upgrade(
    State(state): State<AiServer>,
    websocket: WebSocketUpgrade,
) -> Response {
    websocket
        .max_message_size(MAX_REALTIME_FRAME_BYTES)
        .max_frame_size(MAX_REALTIME_FRAME_BYTES)
        .on_upgrade(move |socket| session(socket, state))
}

#[cfg(test)]
mod tests {
    use super::{
        generation::{MAX_DELTA_BYTES, MAX_OUTPUT_BYTES},
        session::MAX_PENDING_EVENTS,
    };
    use zipeek_ai_protocol::realtime::MAX_REALTIME_FRAME_BYTES;

    #[test]
    fn bounded_streaming_limits_are_smaller_than_protocol_frame_limit() {
        const {
            assert!(MAX_DELTA_BYTES < MAX_REALTIME_FRAME_BYTES);
            assert!(MAX_PENDING_EVENTS > 0);
            assert!(MAX_OUTPUT_BYTES >= MAX_DELTA_BYTES);
            assert!(MAX_DELTA_BYTES * 6 + 512 < MAX_REALTIME_FRAME_BYTES);
        }
    }
}
