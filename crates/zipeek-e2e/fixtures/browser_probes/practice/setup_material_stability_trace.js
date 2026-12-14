// arguments[0]: begin/end. Collect frame samples across real wizard clicks.
if (arguments[0] === 'begin') {
    const summary = document.querySelector('[data-practice-step-panel="summary"]');
    const preview = summary?.querySelector('[data-material-preview]');
    const mode = summary?.querySelector('[data-mode-picker]');
    const start = document.querySelector('[data-practice-start]');
    const value = preview?.querySelector('[data-material-count-value]')?.textContent.trim();
    if (!summary || !preview || !mode || !start || start.disabled || !/^\d+$/.test(value || '')) return false;
    const baseline = mode.getBoundingClientRect().top - summary.getBoundingClientRect().top;
    const trace = { ok: true, samples: 0, frame: 0 };
    function sample() {
        const current = summary.querySelector('[data-material-preview]');
        const count = current?.querySelector('[data-material-count-value]')?.textContent.trim();
        const delta = Math.abs(mode.getBoundingClientRect().top - summary.getBoundingClientRect().top - baseline);
        trace.ok &&= !!current && count === value && current.getAttribute('aria-busy') === 'false'
            && !start.disabled && !summary.querySelector('[data-practice-start-gate]') && delta <= 2;
        trace.samples++;
        trace.frame = requestAnimationFrame(sample);
    }
    window.__zipeekMaterialStabilityTrace = trace;
    sample();
    return !/matching words;|Preparation details|Minimum eligible vocabulary|preparation pool/i.test(preview.textContent);
}
const trace = window.__zipeekMaterialStabilityTrace;
if (!trace) return false;
cancelAnimationFrame(trace.frame);
delete window.__zipeekMaterialStabilityTrace;
return trace.ok && trace.samples > 1;
