sessionStorage.setItem('zipeek.e2e.settings.v1', JSON.stringify({speech: 'browser'}));
const originalFetch = window.fetch.bind(window);
window.fetch = (input, ...args) => {
    const url = new URL(input instanceof Request ? input.url : String(input), location.href);
    if (url.pathname.endsWith('/audio-lookup.json') || ['/v1/capabilities', '/v1/tts'].includes(url.pathname)) {
        return Promise.resolve(new Response('Speech fixture: local provider unavailable', {status: 503}));
    }
    return originalFetch(input, ...args);
};
window.speechFixture = {
    spoken: [], recognitions: 0, cancelled: 0, active: null,
    finish: true, error: null, duplicateEvents: false, throwOnStart: false,
    utterance: null, finishPlayback: true, playbackCancelled: 0,
    completePlayback() {
        const utterance = this.utterance;
        this.utterance = null;
        utterance?.onend?.(new Event('end'));
    }
};
Object.defineProperty(window, 'speechSynthesis', {configurable: true, value: {
    getVoices: () => [],
    cancel: () => {
        if (speechFixture.utterance) speechFixture.playbackCancelled++;
        speechFixture.utterance = null;
    },
    speak: utterance => {
        speechFixture.spoken.push(utterance.text);
        speechFixture.utterance = utterance;
        queueMicrotask(() => {
            if (speechFixture.utterance !== utterance) return;
            utterance.onstart?.(new Event('start'));
            if (speechFixture.finishPlayback) speechFixture.completePlayback();
        });
    }
}});
class FixtureRecognition {
    start() {
        if (speechFixture.throwOnStart) throw new DOMException('Permission denied', 'NotAllowedError');
        speechFixture.active = this;
        speechFixture.recognitions++;
        if (speechFixture.finish) queueMicrotask(() => {
            if (speechFixture.error) this.onerror?.({error: speechFixture.error});
            else this.onresult?.({results: [[{transcript: '\u4f60\u597d'}]]});
            if (speechFixture.duplicateEvents) {
                this.onerror?.({error: 'network'});
                this.onend?.(new Event('end'));
            }
        });
    }
    abort() { speechFixture.cancelled++; }
}
Object.defineProperty(window, 'SpeechRecognition', {configurable: true, writable: true, value: FixtureRecognition});
Object.defineProperty(window, 'webkitSpeechRecognition', {configurable: true, writable: true, value: undefined});
