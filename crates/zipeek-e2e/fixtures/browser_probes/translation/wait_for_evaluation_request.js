
const url = arguments[0];
const done = arguments[arguments.length - 1];
const deadline = performance.now() + 15000;
async function waitForEvaluation() {
    if (performance.now() >= deadline) return done(false);
    const response = await fetch(url);
    if (!response.ok) return done(false);
    const payload = await response.json();
    if (!Array.isArray(payload.records)) return done(false);
    if (payload.records.some(record => record.kind === 'evaluation')) return done(true);
    setTimeout(() => {
        waitForEvaluation().catch(() => done(false));
    }, 30);
}
waitForEvaluation().catch(() => done(false));
