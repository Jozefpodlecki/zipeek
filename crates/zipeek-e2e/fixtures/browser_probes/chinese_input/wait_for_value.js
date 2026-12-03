
const selector = arguments[0], expected = arguments[1], done = arguments[arguments.length - 1];
const deadline = performance.now() + 3000;
function inspect() {
    const input = document.querySelector(selector);
    if (input && input.value === expected) return done(true);
    if (performance.now() >= deadline) return done(false);
    requestAnimationFrame(inspect);
}
inspect();
