const finish = arguments[arguments.length - 1];
const deadline = performance.now() + 4000;
let previous = '';
let settled = 0;

function inside(point, polygon) {
    let result = false;
    for (let i = 0, j = polygon.length - 1; i < polygon.length; j = i++) {
        const a = polygon[i];
        const b = polygon[j];
        if ((a.y > point.y) !== (b.y > point.y) &&
            point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x) {
            result = !result;
        }
    }
    return result;
}

function snapshot() {
    const board = document.querySelector('[data-matching-board]');
    const failures = [];
    const tiles = [...(board?.querySelectorAll('.polygon-tile') ?? [])].map((tile, index) => {
        const button = tile.querySelector('button');
        const content = tile.querySelector('.polygon-tile-content');
        if (!button || !content) {
            failures.push(`Tile ${index} has no button or content`);
            return null;
        }
        const bounds = button.getBoundingClientRect();
        const text = content.getBoundingClientRect();
        const clip = getComputedStyle(button).clipPath;
        const polygon = clip.startsWith('polygon(') ? clip.slice(8, -1).split(',').map(pair => {
            const [x, y] = pair.trim().split(/\s+/).map(parseFloat);
            return {x: bounds.left + x * bounds.width / 100, y: bounds.top + y * bounds.height / 100};
        }) : [];
        if (polygon.length !== 8 || polygon.some(point => !Number.isFinite(point.x + point.y))) {
            failures.push(`Tile ${index} has an invalid eight-vertex outline`);
        }
        if (polygon.length === 8) {
            for (const edge of [1, 3, 5, 7]) {
                const a = polygon[edge - 1];
                const bend = polygon[edge];
                const b = polygon[(edge + 1) % polygon.length];
                const deviation = Math.abs((b.x - a.x) * (bend.y - a.y) -
                    (b.y - a.y) * (bend.x - a.x)) / Math.hypot(b.x - a.x, b.y - a.y);
                if (!Number.isFinite(deviation) || deviation < 0.001) {
                    failures.push(`Tile ${index} edge ${edge} is straight or degenerate`);
                }
            }
        }
        if (text.width <= 0 || text.height <= 0 || !content.innerText.trim()) {
            failures.push(`Tile ${index} has no visible content`);
        }
        for (const fraction of [0, 0.25, 0.5, 0.75, 1]) {
            const x = text.left + fraction * text.width;
            const y = text.top + fraction * text.height;
            const points = [{x, y: text.top}, {x, y: text.bottom}, {x: text.left, y}, {x: text.right, y}];
            if (points.some(point => !inside(point, polygon))) {
                failures.push(`Tile ${index} content intersects its clipped edge`);
                break;
            }
        }
        return {index, height: bounds.height, contentHeight: text.height, contentWidth: text.width};
    });
    if (tiles.length < 4 || tiles.length % 2 !== 0) failures.push('Missing paired matching tiles');
    const heights = tiles.filter(Boolean).map(tile => tile.height);
    if (heights.length && Math.max(...heights) - Math.min(...heights) > 1) failures.push('Rows have unequal heights');
    if (document.documentElement.scrollWidth > innerWidth + 1) failures.push('Page overflows horizontally');
    return {failures, tiles, viewport: innerWidth, rowHeight: board?.style.getPropertyValue('--polygon-row-height')};
}

function measure() {
    try {
        const result = snapshot();
        const fingerprint = JSON.stringify(result);
        settled = fingerprint === previous ? settled + 1 : 0;
        previous = fingerprint;
        if (settled >= 3 && !result.failures.length && document.fonts.status === 'loaded') {
            finish({...result, settled: true});
        } else if (performance.now() >= deadline) {
            finish({...result, settled: false});
        } else {
            requestAnimationFrame(measure);
        }
    } catch (error) {
        finish({failures: [String(error)], settled: false});
    }
}

requestAnimationFrame(measure);
