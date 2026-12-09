const originalRecordedFetch = window.fetch.bind(window);
const indexedWords = ['流浪', '流浪汉', '流浪者', '流浪狗', '流浪猫', '流浪生活'];
const words = Object.fromEntries(indexedWords.map((word, index) => [word, [index * 10, 10]]));
const word_readings = Object.fromEntries(indexedWords.map((word, index) => [word, [['liu2lang4', 'liu2lang4han4', 'liu2lang4zhe3', 'liu2lang4gou3', 'liu2lang4mao1', 'liu2lang4sheng1huo2'][index]]]));
window.recordedIndexFixture = { archiveRequests: 0 };
window.fetch = (input, ...args) => {
    const url = new URL(input instanceof Request ? input.url : String(input), location.href);
    if (url.pathname.endsWith('/audio-lookup.json')) {
        return Promise.resolve(new Response(JSON.stringify({
            format: 1, mime: 'audio/mpeg', revision: 'a'.repeat(40), byte_length: 70,
            words, syllables: { liu2: [60, 10] }, word_readings
        }), { headers: { 'Content-Type': 'application/json' } }));
    }
    if (url.pathname.endsWith('/audio.data')) {
        window.recordedIndexFixture.archiveRequests++;
        return Promise.resolve(new Response('Not an audio playback fixture', { status: 503 }));
    }
    return originalRecordedFetch(input, ...args);
};
