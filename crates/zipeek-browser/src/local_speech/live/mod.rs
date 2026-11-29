mod capture;
mod connection;
mod packetizer;
mod protocol;
mod transport;

pub use connection::LiveConnection;

#[derive(Clone, PartialEq)]
pub enum LiveEvent {
    Connected,
    Ready,
    Waveform(Vec<f32>),
    Partial(String),
    Final(String),
    Error(String),
    Closed,
}
