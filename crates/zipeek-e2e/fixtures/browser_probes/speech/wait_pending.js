const done = arguments[arguments.length - 1];
const deadline = performance.now() + 10000;
function check() {
    if (pronunciationFixture.pending) return done(true);
    if (performance.now() > deadline) return done(false);
    setTimeout(check, 25);
}
check();
