
const expected=arguments[0];
const done=arguments[arguments.length-1];
const deadline = performance.now() + 20000;
function poll() {
    const text = document.querySelector('[data-practice-step-progress]')?.textContent ?? '';
    if (text.includes(expected)) return done(true);
    if (performance.now() >= deadline) return done(false);
    requestAnimationFrame(poll);
}
poll();
