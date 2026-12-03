
const done = arguments[arguments.length-1];
let tries = 0;
function poll() { const progress = document.querySelector('[data-ai-stream-progress]');
if (progress && Number(progress.dataset.aiStreamChars) >= 128) done(true);
else if (tries++ < 75) setTimeout(poll, 40);
else done(false);
} poll();
