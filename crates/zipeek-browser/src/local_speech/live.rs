use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use js_sys::{Float32Array, Function, Promise, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AudioContext, BinaryType, Blob, BlobPropertyBag, MediaStream, MediaStreamConstraints, Url,
    Event, MessageEvent, WebSocket,
};

use super::{
    allowed,
    browser_api::{assign, invoke, new_object, property},
    enabled,
    error::SpeechError,
    media::{ObjectUrl, stop_tracks},
};

const SERVICE_URL: &str = "ws://127.0.0.1:8799/v1/stt/live";
const MAX_BUFFERED_BYTES: f64 = 65_536.0;
const FRAME_SAMPLES: usize = 1_600;
const WORKLET: &str = r#"
class ZipeekLiveCapture extends AudioWorkletProcessor {
  constructor() {
    super(); this.pending = []; this.done = false;
    this.port.onmessage = event => {
      if (event.data === 'finish') {
        if (this.pending.length) this.port.postMessage(new Float32Array(this.pending));
        this.pending = [];
        this.done = true;
        this.port.postMessage('finished');
      }
    };
  }
  process(inputs, outputs) {
    if (this.done) return false;
    const channel = inputs[0] && inputs[0][0];
    if (channel) {
      for (let i = 0; i < channel.length; i++) this.pending.push(channel[i]);
      if (this.pending.length >= 2048) {
        this.port.postMessage(new Float32Array(this.pending));
        this.pending = [];
      }
    }
    for (const output of outputs) for (const channel of output) channel.fill(0);
    return true;
  }
}
registerProcessor('zipeek-live-capture', ZipeekLiveCapture);
"#;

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

struct Packetizer {
    sample_rate: f64,
    input_position: u64,
    next_position: f64,
    previous: f32,
    pcm: Vec<i16>,
}

impl Packetizer {
    fn new(sample_rate: f64) -> Result<Self, JsValue> {
        if !sample_rate.is_finite() || !(16_000.0..=192_000.0).contains(&sample_rate) {
            return Err(JsValue::from_str("Unsupported microphone sample rate"));
        }
        Ok(Self {
            sample_rate,
            input_position: 0,
            next_position: 0.0,
            previous: 0.0,
            pcm: Vec::new(),
        })
    }

    fn append(&mut self, samples: &[f32]) {
        let step = self.sample_rate / 16_000.0;
        for &sample in samples {
            let position = self.input_position as f64;
            while self.next_position <= position {
                let t = (self.next_position - (position - 1.0)).clamp(0.0, 1.0) as f32;
                let value = self.previous * (1.0 - t) + sample * t;
                self.pcm
                    .push((value.clamp(-1.0, 1.0) * 32767.0).round() as i16);
                self.next_position += step;
            }
            self.previous = sample;
            self.input_position += 1;
        }
    }

    fn take_packet(&mut self, finish: bool) -> Option<Vec<u8>> {
        if self.pcm.len() < FRAME_SAMPLES && (!finish || self.pcm.is_empty()) {
            return None;
        }
        let count = self.pcm.len().min(FRAME_SAMPLES);
        let mut frame = Vec::with_capacity(count * 2 + 1);
        frame.push(3);
        for sample in self.pcm.drain(..count) {
            frame.extend_from_slice(&sample.to_le_bytes());
        }
        Some(frame)
    }
}

fn send(socket: &WebSocket, bytes: &[u8]) -> Result<(), JsValue> {
    socket.send_with_u8_array(bytes)
}

fn drain(socket: &WebSocket, packetizer: &mut Packetizer, finish: bool) -> Result<(), JsValue> {
    while let Some(packet) = packetizer.take_packet(finish) {
        if f64::from(socket.buffered_amount()) > MAX_BUFFERED_BYTES {
            return Err(JsValue::from_str("Live audio transport is congested"));
        }
        send(socket, &packet)?;
    }
    Ok(())
}

