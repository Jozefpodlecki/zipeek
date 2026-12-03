
const devices = navigator.mediaDevices;
if (!devices || typeof devices.getUserMedia !== 'function') {
    return false;
}
Object.defineProperty(devices, 'getUserMedia', {
    configurable: true,
    value: () => {
        window.__zipeekE2eMicrophoneRequests =
            (window.__zipeekE2eMicrophoneRequests || 0) + 1;
        return Promise.reject(new DOMException('Permission denied', 'NotAllowedError'));
    },
});
return true;
