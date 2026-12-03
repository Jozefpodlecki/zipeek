
const done=arguments[arguments.length-1];
function wait(){const s=document.querySelector('[data-summary-first-attempt]');
if(s && s.textContent===s.dataset.summaryFirstAttempt)done(true);
else requestAnimationFrame(wait);
} wait();