fn message(data: &JsValue) -> Result<LiveEvent, JsValue> {
    let bytes = Uint8Array::new(data).to_vec();
    match bytes.as_slice() {
        [0x81, 0x80, 0x3e, 0, 0, 30, 0, 1] => Ok(LiveEvent::Connected),
        [0x82] => Ok(LiveEvent::Ready),
        [kind @ (0x83 | 0x84), _, _, _, _, text @ ..] if text.len() <= 8192 => {
            let text = std::str::from_utf8(text)
                .map_err(|_| JsValue::from_str("Invalid live transcript UTF-8"))?
                .to_owned();
            if *kind == 0x83 {
                Ok(LiveEvent::Partial(text))
            } else {
                Ok(LiveEvent::Final(text))
            }
        }
        [0x85, error] => Ok(LiveEvent::Error(
            match error {
                1 => "No speech detected",
                2 => "Recognition unavailable",
                3 => "Recognition worker failed",
                4 => "Live session timed out",
                5 => "Invalid session transition",
                6 => "Unexpected protocol message",
                7 => "Recording is too long",
                8 => "Invalid audio frame",
                _ => "Live recognition failed",
            }
            .into(),
        )),
        _ => Err(JsValue::from_str("Unexpected live speech response")),
    }
}

struct PendingConnection {
    socket: WebSocket,
    on_open: Closure<dyn FnMut(Event)>,
    on_failure: Closure<dyn FnMut(Event)>,
    connected: bool,
}

impl PendingConnection {
    fn new(socket: &WebSocket, resolve: Function) -> Self {
        let on_open = {
            let resolve = resolve.clone();
            Closure::<dyn FnMut(Event)>::new(move |_| {
                let _ = resolve.call0(&JsValue::UNDEFINED);
            })
        };
        let on_failure = Closure::<dyn FnMut(Event)>::new(move |_| {
            let _ = resolve.call0(&JsValue::UNDEFINED);
        });
        socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        socket.set_onerror(Some(on_failure.as_ref().unchecked_ref()));
        socket.set_onclose(Some(on_failure.as_ref().unchecked_ref()));
        Self {
            socket: socket.clone(),
            on_open,
            on_failure,
            connected: false,
        }
    }
}

impl Drop for PendingConnection {
    fn drop(&mut self) {
        self.socket.set_onopen(None);
        self.socket.set_onerror(None);
        self.socket.set_onclose(None);
        if !self.connected {
            let _ = self.socket.close();
        }
        let _ = (&self.on_open, &self.on_failure);
    }
}

async fn wait_for_connection(socket: &WebSocket) -> Result<(), JsValue> {
    let resolver = Rc::new(RefCell::new(None::<Function>));
    let ready = Promise::new(&mut {
        let resolver = resolver.clone();
        move |resolve, _reject| {
            *resolver.borrow_mut() = Some(resolve);
        }
    });
    let resolve = resolver.borrow_mut().take().ok_or_else(|| {
        JsValue::from_str("Could not initialize live speech connection")
    })?;
    let mut pending = PendingConnection::new(socket, resolve);
    let result = JsFuture::from(ready).await;
    pending.connected = result.is_ok() && socket.ready_state() == WebSocket::OPEN;
    if pending.connected {
        Ok(())
    } else {
        Err(JsValue::from_str("Could not connect to local speech service"))
    }
}

pub struct LiveConnection {
    socket: WebSocket,
    stream: MediaStream,
    context: AudioContext,
    source: JsValue,
    worklet: JsValue,
    sink: JsValue,
    module_url: String,
    packetizer: Rc<RefCell<Packetizer>>,
    streaming: Rc<Cell<bool>>,
    finishing: Rc<Cell<bool>>,
    on_audio: Closure<dyn FnMut(JsValue)>,
    on_message: Closure<dyn FnMut(MessageEvent)>,
    on_close: Closure<dyn FnMut(Event)>,
    on_error: Closure<dyn FnMut(Event)>,
}

