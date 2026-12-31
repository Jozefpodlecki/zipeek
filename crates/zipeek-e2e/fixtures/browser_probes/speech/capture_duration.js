const done = arguments[arguments.length - 1];
const deadline = performance.now() + 5000;
function check() {
    if (performance.now() - pronunciationFixture.started >= 800) return done(true);
    if (performance.now() > deadline) return done(false);
    requestAnimationFrame(check);
}
check();
