const done = arguments[arguments.length - 1];
const left = document.querySelector('[data-cloud-side="left"][data-cloud-pair-id]:not([disabled])');
if (!left) { done({ spawned: 0, remaining: -1 }); return; }
const id = left.getAttribute('data-cloud-pair-id');
left.click();
requestAnimationFrame(() => requestAnimationFrame(() => {
    const right = document.querySelector(`[data-cloud-side="right"][data-cloud-pair-id="${id}"]:not([disabled])`);
    if (!right) { done({ spawned: 0, remaining: -1 }); return; }
    const schedule = window.setTimeout;
    let spawned = 0;
    let delayed = 0;
    try {
        window.setTimeout = (callback, delay, ...args) => {
            if (delay === 420) delayed += 1;
            return schedule.call(window, callback, delay === 420 ? 60000 : delay, ...args);
        };
        right.click();
        spawned = document.querySelectorAll('[data-cloud-ghost]').length;
    } finally {
        window.setTimeout = schedule;
    }
    location.hash = '#/games';
    const started = performance.now();
    const inspect = () => {
        if (!document.querySelector('[data-cloud-motion-controller]') || performance.now() - started > 5000) {
            done({ spawned, delayed, remaining: document.querySelectorAll('[data-cloud-ghost]').length });
        } else {
            requestAnimationFrame(inspect);
        }
    };
    requestAnimationFrame(inspect);
}));
