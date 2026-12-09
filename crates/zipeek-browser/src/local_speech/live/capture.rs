use js_sys::Array;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    AudioContext, AudioWorkletNode, Blob, BlobPropertyBag, GainNode, MediaStream,
    MediaStreamAudioSourceNode, MessagePort,
};

use crate::object_url::ObjectUrl;
use crate::microphone::stop_tracks;

const WORKLET: &str = include_str!("../live_capture_processor.js");

// Acquired resources are installed immediately into an owner. If an await is
// cancelled or a later setup step fails, Drop closes the graph and microphone.
pub(super) struct CaptureAudioGraph {
    pub(super) stream: MediaStream,
    pub(super) context: AudioContext,
    module_url: Option<ObjectUrl>,
    source: Option<MediaStreamAudioSourceNode>,
    worklet: Option<AudioWorkletNode>,
    port: Option<MessagePort>,
    sink: Option<GainNode>,
}

impl CaptureAudioGraph {
    pub(super) async fn new(stream: MediaStream) -> Result<Self, JsValue> {
        // Context creation failure must not leave the microphone running.
        let context = match AudioContext::new() {
            Ok(context) => context,
            Err(error) => {
                stop_tracks(&stream);
                return Err(error);
            }
        };
        let mut graph = Self {
            stream,
            context,
            module_url: None,
            source: None,
            worklet: None,
            port: None,
            sink: None,
        };
        let parts = Array::new();
        parts.push(&JsValue::from_str(WORKLET));
        let options = BlobPropertyBag::new();
        options.set_type("text/javascript");
        let blob = Blob::new_with_str_sequence_and_options(&parts, &options)?;
        let module_url = ObjectUrl::from_blob(&blob)?;
        // Store the URL before awaiting module registration. Cancelling the
        // future after this point still revokes the URL in Drop.
        graph.module_url = Some(module_url);
        let url = graph.module_url.as_ref().expect("worklet URL assigned");
        JsFuture::from(graph.context.audio_worklet()?.add_module(url.as_str())?).await?;

        let worklet = AudioWorkletNode::new(&graph.context, "zipeek-live-capture")?;
        let source = graph.context.create_media_stream_source(&graph.stream)?;
        let sink = graph.context.create_gain()?;
        sink.gain().set_value(0.0);
        graph.port = Some(worklet.port()?);
        graph.worklet = Some(worklet);
        graph.source = Some(source);
        graph.sink = Some(sink);

        let source = graph.source.as_ref().expect("source assigned");
        let worklet = graph.worklet.as_ref().expect("worklet assigned");
        let sink = graph.sink.as_ref().expect("sink assigned");
        source.connect_with_audio_node(worklet)?;
        worklet.connect_with_audio_node(sink)?;
        sink.connect_with_audio_node(&graph.context.destination())?;
        Ok(graph)
    }

    pub(super) fn port(&self) -> &MessagePort {
        self.port.as_ref().expect("worklet port initialized")
    }

    pub(super) fn stop_capture(&self) {
        stop_tracks(&self.stream);
        let _ = self.context.close();
    }
}

impl Drop for CaptureAudioGraph {
    fn drop(&mut self) {
        if let Some(port) = &self.port {
            port.set_onmessage(None);
            port.close();
        }
        if let Some(source) = &self.source {
            let _ = source.disconnect();
        }
        if let Some(worklet) = &self.worklet {
            let _ = worklet.disconnect();
        }
        if let Some(sink) = &self.sink {
            let _ = sink.disconnect();
        }
        self.stop_capture();
        // ObjectUrl revokes its own URL when dropped.
    }
}
