// Observe launch presentation while the existing WebDriver scenario starts a real session.
if (arguments[0] === 'begin') {
    const trace = { ok: true, samples: 0, frame: 0 };
    function sample() {
        const setup = document.querySelector('[data-practice-setup]');
        if (setup) {
            trace.samples++;
            trace.ok &&= !setup.querySelector('[data-practice-start-gate]')
                && !document.querySelector('[data-practice-session-blocked]')
                && !setup.style.getPropertyValue('--zipeek-stage-opacity')
                && !setup.style.getPropertyValue('--zipeek-stage-offset');
        } else if (document.querySelector('[data-practice-session-blocked]')) {
            trace.ok = false;
        }
        trace.frame = requestAnimationFrame(sample);
    }
    window.__zipeekLaunchTrace = trace;
    sample();
    return true;
}
const trace = window.__zipeekLaunchTrace;
if (!trace) return false;
cancelAnimationFrame(trace.frame);
delete window.__zipeekLaunchTrace;
return trace.ok && trace.samples > 0
    && !!document.querySelector('[data-shell-mode="practice-session"] [data-stage-entrance][data-stage-motion="fade"]');
