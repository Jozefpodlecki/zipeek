
const done = arguments[arguments.length - 1];
window.releasePracticeQuery();
requestAnimationFrame(() => requestAnimationFrame(() => done(true)));