impl LiveConnection {
    pub async fn connect(on_event: Rc<dyn Fn(LiveEvent)>) -> Result<Self, JsValue> {
        if !allowed() || !enabled() {
            return Err(JsValue::from_str("Local speech is not enabled"));
        }
        let socket = WebSocket::new(SERVICE_URL)?;
        socket.set_binary_type(BinaryType::Arraybuffer);
        wait_for_connection(&socket).await?;

        let create = async {
            let navigator = super::speech_environment()?.navigator;
            let devices = navigator.media_devices()?;
            let constraints = MediaStreamConstraints::new();
            constraints.set_audio_bool(true);
            constraints.set_video_bool(false);
            let stream = JsFuture::from(
                devices
                    .get_user_media_with_constraints(&constraints)
                    .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?,
            )
            .await
            .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?
            .dyn_into::<MediaStream>()?;
            let setup = async {
                let context = AudioContext::new()?;
                let context_setup = async {
                    let sample_rate = f64::from(context.sample_rate());
                    let packetizer = Rc::new(RefCell::new(Packetizer::new(sample_rate)?));
                    let parts = Array::new();
                    parts.push(&JsValue::from_str(WORKLET));
                    let options = BlobPropertyBag::new();
                    options.set_type("text/javascript");
                    let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
                    let module_url = ObjectUrl::from_blob(&blob)?;
                    let setup_module = async {
                        let audio_worklet = property(&context, "audioWorklet")?;
                        wait(invoke(
                            &audio_worklet,
                            "addModule",
                            &[JsValue::from_str(module_url.as_str())],
                        )?)
                        .await?;
                        let worklet = new_object(
                            "AudioWorkletNode",
                            &[
                                context.clone().into(),
                                JsValue::from_str("zipeek-live-capture"),
                            ],
                        )?;
                        let source = context.create_media_stream_source(&stream)?;
                        let sink = context.create_gain()?;
                        sink.gain().set_value(0.0);
                        invoke(&source, "connect", &[worklet.clone()])?;
                        invoke(&worklet, "connect", &[sink.clone().into()])?;
                        invoke(&sink, "connect", &[property(&context, "destination")?])?;
                        let port = property(&worklet, "port")?;
                        let streaming = Rc::new(Cell::new(false));
                        let finishing = Rc::new(Cell::new(false));
                        let on_audio = {
                            let socket = socket.clone();
                            let stream_for_stop = stream.clone();
                            let context_for_stop = context.clone();
                            let packetizer = packetizer.clone();
                            let streaming = streaming.clone();
                            let on_event = on_event.clone();
                            Closure::<dyn FnMut(JsValue)>::new(move |event| {
                                if !streaming.get() {
                                    return;
                                }
                                let result = (|| {
                                    let value = property(&event, "data")?;
                                    if value.as_string().as_deref() == Some("finished") {
                                        let mut audio = packetizer.borrow_mut();
                                        drain(&socket, &mut audio, true)?;
                                        send(&socket, &[2])?;
                                        streaming.set(false);
                                        stop_tracks(&stream_for_stop);
                                        let _ = context_for_stop.close();
                                        return Ok::<_, JsValue>(());
                                    }
                                    let mut audio = packetizer.borrow_mut();
                                    let samples = Float32Array::new(&value).to_vec();
                                    let chunk = (samples.len() / 32).max(1);
                                    let peaks = samples
                                        .chunks(chunk)
                                        .take(32)
                                        .map(|slice| {
                                            let rms = (slice.iter().map(|x| x * x).sum::<f32>()
                                                / slice.len() as f32)
                                                .sqrt();
                                            if rms < 0.007 {
                                                0.0
                                            } else {
                                                (rms * 4.0).clamp(0.0, 1.0)
                                            }
                                        })
                                        .collect::<Vec<_>>();
                                    on_event(LiveEvent::Waveform(peaks));
                                    audio.append(&samples);
                                    drain(&socket, &mut audio, false)
                                })();
                                if result.is_err() {
                                    streaming.set(false);
                                    stop_tracks(&stream_for_stop);
                                    let _ = context_for_stop.close();
                                    on_event(LiveEvent::Error(
                                        "Audio streaming interrupted; try again".into(),
                                    ));
                                }
                            })
                        };
                        assign(&port, "onmessage", on_audio.as_ref())?;
                        let final_seen = Rc::new(Cell::new(false));
                        let on_message = {
                            let stream_for_final = stream.clone();
                            let context_for_final = context.clone();
                            let final_seen = final_seen.clone();
                            let on_event = on_event.clone();
                            let streaming = streaming.clone();
                            Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
                                let result = message(&event.data());
                                match result {
                                    Ok(LiveEvent::Ready) => {
                                        streaming.set(true);
                                        on_event(LiveEvent::Ready);
                                    }
                                    Ok(LiveEvent::Final(text)) => {
                                        final_seen.set(true);
                                        streaming.set(false);
                                        stop_tracks(&stream_for_final);
                                        let _ = context_for_final.close();
                                        on_event(LiveEvent::Final(text));
                                    }
                                    Ok(event) => on_event(event),
                                    Err(_) => on_event(LiveEvent::Error(
                                        "Unexpected speech protocol message".into(),
                                    )),
                                }
                            })
                        };
                        socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
                        let on_close = {
                            let stream_for_close = stream.clone();
                            let context_for_close = context.clone();
                            let final_seen = final_seen.clone();
                            let on_event = on_event.clone();
                            let streaming = streaming.clone();
                            Closure::<dyn FnMut(Event)>::new(move |_| {
                                streaming.set(false);
                                stop_tracks(&stream_for_close);
                                let _ = context_for_close.close();
                                if !final_seen.get() {
                                    on_event(LiveEvent::Closed);
                                }
                            })
                        };
                        socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));
                        let on_error = {
                            let on_event = on_event.clone();
                            Closure::<dyn FnMut(Event)>::new(move |_| {
                                on_event(LiveEvent::Error("Live speech connection failed".into()))
                            })
                        };
                        socket.set_onerror(Some(on_error.as_ref().unchecked_ref()));
                        send(&socket, &[1, 0x80, 0x3e, 0, 0])?;
                        Ok::<_, JsValue>(Self {
                            socket: socket.clone(),
                            stream: stream.clone(),
                            context: context.clone(),
                            source: source.into(),
                            worklet,
                            sink: sink.into(),
                            module_url: module_url.into_string(),
                            packetizer,
                            streaming,
                            finishing,
                            on_audio,
                            on_message,
                            on_close,
                            on_error,
                        })
                    }
                    .await;
                    setup_module
                }
                .await;
                if context_setup.is_err() {
                    let _ = context.close();
                }
                context_setup
            }
            .await;
            if setup.is_err() {
                stop_tracks(&stream);
            }
            setup
        }
        .await;
        if create.is_err() {
            let _ = socket.close();
        }
        create
    }

    pub fn finish(&self) -> Result<(), JsValue> {
        if !self.streaming.get() || self.finishing.replace(true) {
            return Err(JsValue::from_str("Live microphone is not ready"));
        }
        let port = property(&self.worklet, "port")?;
        invoke(&port, "postMessage", &[JsValue::from_str("finish")])?;
        Ok(())
    }
}

