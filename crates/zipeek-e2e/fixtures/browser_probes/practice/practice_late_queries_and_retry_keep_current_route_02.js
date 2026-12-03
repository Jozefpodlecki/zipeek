
const done = arguments[arguments.length - 1];
function wait() { if (window.releasePracticeQuery) done(true);
else requestAnimationFrame(wait);
} wait();
