const selector = arguments[0];
const done = arguments[arguments.length - 1];
const deadline = performance.now() + 45000;
const poll = () => {
    if (!document.querySelector(selector)) return done(true);
    if (performance.now() >= deadline) return done(false);
    setTimeout(poll, 100);
};
poll();
