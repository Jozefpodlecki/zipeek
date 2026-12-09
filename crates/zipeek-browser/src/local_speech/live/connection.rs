use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use js_sys::Float32Array;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{BinaryType, Event, MediaStream, MediaStreamConstraints, MessageEvent, WebSocket};

use zipeek_tts_stt_client::live_protocol::LiveClientFrame;

use crate::microphone::stop_tracks;
use super::super::{allowed, error::SpeechError, speech_environment};
use super::{
    LiveEvent,
    capture::CaptureAudioGraph,
    packetizer::Packetizer,
    protocol::message,
    transport::{ConnectingSocket, SERVICE_URL, drain, send, wait_for_connection},
};

pub struct LiveConnection {
    socket: WebSocket,
    audio: CaptureAudioGraph,
    streaming: Rc<Cell<bool>>,
    finishing: Rc<Cell<bool>>,
    on_audio: Closure<dyn FnMut(MessageEvent)>,
    on_message: Closure<dyn FnMut(MessageEvent)>,
    on_close: Closure<dyn FnMut(Event)>,
    on_error: Closure<dyn FnMut(Event)>,
}

impl LiveConnection {
    pub async fn connect(on_event: Rc<dyn Fn(LiveEvent)>) -> Result<Self, JsValue> {
        if !allowed() {
            return Err(JsValue::from_str(
                "Local speech requires a trusted application origin",
            ));
        }
        let connecting = ConnectingSocket {
            socket: WebSocket::new(SERVICE_URL)?,
            handed_off: Cell::new(false),
        };
        connecting.socket.set_binary_type(BinaryType::Arraybuffer);
        wait_for_connection(&connecting.socket).await?;

        let navigator = speech_environment()?.navigator;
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
        let audio = CaptureAudioGraph::new(stream).await?;
        let socket = &connecting.socket;
        let packetizer = Rc::new(RefCell::new(Packetizer::new(f64::from(
            audio.context.sample_rate(),
        ))?));
        let streaming = Rc::new(Cell::new(false));
        let finishing = Rc::new(Cell::new(false));
        let port = audio.port();
        let on_audio = {
            let socket = socket.clone();
            let stream_for_stop = audio.stream.clone();
            let context_for_stop = audio.context.clone();
            let packetizer = packetizer.clone();
            let streaming = streaming.clone();
            let on_event = on_event.clone();
            Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
                if !streaming.get() {
                    return;
                }
                let result = (|| {
                    let value = event.data();
                    if value.as_string().as_deref() == Some("finished") {
                        let mut audio = packetizer.borrow_mut();
                        drain(&socket, &mut audio, true)?;
                        send(&socket, &LiveClientFrame::Finish)?;
                        streaming.set(false);
                        stop_tracks(&stream_for_stop);
                        let _ = context_for_stop.close();
                        return Ok::<_, JsValue>(());
                    }
                    if !value.is_instance_of::<Float32Array>() {
                        return Err(JsValue::from_str("Unexpected microphone audio message"));
                    }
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
                    let mut audio = packetizer.borrow_mut();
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
        port.set_onmessage(Some(on_audio.as_ref().unchecked_ref()));
        let final_seen = Rc::new(Cell::new(false));
        let on_message = {
            let stream_for_final = audio.stream.clone();
            let context_for_final = audio.context.clone();
            let final_seen = final_seen.clone();
            let on_event = on_event.clone();
            let streaming = streaming.clone();
            Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
                match message(&event.data()) {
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
            let stream_for_close = audio.stream.clone();
            let context_for_close = audio.context.clone();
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
        send(
            socket,
            &LiveClientFrame::Start {
                sample_rate: 16_000,
            },
        )?;
        connecting.handed_off.set(true);
        Ok(Self {
            socket: connecting.socket.clone(),
            audio,
            streaming,
            finishing,
            on_audio,
            on_message,
            on_close,
            on_error,
        })
    }

    pub fn finish(&self) -> Result<(), JsValue> {
        if !self.streaming.get() || self.finishing.replace(true) {
            return Err(JsValue::from_str("Live microphone is not ready"));
        }
        let result = self.audio.port().post_message(&JsValue::from_str("finish"));
        if result.is_err() {
            self.finishing.set(false);
        }
        result
    }
}

impl Drop for LiveConnection {
    fn drop(&mut self) {
        self.streaming.set(false);
        self.socket.set_onmessage(None);
        self.socket.set_onclose(None);
        self.socket.set_onerror(None);
        self.audio.port().set_onmessage(None);
        let _ = self.socket.close();
        let _ = (
            &self.on_audio,
            &self.on_message,
            &self.on_close,
            &self.on_error,
        );
    }
}
