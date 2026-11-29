// This is the only code running in AudioWorkletGlobalScope.
// Speech state, resampling, PCM encoding, and transport belong to Rust.
const CAPTURE_SAMPLES = 2048;

class ZipeekLiveCapture extends AudioWorkletProcessor {
  constructor() {
    super();
    this.samples = new Float32Array(CAPTURE_SAMPLES);
    this.length = 0;
    this.finished = false;
    this.port.onmessage = ({ data }) => {
      if (data !== "finish" || this.finished) return;
      this.flush();
      this.finished = true;
      // Messages on one port are ordered: Rust receives all samples first.
      this.port.postMessage("finished");
    };
  }

  flush() {
    if (!this.length) return;
    const frame = this.samples.slice(0, this.length);
    this.port.postMessage(frame, [frame.buffer]);
    this.length = 0;
  }

  process(inputs, outputs) {
    if (this.finished) return false;
    const input = inputs[0]?.[0];
    if (input) {
      for (let index = 0; index < input.length; index++) {
        this.samples[this.length++] = input[index];
        if (this.length === CAPTURE_SAMPLES) this.flush();
      }
    }
    // The graph ends at a muted gain node: never play microphone samples.
    for (const output of outputs) {
      for (const channel of output) channel.fill(0);
    }
    return true;
  }
}

registerProcessor("zipeek-live-capture", ZipeekLiveCapture);
