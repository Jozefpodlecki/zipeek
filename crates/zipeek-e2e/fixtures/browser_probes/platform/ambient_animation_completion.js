const done = arguments[arguments.length - 1];
const field = document.querySelector('[data-welcome-ambient-hanzi]');
const glyph = field?.querySelector('[data-ambient-glyph]');
if (!glyph || getComputedStyle(glyph).animationName !== 'ambient-cycle') {
    done(false);
    return;
}
const slot = glyph.dataset.ambientSlot;
const revision = glyph.dataset.ambientRevision;
let timer;
const finish = result => {
    observer.disconnect();
    clearTimeout(timer);
    done(result);
};
const observer = new MutationObserver(() => {
    const next = field.querySelector(`[data-ambient-slot="${slot}"]`);
    if (next && next !== glyph && !glyph.isConnected && next.dataset.ambientRevision !== revision) finish(true);
});
observer.observe(field, { childList: true });
timer = setTimeout(() => finish(false), 2000);
glyph.style.setProperty('--glyph-duration', '25ms');
glyph.style.setProperty('--glyph-delay', '0ms');
