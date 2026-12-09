use wasm_bindgen::JsCast;
use web_sys::{MediaStream, MediaStreamTrack};

pub(crate) fn stop_tracks(stream: &MediaStream) {
    for track in stream.get_tracks().iter() {
        if let Ok(track) = track.dyn_into::<MediaStreamTrack>() {
            track.stop();
        }
    }
}
