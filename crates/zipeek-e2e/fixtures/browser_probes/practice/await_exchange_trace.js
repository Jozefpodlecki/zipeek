const previous = arguments[0];
const done = arguments[arguments.length - 1];
const start = performance.now();
let stable = 0;
function poll() {
    const trace = window.practiceExchangeTrace;
    const frame = trace.frames.at(-1);
    const ready = frame?.exercise && frame.step && frame.step !== previous
        && !frame.loading && frame.opacity === '1' && frame.busy !== 'true'
        && (!frame.state || frame.state === 'ready') && !trace.holdNext && !trace.release;
    stable = ready ? stable + 1 : 0;
    if (stable >= 8 || performance.now() - start > 15000) {
        trace.running = false;
        done({complete: stable >= 8, delayed: trace.released, frames: trace.frames});
        return;
    }
    requestAnimationFrame(poll);
}
requestAnimationFrame(poll);
