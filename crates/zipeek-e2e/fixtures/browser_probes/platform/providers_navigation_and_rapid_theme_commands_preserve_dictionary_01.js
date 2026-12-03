
const done = arguments[arguments.length - 1];
function wait() { if (window.releaseDictionary) done(true);
else requestAnimationFrame(wait);
} wait();
