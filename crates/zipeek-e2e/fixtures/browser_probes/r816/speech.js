sessionStorage.setItem('zipeek.e2e.settings.v1', JSON.stringify({speech:'browser'}));
window.speechFixture = {spoken: [], recognitions: 0, cancelled: 0, active: null, finish: true, error: null, duplicateEvents: false, throwOnStart: false};
Object.defineProperty(window, 'speechSynthesis', {configurable: true, value: {
    getVoices: () => [],
    cancel: () => {},
    speak: utterance => {
        speechFixture.spoken.push(utterance.text);
        queueMicrotask(() => utterance.onstart?.(new Event('start')));
    }
}});
class FixtureRecognition {
    start() {
        if (speechFixture.throwOnStart) throw new DOMException('Permission denied', 'NotAllowedError');
        speechFixture.active = this;
        speechFixture.recognitions++;
        if (speechFixture.finish) queueMicrotask(() => {
            if (speechFixture.error) this.onerror?.({error: speechFixture.error});
            else this.onresult?.({results: [[{transcript:'\u4f60\u597d'}]]});
            if (speechFixture.duplicateEvents) { this.onerror?.({error:'network'}); this.onend?.(new Event('end')); }
        });
    }
    abort() { speechFixture.cancelled++; }
}
Object.defineProperty(window, 'SpeechRecognition', {configurable:true, writable:true, value: FixtureRecognition});
Object.defineProperty(window, 'webkitSpeechRecognition', {configurable:true, writable:true, value: undefined});
