const done = arguments[arguments.length - 1];
const deadline = performance.now() + 5000;
function check() {
    if (pronunciationFixture.aborted > 0 && !pronunciationFixture.pending) return done(true);
    if (performance.now() > deadline) return done(false);
    setTimeout(check, 25);
}
check();
