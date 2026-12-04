const done = arguments[arguments.length - 1];
const trace = window.practiceExchangeTrace;
const start = performance.now();
let navigated = false;
let stable = 0;
function poll() {
    if (!navigated && trace.release) {
        location.hash = '#/practice';
        navigated = true;
        trace.release();
        trace.release = null;
    }
    const setup = document.querySelector('[data-component="practice-setup-page"]');
    stable = navigated && trace.responded && setup ? stable + 1 : 0;
    if (stable >= 12 || performance.now() - start > 15000) {
        trace.running = false;
        done(stable >= 12 && location.hash === '#/practice'
            && !document.querySelector('[data-component="local-practice-session-page"]'));
        return;
    }
    requestAnimationFrame(poll);
}
requestAnimationFrame(poll);
