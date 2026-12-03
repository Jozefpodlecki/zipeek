
const devices = navigator.mediaDevices;
if (!devices || typeof devices.getUserMedia !== 'function') return false;
const original = devices.getUserMedia.bind(devices);
window.__zipeekE2eTracks = {requests: 0, acquired: 0, stopped: 0, revoked: [], chunks: 0, bytes: 0};
const originalStart = MediaRecorder.prototype.start;
MediaRecorder.prototype.start = function(...args) {
    window.__zipeekE2eRecorder = this;
    this.addEventListener('dataavailable', event => {
        if (event.data.size > 0) {
            window.__zipeekE2eTracks.chunks++;
            window.__zipeekE2eTracks.bytes += event.data.size;
        }
    });
    return originalStart.apply(this, args);
};
const originalStop = MediaStreamTrack.prototype.stop;
const stoppedTracks = new WeakSet();
MediaStreamTrack.prototype.stop = function() {
    if (!stoppedTracks.has(this)) {
        stoppedTracks.add(this);
        window.__zipeekE2eTracks.stopped++;
    }
    return originalStop.call(this);
};
const revoke = URL.revokeObjectURL.bind(URL);
URL.revokeObjectURL = url => {
    window.__zipeekE2eTracks.revoked.push(url);
    return revoke(url);
};
Object.defineProperty(devices, 'getUserMedia', {
    configurable: true,
    value: async constraints => {
        window.__zipeekE2eTracks.requests++;
        const stream = await original(constraints);
        for (const track of stream.getTracks()) {
            window.__zipeekE2eTracks.acquired++;
        }
        return stream;
    },
});
return true;
