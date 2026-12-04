const done = arguments[arguments.length - 1];
const deadline = performance.now() + 10000;
function inspect() {
    if (window.progressSnapshotPaused) done(true);
    else if (performance.now() < deadline) setTimeout(inspect, 20);
    else done(false);
}
inspect();
