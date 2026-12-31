if (location.port === '1420') {
    const preferences = __PREFERENCES__;
    preferences.auto_continue_exercises = true;
    preferences.learning_history_enabled = true;
    preferences.tts_provider = 'recorded';
    preferences.stt_provider = 'local';
    preferences.auto_continue_delay_seconds = 0;
    localStorage.setItem('zipeek.preferences.v1', JSON.stringify(preferences));
    sessionStorage.setItem('zipeek.e2e.settings.v1', JSON.stringify({speech: 'browser'}));
    const state = window.pronunciationFixture = {mode: 'good', amplitude: 0.12, paused: false, pending: null, aborted: 0, requests: [], started: 0};
    const rate = 16000;
    const samples = 12800;
    const wave = new ArrayBuffer(44 + samples * 2);
    const view = new DataView(wave);
    const label = (offset, value) => [...value].forEach((ch, i) => view.setUint8(offset + i, ch.charCodeAt(0)));
    label(0, 'RIFF'); view.setUint32(4, wave.byteLength - 8, true); label(8, 'WAVE'); label(12, 'fmt ');
    view.setUint32(16, 16, true); view.setUint16(20, 1, true); view.setUint16(22, 1, true);
    view.setUint32(24, rate, true); view.setUint32(28, rate * 2, true); view.setUint16(32, 2, true); view.setUint16(34, 16, true);
    label(36, 'data'); view.setUint32(40, samples * 2, true);
    for (let i = 0; i < samples; i++) view.setInt16(44 + i * 2, Math.round(32767 * 0.12 * Math.sin(2 * Math.PI * 300 * i / rate)), true);
    const syllables = Object.fromEntries(['mao', 'gou', 'ma', 'niu', 'yang', 'niao', 'yu', 'shui', 'huo', 'shan', 'mu', 'ren'].flatMap(root => [1, 2, 3, 4, 5].map(tone => [root + tone, [0, wave.byteLength]])));
    const originalFetch = window.fetch.bind(window);
    window.fetch = async (input, options = {}) => {
        const url = new URL(input instanceof Request ? input.url : String(input), location.href);
        if (url.pathname.endsWith('/audio-lookup.json')) {
            return new Response(JSON.stringify({format: 1, mime: 'audio/mpeg', revision: 'b'.repeat(40), byte_length: wave.byteLength,
                words: {'\u6c34': [0, wave.byteLength]}, word_readings: {'\u6c34': ['shui3']}, syllables}), {headers: {'Content-Type': 'application/json'}});
        }
        if (url.pathname.endsWith('/audio.data')) return new Response(wave.slice(0), {headers: {'Content-Type': 'audio/wav'}});
        if (url.pathname === '/v1/capabilities') return new Response('provider=local\nlanguage=zh-CN\nsynthesis=false\nrecognition=true\nacoustic_analysis=true\npronunciation_assessment=true\n');
        if (url.pathname === '/v1/stt') {
            state.requests.push({path: url.pathname, bytes: options.body?.byteLength || 0});
            return new Response(state.mode === 'wrong' ? '\u706b' : document.querySelector('[data-component="speaking-target"] [lang="zh-Hans"]').textContent.trim());
        }
        if (url.pathname === '/v1/pronunciation-assessment') {
            state.requests.push({path: url.pathname, bytes: options.body?.byteLength || 0, contentType: options.headers?.get?.('Content-Type')});
            if (state.paused) await new Promise((resolve, reject) => {
                const abort = () => { state.aborted++; state.pending = null; reject(new DOMException('Aborted', 'AbortError')); };
                state.pending = () => { options.signal?.removeEventListener('abort', abort); state.pending = null; resolve(); };
                if (options.signal?.aborted) abort(); else options.signal?.addEventListener('abort', abort, {once: true});
            });
            if (state.mode === 'error') return new Response('Controlled assessment failure', {status: 503});
            if (state.mode === 'malformed') return new Response(new Uint8Array([255]), {headers: {'Content-Type': 'application/octet-stream'}});
            return originalFetch(__ENDPOINT__, options);
        }
        return originalFetch(input, options);
    };
    Object.defineProperty(navigator.mediaDevices, 'getUserMedia', {configurable: true, value: async () => {
        const audio = new AudioContext();
        await audio.resume();
        const oscillator = audio.createOscillator();
        oscillator.frequency.value = 300;
        const gain = audio.createGain();
        gain.gain.value = state.amplitude;
        const destination = audio.createMediaStreamDestination();
        oscillator.connect(gain).connect(destination);
        oscillator.start();
        state.started = performance.now();
        const track = destination.stream.getAudioTracks()[0];
        const stop = track.stop.bind(track);
        track.stop = () => { stop(); oscillator.stop(); audio.close(); };
        state.audio = audio;
        state.oscillator = oscillator;
        return destination.stream;
    }});
}