impl Drop for LiveConnection {
    fn drop(&mut self) {
        self.streaming.set(false);
        self.socket.set_onmessage(None);
        self.socket.set_onclose(None);
        self.socket.set_onerror(None);
        if let Ok(port) = property(&self.worklet, "port") {
            let _ = assign(&port, "onmessage", &JsValue::NULL);
        }
        let _ = invoke(&self.source, "disconnect", &[]);
        let _ = invoke(&self.worklet, "disconnect", &[]);
        let _ = invoke(&self.sink, "disconnect", &[]);
        stop_tracks(&self.stream);
        let _ = self.context.close();
        let _ = self.socket.close();
        let _ = Url::revoke_object_url(&self.module_url);
        let _ = (
            &self.on_audio,
            &self.on_message,
            &self.on_close,
            &self.on_error,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packetizer_bounds_frame_sizes_and_preserves_duration() {
        let mut packetizer = Packetizer::new(48_000.0).unwrap();
        packetizer.append(&vec![0.25; 48_000]);
        let mut bytes = 0;
        while let Some(packet) = packetizer.take_packet(true) {
            assert_eq!(packet[0], 3);
            assert!(packet.len() <= 3_201);
            bytes += packet.len() - 1;
        }
        assert!((bytes / 2).abs_diff(16_000) <= 1);
    }
}
