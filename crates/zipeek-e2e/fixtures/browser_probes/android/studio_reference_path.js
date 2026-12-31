return (async () => {
    const canvas = document.querySelector('[data-hanzi-canvas]');
    if (!canvas || canvas.dataset.hanziCharacter !== '\u4e00') throw new Error('Expected single-stroke target');
    canvas.scrollIntoView({block: 'center'});
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const rows = await window.__TAURI_INTERNALS__.invoke('database_query', {
        sql: 'SELECT medians_json FROM graphic_handwriting_references WHERE character = ?',
        parameters: ['\u4e00'], scope: null
    });
    const strokes = JSON.parse(rows[0].medians_json);
    if (strokes.length !== 1) throw new Error('Expected one canonical stroke');
    const bounds = canvas.getBoundingClientRect();
    const raw = strokes[0];
    const points = [];
    for (let index = 1; index < raw.length; index++) {
        for (let step = 0; step < 8; step++) {
            const t = step / 8;
            const x = raw[index-1][0] * (1-t) + raw[index][0] * t;
            const y = raw[index-1][1] * (1-t) + raw[index][1] * t;
            points.push([bounds.left + x / 1024 * bounds.width, bounds.top + (900-y) / 1024 * bounds.height]);
        }
    }
    const end = raw[raw.length-1];
    points.push([bounds.left + end[0]/1024*bounds.width, bounds.top+(900-end[1])/1024*bounds.height]);
    return points;
})();
